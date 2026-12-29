#pragma once

#include <cstdint>
#include <memory>
#include <vector>

#include "api/video_codecs/video_encoder.h"
#include "rust/cxx.h"

namespace livekit_ffi {

// Encodes pictures to H.264 (Annex B) for a file, with the OpenH264 in libwebrtc. No call is
// needed and no picture is dropped.
class ClipEncoder {
 public:
  ClipEncoder(std::unique_ptr<webrtc::VideoEncoder> encoder,
              int32_t width,
              int32_t height);
  ~ClipEncoder();

  // Tight I420 planes. The picture is empty when the encoder failed.
  rust::Vec<uint8_t> encode(rust::Slice<const uint8_t> i420,
                            uint32_t milliseconds,
                            bool key);

 private:
  class Sink;
  std::unique_ptr<Sink> sink_;
  std::unique_ptr<webrtc::VideoEncoder> encoder_;
  int32_t width_;
  int32_t height_;
};

// Null when the encoder does not take the size.
std::unique_ptr<ClipEncoder> new_clip_encoder(int32_t width,
                                              int32_t height,
                                              uint32_t frames_per_second,
                                              uint32_t kilobits_per_second);

}  // namespace livekit_ffi

#include "webrtc-sys/src/clip_encoder.rs.h"
