---
id: TASK-0655
title: Bundle a patched, minimal FFmpeg in the AppImage
status: In Progress
assignee:
  - '@claude-security'
created_date: '2026-12-09T15:02:00Z'
updated_date: '2026-12-11T16:55:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the VEX triage (TASK-0653, docs/security/vex/ost.openvex.json). The AppImage, the tarball and AUR ost-bin bundle Ubuntu 26.04's FFmpeg 8.0.1-3ubuntu2. OSV.dev lists 247 vulnerabilities for it; 135 affect OST: demuxers, decoders and hardware decoding paths it reaches when it plays a video clip someone sent (Qt Multimedia probes the format from the content). Ubuntu ships fixes for some only in Ubuntu Pro (ESM Apps, 7:8.0.1-3ubuntu2+esm1..esm5), which the release doesn't build from, and most have no Ubuntu fix. Fix: build FFmpeg from the latest upstream point release in build-appimage.sh, configured with only the protocols, demuxers, decoders, encoders, muxers and filters OST uses (file, http(s), tls; mp4/mov, matroska/webm, mp3, aac, ogg, wav, hls, dash; h264, hevc, vp8, vp9, av1, aac, mp3, opus, vorbis, flac, pcm; libx264 and aac encoders; the mp4 muxer; the filters in src/api/video_clips.rs edit_graph). That also removes libass, librist (mbedtls, cJSON), libsrt, libbluray, libdvdnav, libgme, libopenmpt, libzvbi and the other external libraries only FFmpeg pulls in. Then refresh the VEX.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 build-appimage.sh bundles an FFmpeg built from a pinned, checksummed upstream release with a minimal configure
- [ ] #2 Video clips, live events, recap audio, ringtones and the clip editor still play and render (live check)
- [x] #3 docs/security/vex/ost.openvex.json is refreshed: the removed components' statements go, the remaining FFmpeg CVEs are re-triaged
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. desktop/packaging/build-ffmpeg.sh: FFmpeg latest point release with the distribution's sonames (8.1.4, avcodec 62), pinned SHA-256, --disable-everything plus only what OST uses (derived from the QML MediaPlayer sources, vfxplayer.cpp, clipedit.cpp, clipframes.cpp, video_clips.rs edit_graph, live_stream.rs HLS), TLS via the system OpenSSL, VAAPI+NVDEC/NVENC (Qt Multimedia's Linux hw types), distro hardening flags, path-free.
2. build-appimage.sh: build it, run linuxdeploy with LD_LIBRARY_PATH on it (ldd-based), then check every bundled FFmpeg library is ours (build ID), none is the distro's, and every FFmpeg symbol any bundled ELF imports is defined.
3. BUNDLED-LIBRARIES.md "Built from upstream source" (BUILD-INFO), SBOM pkg:generic purl with SHA-256, the tarball + build script in the bundled-sources tar, licence checks.
4. VEX: build-vex.mjs reads upstream components; tools/vex/ffmpeg-triage.mjs decides not-built / fixed from FFmpeg's git and the build's SOURCES; vex-release keeps upstream statements only at the bundled version.
5. Release dry run on the branch; regenerate the VEX from its SBOM; live check video clips, live events, recap audio, ringtones, clip editor with the dry run's AppImage.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-10: build-ffmpeg.sh, FFmpeg 8.1.4 (same sonames as Ubuntu's 8.0). Component list taken from the code: QML MediaPlayer sources (mp3 sounds, CDN WebM/MP4 animations, HLS town halls, recap audio over https, clip music .aac), vfxplayer.cpp (jpeg/png/bmp/webp/mp4 backgrounds), clipedit.cpp (x264+aac into mp4, edit_graph filters), clipframes.cpp (QMediaRecorder H.264/AAC). Qt Multimedia uses only VAAPI and CUDA on Linux.
- Licence: OpenSSL 3 with a GPL build needs --enable-version3, so GPL-3.0-or-later (coordinator agreed); TASK-0659 is the LGPL follow-up.
- Found while building: Debian's dpkg-buildflags LTO breaks FFmpeg's x86 assembly (Debian builds without LTO); the OpenSSL TLS code needs udp.c's address helpers (a link check now catches any undefined symbol).
- VEX: 254 records for upstream 8.1.4; 197 not built, 43 fixed (FFmpeg's git history plus security page), 8 affected (was 135 for Ubuntu's 8.0.1).

- VEX refreshed from dry run 48509151438's SBOM (version 0.5.0+main): Ubuntu records 432 -> 101 (affected 165 -> 22, packages 41 -> 27); upstream FFmpeg 8.1.4: 254 records, 8 affected.
- AppImage: 257.2 MB (0.5.0) -> 222.4 MB before the orphan prune (57 more libraries, 80 MB unpacked, removed after).
- Live check (testpc1 WSL, dry-run AppImage, OST Test 3): Qt Multimedia reports FFmpeg 8.1.4 GPL v3; a message from OST Test 2 played the notification sound (MP3 demux+decode to end of stream). Decoder smoke tests on linuxlt for 8.1.4 and 9.1: H.264/HEVC/VP8/VP9/AV1, AAC/MP3/Opus/Vorbis/FLAC/WAV, JPEG/PNG/BMP/WebP, HLS AES-128 TS and fMP4, HTTPS via system OpenSSL; AVI/MPEG-4 refused.

Built so far: #375 ships the AppImage's FFmpeg 8.1.4 built from upstream source (build-ffmpeg.sh: minimal configure, pinned SHA-256, OpenSSL TLS, VAAPI/NVDEC/NVENC, GPL-3.0-or-later with x264), its deploy and checks in build-appimage.sh (build IDs, imported symbols, distro FFmpeg's orphaned libraries pruned), BUNDLED-LIBRARIES "From upstream releases", the SBOM purl, the bundled-sources tar and licence checks, and the VEX: tools/vex/ffmpeg-triage.mjs plus the refreshed ost.openvex.json (Ubuntu records 432 -> 101, affected 165 -> 22; FFmpeg 8.1.4: 254 records, 195 not built, 45 fixed, 8 affected). Still open: AC #2, the GUI checks that video clips, live events, recap audio, ringtones and the clip editor play and render with the bundled FFmpeg (only the notification sound was checked live; the formats and protocols are covered by decoder smoke tests). TASK-0659 (LGPL FFmpeg) follows.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The AppImage now bundles FFmpeg 8.1.4 built from upstream source (desktop/packaging/build-ffmpeg.sh) instead of Ubuntu's FFmpeg 8.0 and its 57 extra libraries.

Changes:
- build-ffmpeg.sh: pinned SHA-256; --disable-everything plus only what OST uses; TLS via the system OpenSSL; VAAPI/NVDEC/NVENC; x264 kept, so the build is GPL-3.0-or-later (the LGPL follow-up is TASK-0659). Hardening flags, reproducible and path-free; component, link and SOURCES checks.
- build-appimage.sh: deploys it by name, checks build IDs and imported symbols, and prunes the distro FFmpeg's orphaned dependencies.
- BUNDLED-LIBRARIES.md "From upstream releases", an SBOM purl with download URL and SHA-256, the tarball and build script in the bundled-sources tar, licence checks.
- VEX: tools/vex/ffmpeg-triage.mjs triages upstream records from FFmpeg's git (fix commits, backports by subject and author date) and the build's SOURCES. Ubuntu records fall from 432 to 101 (affected 165 to 22); FFmpeg 8.1.4 has 254 records: 195 not built, 45 fixed, 8 affected.

Tests: node --test desktop/tests/vex.test.mjs desktop/tests/sbom_bundled_libraries.test.mjs; release dry run 48509151438; decoder smoke tests of 8.1.4 and 9.1 (every OST format, HLS AES, HTTPS); live notification sound on testpc1.

Open: AC #2's GUI checks of clip, live event, recap and clip-editor playback (UI Automation can't drive OST's WSLg window); covered only by the decoder smoke tests of the same formats.
<!-- SECTION:FINAL_SUMMARY:END -->
