// FFmpeg's libraries, opened the first time the clip editor renders or a
// video background plays (TASK-0492), not when OST starts. Linked in, they
// and the ~140 libraries they need were loaded at every start, and their
// relocated data stayed: about 6.4 MB of private memory at idle, for
// features most sessions never use. clipedit.cpp and vfxplayer.cpp call
// FFmpeg through ost_ffmpeg()'s table; nothing else in OST links FFmpeg.
#pragma once

extern "C" {
#include <libavcodec/avcodec.h>
#include <libavfilter/avfilter.h>
#include <libavfilter/buffersink.h>
#include <libavformat/avformat.h>
#include <libavutil/channel_layout.h>
#include <libavutil/dict.h>
#include <libavutil/imgutils.h>
#include <libavutil/opt.h>
#include <libavutil/pixdesc.h>
#include <libswscale/swscale.h>
}

// Every FFmpeg function OST calls, by the library that has it.
#define OST_FFMPEG_FUNCTIONS(X) \
    X(avutil, av_compare_ts) \
    X(avutil, av_dict_free) \
    X(avutil, av_dict_set) \
    X(avutil, av_frame_alloc) \
    X(avutil, av_frame_free) \
    X(avutil, av_frame_unref) \
    X(avutil, av_get_pix_fmt) \
    X(avutil, av_pix_fmt_desc_get) \
    X(avutil, av_strdup) \
    X(avutil, av_strerror) \
    X(avcodec, av_packet_alloc) \
    X(avcodec, av_packet_free) \
    X(avcodec, av_packet_rescale_ts) \
    X(avcodec, av_packet_unref) \
    X(avcodec, avcodec_alloc_context3) \
    X(avcodec, avcodec_find_encoder) \
    X(avcodec, avcodec_find_encoder_by_name) \
    X(avcodec, avcodec_flush_buffers) \
    X(avcodec, avcodec_free_context) \
    X(avcodec, avcodec_open2) \
    X(avcodec, avcodec_parameters_from_context) \
    X(avcodec, avcodec_parameters_to_context) \
    X(avcodec, avcodec_receive_frame) \
    X(avcodec, avcodec_receive_packet) \
    X(avcodec, avcodec_send_frame) \
    X(avcodec, avcodec_send_packet) \
    X(avformat, av_find_best_stream) \
    X(avformat, av_interleaved_write_frame) \
    X(avformat, av_read_frame) \
    X(avformat, av_seek_frame) \
    X(avformat, av_write_trailer) \
    X(avformat, avformat_alloc_output_context2) \
    X(avformat, avformat_close_input) \
    X(avformat, avformat_find_stream_info) \
    X(avformat, avformat_free_context) \
    X(avformat, avformat_new_stream) \
    X(avformat, avformat_open_input) \
    X(avformat, avformat_write_header) \
    X(avformat, avio_closep) \
    X(avformat, avio_open) \
    X(avfilter, av_buffersink_get_ch_layout) \
    X(avfilter, av_buffersink_get_frame) \
    X(avfilter, av_buffersink_get_sample_rate) \
    X(avfilter, av_buffersink_get_time_base) \
    X(avfilter, av_buffersink_set_frame_size) \
    X(avfilter, avfilter_get_by_name) \
    X(avfilter, avfilter_graph_alloc) \
    X(avfilter, avfilter_graph_config) \
    X(avfilter, avfilter_graph_create_filter) \
    X(avfilter, avfilter_graph_free) \
    X(avfilter, avfilter_graph_parse_ptr) \
    X(avfilter, avfilter_inout_alloc) \
    X(avfilter, avfilter_inout_free) \
    X(swscale, sws_freeContext) \
    X(swscale, sws_getContext) \
    X(swscale, sws_scale)

struct OstFfmpeg
{
// (decltype doesn't use the function, so nothing links against FFmpeg. A
// member's name can't be put in parentheses.)
// NOLINTNEXTLINE(bugprone-macro-parentheses)
#define OST_FFMPEG_MEMBER(lib, name) decltype(&::name) name = nullptr;
    OST_FFMPEG_FUNCTIONS(OST_FFMPEG_MEMBER)
#undef OST_FFMPEG_MEMBER
};

// FFmpeg's functions, the libraries opened on the first call (thread-safe);
// null when they can't be opened (not installed, or another version than
// the one OST was built with), and then on every later call too.
const OstFfmpeg *ost_ffmpeg() noexcept;
