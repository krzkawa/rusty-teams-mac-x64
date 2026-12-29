#include "livekit/clip_encoder.h"

#include "api/environment/environment_factory.h"
#include "api/video/i420_buffer.h"
#include "api/video/video_bitrate_allocation.h"
#include "api/video/video_frame.h"
#include "modules/video_coding/codecs/h264/include/h264.h"
#include "modules/video_coding/include/video_error_codes.h"

namespace livekit_ffi {

class ClipEncoder::Sink final : public webrtc::EncodedImageCallback {
 public:
  Result OnEncodedImage(const webrtc::EncodedImage& image,
                        const webrtc::CodecSpecificInfo* /*info*/) override {
    picture.assign(image.data(), image.data() + image.size());
    return Result(Result::OK);
  }
  void OnFrameDropped(uint32_t /*rtp_timestamp*/,
                      int /*spatial_id*/,
                      bool /*is_end_of_temporal_unit*/) override {}

  std::vector<uint8_t> picture;
};

ClipEncoder::ClipEncoder(std::unique_ptr<webrtc::VideoEncoder> encoder,
                         int32_t width,
                         int32_t height)
    : sink_(std::make_unique<Sink>()),
      encoder_(std::move(encoder)),
      width_(width),
      height_(height) {
  encoder_->RegisterEncodeCompleteCallback(sink_.get());
}

ClipEncoder::~ClipEncoder() {
  encoder_->Release();
}

rust::Vec<uint8_t> ClipEncoder::encode(rust::Slice<const uint8_t> i420,
                                       uint32_t milliseconds,
                                       bool key) {
  rust::Vec<uint8_t> out;
  const size_t luma = static_cast<size_t>(width_) * height_;
  const int32_t chroma_width = width_ / 2;
  const size_t chroma = static_cast<size_t>(chroma_width) * (height_ / 2);
  if (i420.size() != luma + 2 * chroma) {
    return out;
  }
  const uint8_t* data = i420.data();
  const webrtc::VideoFrame frame =
      webrtc::VideoFrame::Builder()
          .set_video_frame_buffer(webrtc::I420Buffer::Copy(
              width_, height_, data, width_, data + luma, chroma_width,
              data + luma + chroma, chroma_width))
          .set_rtp_timestamp(milliseconds * 90)
          .set_timestamp_us(static_cast<int64_t>(milliseconds) * 1000)
          .build();
  const std::vector<webrtc::VideoFrameType> types = {
      key ? webrtc::VideoFrameType::kVideoFrameKey
          : webrtc::VideoFrameType::kVideoFrameDelta};
  sink_->picture.clear();
  if (encoder_->Encode(frame, &types) != WEBRTC_VIDEO_CODEC_OK) {
    return out;
  }
  out.reserve(sink_->picture.size());
  for (uint8_t byte : sink_->picture) {
    out.push_back(byte);
  }
  return out;
}

std::unique_ptr<ClipEncoder> new_clip_encoder(int32_t width,
                                              int32_t height,
                                              uint32_t frames_per_second,
                                              uint32_t kilobits_per_second) {
  if (width <= 0 || height <= 0 || width % 2 != 0 || height % 2 != 0) {
    return nullptr;
  }
  auto encoder = webrtc::CreateH264Encoder(webrtc::CreateEnvironment());
  if (!encoder) {
    return nullptr;
  }
  webrtc::VideoCodec codec{};
  codec.codecType = webrtc::kVideoCodecH264;
  codec.width = static_cast<uint16_t>(width);
  codec.height = static_cast<uint16_t>(height);
  codec.maxFramerate = frames_per_second;
  codec.startBitrate = kilobits_per_second;
  codec.maxBitrate = kilobits_per_second;
  codec.minBitrate = 0;
  codec.qpMax = 45;
  codec.SetFrameDropEnabled(false);
  *codec.H264() = webrtc::VideoEncoder::GetDefaultH264Settings();
  // `encode` says which pictures are whole.
  codec.H264()->keyFrameInterval = 0;
  const webrtc::VideoEncoder::Settings settings(
      webrtc::VideoEncoder::Capabilities(false), 1, 1200);
  if (encoder->InitEncode(&codec, settings) != WEBRTC_VIDEO_CODEC_OK) {
    return nullptr;
  }
  webrtc::VideoBitrateAllocation bitrate;
  bitrate.SetBitrate(0, 0, kilobits_per_second * 1000);
  encoder->SetRates(webrtc::VideoEncoder::RateControlParameters(
      bitrate, static_cast<double>(frames_per_second)));
  return std::make_unique<ClipEncoder>(std::move(encoder), width, height);
}

}  // namespace livekit_ffi
