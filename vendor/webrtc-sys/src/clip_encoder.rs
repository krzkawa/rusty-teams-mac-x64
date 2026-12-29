//! H.264 for a recorded video clip, without a call.

#[cxx::bridge(namespace = "livekit_ffi")]
pub mod ffi {
    unsafe extern "C++" {
        include!("livekit/clip_encoder.h");

        type ClipEncoder;

        /// Null when the encoder does not take the size.
        fn new_clip_encoder(
            width: i32,
            height: i32,
            frames_per_second: u32,
            kilobits_per_second: u32,
        ) -> UniquePtr<ClipEncoder>;

        /// Tight I420 planes to one Annex B picture, empty when the encoder failed.
        fn encode(
            self: Pin<&mut ClipEncoder>,
            i420: &[u8],
            milliseconds: u32,
            key: bool,
        ) -> Vec<u8>;
    }
}

// SAFETY: OpenH264 is not bound to a thread, and `encode` takes the encoder exclusively.
unsafe impl Send for ffi::ClipEncoder {}

pub type ClipEncoderPtr = cxx::UniquePtr<ffi::ClipEncoder>;
