// Rendering an edited video clip, as Teams' recorder does before it sends:
// the clips in their order, each cut to its kept part, joined, with the
// chosen music mixed in under them, encoded to one H.264/AAC MP4. The edit
// arrives as an FFmpeg filter graph (built and tested in
// src/api/video_clips.rs) whose `movie`/`amovie` sources read the clips
// and whose outputs are labelled [v] and [a].
#include "ffmpeg_lazy.h"

#include <cstring>
#include <string>

namespace {

// FFmpeg (opened on first use: ffmpeg_lazy.h); only called once an entry
// point below has checked ost_ffmpeg().
const OstFfmpeg &ff()
{
    return *ost_ffmpeg();
}

struct Out
{
    AVFormatContext *fmt = nullptr;
    AVCodecContext *venc = nullptr;
    AVCodecContext *aenc = nullptr;
    AVStream *vst = nullptr;
    AVStream *ast = nullptr;
    AVFilterGraph *graph = nullptr;
    AVFilterContext *vsink = nullptr;
    AVFilterContext *asink = nullptr;
    AVPacket *pkt = nullptr;
    AVFrame *frame = nullptr;

    ~Out()
    {
        ff().av_frame_free(&frame);
        ff().av_packet_free(&pkt);
        ff().avcodec_free_context(&venc);
        ff().avcodec_free_context(&aenc);
        ff().avfilter_graph_free(&graph);
        if (fmt) {
            if (!(fmt->oformat->flags & AVFMT_NOFILE))
                ff().avio_closep(&fmt->pb);
            ff().avformat_free_context(fmt);
        }
    }
};

std::string err(int code, const char *what)
{
    char buf[AV_ERROR_MAX_STRING_SIZE] = {0};
    ff().av_strerror(code, buf, sizeof buf);
    return std::string(what) + ": " + buf;
}

// Send `f` (or flush with nullptr) to `enc` and write what comes out.
int encode(Out &o, AVCodecContext *enc, AVStream *st, AVFrame *f)
{
    int r = ff().avcodec_send_frame(enc, f);
    if (r < 0 && r != AVERROR_EOF)
        return r;
    while (true) {
        r = ff().avcodec_receive_packet(enc, o.pkt);
        if (r == AVERROR(EAGAIN) || r == AVERROR_EOF)
            return 0;
        if (r < 0)
            return r;
        ff().av_packet_rescale_ts(o.pkt, enc->time_base, st->time_base);
        o.pkt->stream_index = st->index;
        r = ff().av_interleaved_write_frame(o.fmt, o.pkt);
        if (r < 0)
            return r;
    }
}

} // namespace

// Render `graph` (its outputs [v] and [a]) to `out` at `width` x `height`,
// 30 frames a second. Returns 0, or writes why into `error` and returns -1.
extern "C" int ost_clip_render(const char *graph_desc, const char *out, int width, int height, char *error,
                               int error_len) noexcept
{
    auto fail = [&](const std::string &why) {
        if (error && error_len > 0) {
            std::strncpy(error, why.c_str(), error_len - 1);
            error[error_len - 1] = 0;
        }
        return -1;
    };
    if (!ost_ffmpeg())
        return fail("FFmpeg's libraries couldn't be opened");
    Out o;
    o.graph = ff().avfilter_graph_alloc();
    if (!o.graph)
        return fail("No memory");
    // The sinks, then the edit itself joined to them.
    int r = ff().avfilter_graph_create_filter(&o.vsink, ff().avfilter_get_by_name("buffersink"), "v", nullptr, nullptr,
                                              o.graph);
    if (r < 0)
        return fail(err(r, "Video sink"));
    r = ff().avfilter_graph_create_filter(&o.asink, ff().avfilter_get_by_name("abuffersink"), "a", nullptr, nullptr,
                                          o.graph);
    if (r < 0)
        return fail(err(r, "Audio sink"));
    AVFilterInOut *outputs = ff().avfilter_inout_alloc();
    AVFilterInOut *aout = ff().avfilter_inout_alloc();
    if (!outputs || !aout) {
        ff().avfilter_inout_free(&outputs);
        ff().avfilter_inout_free(&aout);
        return fail("No memory");
    }
    outputs->name = ff().av_strdup("v");
    outputs->filter_ctx = o.vsink;
    outputs->pad_idx = 0;
    outputs->next = aout;
    aout->name = ff().av_strdup("a");
    aout->filter_ctx = o.asink;
    aout->pad_idx = 0;
    aout->next = nullptr;
    if (!outputs->name || !aout->name) {
        // Frees the list, both entries.
        ff().avfilter_inout_free(&outputs);
        return fail("No memory");
    }
    AVFilterInOut *inputs = nullptr;
    r = ff().avfilter_graph_parse_ptr(o.graph, graph_desc, &outputs, &inputs, nullptr);
    ff().avfilter_inout_free(&outputs);
    ff().avfilter_inout_free(&inputs);
    if (r < 0)
        return fail(err(r, "Edit"));
    r = ff().avfilter_graph_config(o.graph, nullptr);
    if (r < 0)
        return fail(err(r, "Edit"));

    // Encoders: H.264 (yuv420p, for every player) and AAC.
    const AVCodec *vc = ff().avcodec_find_encoder_by_name("libx264");
    if (!vc)
        vc = ff().avcodec_find_encoder(AV_CODEC_ID_H264);
    const AVCodec *ac = ff().avcodec_find_encoder(AV_CODEC_ID_AAC);
    if (!vc || !ac)
        return fail("No H.264 or AAC encoder");
    r = ff().avformat_alloc_output_context2(&o.fmt, nullptr, "mp4", out);
    if (r < 0 || !o.fmt)
        return fail(err(r, "Output"));
    o.venc = ff().avcodec_alloc_context3(vc);
    if (!o.venc)
        return fail("No memory");
    o.venc->width = width;
    o.venc->height = height;
    o.venc->pix_fmt = AV_PIX_FMT_YUV420P;
    o.venc->time_base = ff().av_buffersink_get_time_base(o.vsink);
    o.venc->framerate = AVRational {30, 1};
    o.venc->sample_aspect_ratio = AVRational {1, 1};
    if (o.fmt->oformat->flags & AVFMT_GLOBALHEADER)
        o.venc->flags |= AV_CODEC_FLAG_GLOBAL_HEADER;
    AVDictionary *vopts = nullptr;
    ff().av_dict_set(&vopts, "preset", "veryfast", 0);
    ff().av_dict_set(&vopts, "crf", "23", 0);
    r = ff().avcodec_open2(o.venc, vc, &vopts);
    ff().av_dict_free(&vopts);
    if (r < 0)
        return fail(err(r, "Video encoder"));
    o.aenc = ff().avcodec_alloc_context3(ac);
    if (!o.aenc)
        return fail("No memory");
    o.aenc->sample_rate = ff().av_buffersink_get_sample_rate(o.asink);
    if (o.aenc->sample_rate <= 0)
        return fail("Edit: the sound has no sample rate");
    ff().av_buffersink_get_ch_layout(o.asink, &o.aenc->ch_layout);
    o.aenc->sample_fmt = AV_SAMPLE_FMT_FLTP;
    o.aenc->bit_rate = 128000;
    o.aenc->time_base = AVRational {1, o.aenc->sample_rate};
    if (o.fmt->oformat->flags & AVFMT_GLOBALHEADER)
        o.aenc->flags |= AV_CODEC_FLAG_GLOBAL_HEADER;
    r = ff().avcodec_open2(o.aenc, ac, nullptr);
    if (r < 0)
        return fail(err(r, "Audio encoder"));
    // AAC takes whole frames of frame_size samples.
    ff().av_buffersink_set_frame_size(o.asink, o.aenc->frame_size);

    o.vst = ff().avformat_new_stream(o.fmt, nullptr);
    o.ast = ff().avformat_new_stream(o.fmt, nullptr);
    if (!o.vst || !o.ast)
        return fail("No memory");
    r = ff().avcodec_parameters_from_context(o.vst->codecpar, o.venc);
    if (r >= 0)
        r = ff().avcodec_parameters_from_context(o.ast->codecpar, o.aenc);
    if (r < 0)
        return fail(err(r, "Output"));
    o.vst->time_base = o.venc->time_base;
    o.ast->time_base = o.aenc->time_base;
    r = ff().avio_open(&o.fmt->pb, out, AVIO_FLAG_WRITE);
    if (r < 0)
        return fail(err(r, "Writing the clip"));
    AVDictionary *mopts = nullptr;
    // The index first, so it plays while it loads.
    ff().av_dict_set(&mopts, "movflags", "+faststart", 0);
    r = ff().avformat_write_header(o.fmt, &mopts);
    ff().av_dict_free(&mopts);
    if (r < 0)
        return fail(err(r, "Writing the clip"));

    o.pkt = ff().av_packet_alloc();
    o.frame = ff().av_frame_alloc();
    if (!o.pkt || !o.frame)
        return fail("No memory");
    bool vdone = false, adone = false;
    int64_t vlast = -1, alast = -1;
    // The other stream's turn, after one had nothing to give.
    bool other = false;
    // Take from whichever stream is behind, so the file interleaves.
    while (!vdone || !adone) {
        bool takeVideo
                = !vdone && (adone || ff().av_compare_ts(vlast, o.venc->time_base, alast, o.aenc->time_base) <= 0);
        // Used once: whatever the other stream gives (a frame, its end or
        // nothing), the next turn is chosen as usual.
        const bool switched = other;
        other = false;
        if (switched)
            takeVideo = !takeVideo;
        AVFilterContext *sink = takeVideo ? o.vsink : o.asink;
        r = ff().av_buffersink_get_frame(sink, o.frame);
        if (r == AVERROR_EOF) {
            (takeVideo ? vdone : adone) = true;
            r = encode(o, takeVideo ? o.venc : o.aenc, takeVideo ? o.vst : o.ast, nullptr);
            if (r < 0)
                return fail(err(r, "Encoding"));
            continue;
        }
        if (r == AVERROR(EAGAIN)) {
            // Nothing from this stream just now: its frames may wait on the
            // other stream's, which is tried once. Both stalled (or the
            // other one is finished): the edit can't go on.
            if (switched || (takeVideo ? adone : vdone))
                return fail("Encoding: the edit stopped giving frames");
            other = true;
            continue;
        }
        if (r < 0)
            return fail(err(r, "Reading the clips"));
        // The encoders were opened for yuv420p at width x height and planar
        // float sound in the sink's layout: a frame in any other shape
        // would have them read past its planes, so the edit is refused.
        const bool fits = takeVideo ? o.frame->format == AV_PIX_FMT_YUV420P && o.frame->width == o.venc->width
                        && o.frame->height == o.venc->height
                                    : o.frame->format == AV_SAMPLE_FMT_FLTP
                        && o.frame->ch_layout.nb_channels == o.aenc->ch_layout.nb_channels;
        if (!fits) {
            ff().av_frame_unref(o.frame);
            return fail(takeVideo ? "Edit: the picture isn't yuv420p at the clip's size"
                                  : "Edit: the sound isn't planar float");
        }
        if (takeVideo) {
            o.frame->pict_type = AV_PICTURE_TYPE_NONE;
            vlast = o.frame->pts;
            r = encode(o, o.venc, o.vst, o.frame);
        } else {
            alast = o.frame->pts;
            r = encode(o, o.aenc, o.ast, o.frame);
        }
        ff().av_frame_unref(o.frame);
        if (r < 0)
            return fail(err(r, "Encoding"));
    }
    r = ff().av_write_trailer(o.fmt);
    if (r < 0)
        return fail(err(r, "Writing the clip"));
    return 0;
}
