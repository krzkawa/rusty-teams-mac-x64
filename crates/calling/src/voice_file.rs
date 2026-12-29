//! Turns recorded speech into the file a voice message is: AAC in an MP4, as the phone apps send it.

use rusty_aac::{AacEncoder, AacEncoderConfig, audio_specific_config_bytes};

use crate::mp4::{self, Media, Sample, Track, atom, words};

pub const RATE: u32 = 48_000;
/// Enough for a voice, and a minute stays under half a megabyte.
const BITS_PER_SECOND: u32 = 56_000;
const FRAME: u32 = 1024;

pub struct VoiceFile {
    encoder: AacEncoder,
    packets: Vec<Vec<u8>>,
    samples: u64,
}

impl VoiceFile {
    pub fn new() -> VoiceFile {
        let mut encoder = AacEncoder::new(AacEncoderConfig {
            bitrate_bps: BITS_PER_SECOND,
            ..AacEncoderConfig::default()
        });
        encoder.set_streaming(true);
        VoiceFile {
            encoder,
            packets: Vec::new(),
            samples: 0,
        }
    }

    /// Mono at [`RATE`].
    pub fn push(&mut self, samples: &[f32]) -> Result<(), String> {
        self.encoder
            .push_pcm(samples, 1, RATE)
            .map_err(|error| error.to_string())?;
        self.samples += samples.len() as u64;
        self.collect();
        Ok(())
    }

    fn collect(&mut self) {
        while let Ok(packet) = self.encoder.next_packet() {
            self.packets.push(packet.data);
        }
    }

    pub fn finish(self) -> Vec<u8> {
        mp4::file(b"M4A ", b"M4A mp42isom", &[self.into_track()])
    }

    pub(crate) fn into_track(mut self) -> Track {
        self.encoder.finish();
        self.collect();
        let packets = self.packets.into_iter();
        let config = audio_specific_config_bytes(RATE, 1);
        Track {
            media: Media::Sound,
            timescale: RATE,
            entry: atom(
                b"mp4a",
                &[
                    &[0, 0, 0, 0, 0, 0, 0, 1],
                    &words(&[0, 0]),
                    &[0, 1, 0, 16, 0, 0, 0, 0],
                    &words(&[RATE << 16]),
                    &esds(&config),
                ],
            ),
            samples: packets
                .map(|bytes| Sample {
                    bytes,
                    duration: FRAME,
                    key: true,
                })
                .collect(),
            // The encoder starts with one frame of silence, which the file tells players to skip.
            skipped: FRAME,
            played: self.samples.min(u64::from(u32::MAX)) as u32,
        }
    }
}

/// The description of the sound for the decoder. Every length here fits one byte.
fn esds(config: &[u8]) -> Vec<u8> {
    let tagged = |tag: u8, body: &[&[u8]]| {
        let length = body.iter().map(|part| part.len()).sum::<usize>();
        let mut out = vec![tag, length as u8];
        body.iter().for_each(|part| out.extend(*part));
        out
    };
    let decoder = tagged(
        4,
        &[
            &[0x40, 0x15, 0, 0x18, 0],
            &words(&[BITS_PER_SECOND * 2, BITS_PER_SECOND]),
            &tagged(5, &[config]),
        ],
    );
    let stream = tagged(3, &[&[0, 1, 0], &decoder, &tagged(6, &[&[2]])]);
    atom(b"esds", &[&words(&[0]), &stream])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(bytes: &[u8]) -> usize {
        u32::from_be_bytes(bytes.try_into().unwrap()) as usize
    }

    #[test]
    fn the_file_names_the_place_of_the_sound() {
        let mut file = VoiceFile::new();
        file.push(&vec![0.1; RATE as usize]).unwrap();
        let file = file.finish();
        let (mut at, mut kinds) = (0, Vec::new());
        while at < file.len() {
            kinds.push(String::from_utf8(file[at + 4..at + 8].to_vec()).unwrap());
            at += number(&file[at..at + 4]);
        }
        assert_eq!((at, kinds.join(" ")), (file.len(), "ftyp moov mdat".into()));
        let find = |kind: &[u8]| file.windows(4).position(|window| window == kind).unwrap();
        let table = find(b"stco");
        assert_eq!(number(&file[table + 12..table + 16]), find(b"mdat") + 4);
    }
}
