//! Turns pictures and sound into the file a video clip is: H.264 and AAC in an MP4.

use webrtc_sys::clip_encoder::{ClipEncoderPtr, ffi::new_clip_encoder};

use crate::mp4::{self, Media, Sample, Track, atom, words};
use crate::voice_file::VoiceFile;

const FRAMES_PER_SECOND: u32 = 30;
/// 720p of a face. A minute stays under 20 MB.
const KILOBITS_PER_SECOND: u32 = 2_500;
/// The time between two pictures a player can start at.
const KEY_EVERY_MS: u32 = 2_000;
const TICKS_PER_MS: u32 = 90;

const PARTITION_KEY: u8 = 5;
const SEQUENCE_SETTINGS: u8 = 7;
const PICTURE_SETTINGS: u8 = 8;
const DELIMITER: u8 = 9;

pub struct ClipFile {
    encoder: ClipEncoderPtr,
    sound: VoiceFile,
    size: (u16, u16),
    /// The settings of the encoder, which an MP4 keeps apart from the pictures.
    settings: Option<(Vec<u8>, Vec<u8>)>,
    pictures: Vec<(u32, Sample)>,
    last_key: Option<u32>,
}

impl ClipFile {
    /// Both sides have to be even.
    pub fn new(width: u16, height: u16) -> Result<ClipFile, String> {
        let encoder = new_clip_encoder(
            i32::from(width),
            i32::from(height),
            FRAMES_PER_SECOND,
            KILOBITS_PER_SECOND,
        );
        if encoder.is_null() {
            return Err(format!("no video encoder for {width}x{height}"));
        }
        Ok(ClipFile {
            encoder,
            sound: VoiceFile::new(),
            size: (width, height),
            settings: None,
            pictures: Vec::new(),
            last_key: None,
        })
    }

    /// Mono at [`crate::voice_file::RATE`].
    pub fn push_sound(&mut self, samples: &[f32]) -> Result<(), String> {
        self.sound.push(samples)
    }

    /// Tight I420 planes, shown from `at_ms` on. One that is not later than the last is left out.
    pub fn push_picture(&mut self, i420: &[u8], at_ms: u32) -> Result<(), String> {
        if self.pictures.last().is_some_and(|(last, _)| at_ms <= *last) {
            return Ok(());
        }
        let key = self
            .last_key
            .is_none_or(|last| at_ms - last >= KEY_EVERY_MS);
        let encoded = self.encoder.pin_mut().encode(i420, at_ms, key);
        let mut bytes = Vec::with_capacity(encoded.len());
        let (mut whole, mut sequence, mut picture) = (false, None, None);
        for unit in units(&encoded) {
            match unit.first().map(|first| first & 0x1f) {
                Some(SEQUENCE_SETTINGS) => sequence = Some(unit.to_vec()),
                Some(PICTURE_SETTINGS) => picture = Some(unit.to_vec()),
                Some(DELIMITER) | None => {}
                Some(kind) => {
                    whole |= kind == PARTITION_KEY;
                    bytes.extend((unit.len() as u32).to_be_bytes());
                    bytes.extend(unit);
                }
            }
        }
        if let (None, Some(sequence), Some(picture)) = (&self.settings, sequence, picture) {
            self.settings = Some((sequence, picture));
        }
        if bytes.is_empty() || self.settings.is_none() {
            return Err("the video encoder failed".to_owned());
        }
        if whole {
            self.last_key = Some(at_ms);
        }
        let sample = Sample {
            bytes,
            duration: 0,
            key: whole,
        };
        self.pictures.push((at_ms, sample));
        Ok(())
    }

    /// The last picture stays until `length_ms`. The first one starts with the sound.
    pub fn finish(self, length_ms: u32) -> Result<Vec<u8>, String> {
        let (sequence, picture) = self.settings.ok_or("nothing was recorded")?;
        let (width, height) = self.size;
        let ends: Vec<u32> = (self.pictures.iter().skip(1).map(|(at, _)| *at))
            .chain([length_ms])
            .collect();
        let mut from = 0;
        let mut samples = Vec::with_capacity(ends.len());
        for ((_, sample), end) in self.pictures.into_iter().zip(ends) {
            let duration = end.saturating_sub(from).max(1) * TICKS_PER_MS;
            samples.push(Sample { duration, ..sample });
            from = end;
        }
        let played = samples.iter().map(|sample| sample.duration).sum();
        let video = Track {
            media: Media::Picture { width, height },
            timescale: 1000 * TICKS_PER_MS,
            entry: picture_entry(self.size, &sequence, &picture),
            samples,
            skipped: 0,
            played,
        };
        Ok(mp4::file(
            b"isom",
            b"isomiso2avc1mp41",
            &[video, self.sound.into_track()],
        ))
    }
}

/// The parts of an H.264 stream, which are apart by `00 00 01`.
fn units(stream: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut at = 0;
    while at + 3 <= stream.len() {
        if stream[at..at + 3] == [0, 0, 1] {
            starts.push(at);
            at += 3;
        } else {
            at += 1;
        }
    }
    let ends = starts.iter().skip(1).copied().chain([stream.len()]);
    let part = |(start, end): (&usize, usize)| {
        let mut part = &stream[start + 3..end];
        // A unit ends with a one, so zeros behind it belong to the next mark.
        while let [rest @ .., 0] = part {
            part = rest;
        }
        part
    };
    starts.iter().zip(ends).map(part).collect()
}

fn picture_entry((width, height): (u16, u16), sequence: &[u8], picture: &[u8]) -> Vec<u8> {
    let with_length = |unit: &[u8]| [&(unit.len() as u16).to_be_bytes(), unit].concat();
    let config = atom(
        b"avcC",
        &[
            // Profile, constraints and level are in the sequence settings; lengths have 4 bytes.
            &[1, sequence[1], sequence[2], sequence[3], 0xff, 0xe1],
            &with_length(sequence),
            &[1],
            &with_length(picture),
        ],
    );
    let size = u32::from(width) << 16 | u32::from(height);
    atom(
        b"avc1",
        &[
            &[0, 0, 0, 0, 0, 0, 0, 1],
            &words(&[0, 0, 0, 0, size, 0x0048_0000, 0x0048_0000, 0]),
            &[0, 1],
            &[0; 32],
            &[0, 24, 0xff, 0xff],
            &config,
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice_file::RATE;

    fn gray(width: usize, height: usize, light: u8) -> Vec<u8> {
        let mut planes = vec![light; width * height];
        planes.resize(width * height * 3 / 2, 128);
        planes
    }

    fn clip(seconds: u32) -> Vec<u8> {
        let mut file = ClipFile::new(320, 240).unwrap();
        for frame in 0..seconds * 10 {
            let picture = gray(320, 240, (frame * 5 % 200) as u8 + 20);
            file.push_picture(&picture, frame * 100).unwrap();
            file.push_sound(&vec![0.1; RATE as usize / 10]).unwrap();
        }
        file.finish(seconds * 1000).unwrap()
    }

    #[test]
    fn a_clip_has_pictures_and_sound() {
        let file = clip(5);
        let find = |kind: &[u8]| file.windows(4).filter(|window| *window == kind).count();
        assert_eq!(&file[4..12], b"ftypisom");
        assert_eq!((find(b"avc1"), find(b"mp4a"), find(b"trak")), (2, 1, 2));
        if let Ok(path) = std::env::var("RUSTY_CLIP_FILE") {
            std::fs::write(path, &file).unwrap();
        }
    }

    #[test]
    fn an_odd_size_is_refused_and_an_old_picture_left_out() {
        assert!(ClipFile::new(321, 240).is_err());
        let mut file = ClipFile::new(320, 240).unwrap();
        let picture = gray(320, 240, 90);
        file.push_picture(&picture, 100).unwrap();
        file.push_picture(&picture, 100).unwrap();
        assert_eq!(file.pictures.len(), 1);
        assert!(file.push_picture(&picture[1..], 200).is_err());
        assert!(ClipFile::new(320, 240).unwrap().finish(10).is_err());
    }

    #[test]
    fn a_stream_is_cut_at_its_marks() {
        let stream = [0, 0, 0, 1, 7, 1, 0, 0, 0, 1, 8, 2, 0, 0, 1, 5, 0, 3];
        assert_eq!(units(&stream), [&[7, 1][..], &[8, 2], &[5, 0, 3]]);
    }
}
