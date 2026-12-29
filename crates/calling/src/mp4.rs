//! Writes MP4 files: one or two tracks, with everything a player needs before the media.

pub struct Sample {
    pub bytes: Vec<u8>,
    /// In the time of the track.
    pub duration: u32,
    /// A player can start here.
    pub key: bool,
}

pub enum Media {
    Sound,
    Picture { width: u16, height: u16 },
}

pub struct Track {
    pub media: Media,
    /// Ticks in a second.
    pub timescale: u32,
    /// The entry of `stsd`: how to decode the samples.
    pub entry: Vec<u8>,
    pub samples: Vec<Sample>,
    /// Samples at the start that are not played, in the time of the track.
    pub skipped: u32,
    /// What is played, in the time of the track.
    pub played: u32,
}

/// The time of the whole film.
const MOVIE_TIMESCALE: u32 = 48_000;
const MATRIX: [u32; 9] = [0x1_0000, 0, 0, 0, 0x1_0000, 0, 0, 0, 0x4000_0000];

pub fn atom(kind: &[u8; 4], body: &[&[u8]]) -> Vec<u8> {
    let length = 8 + body.iter().map(|part| part.len()).sum::<usize>();
    let mut out = Vec::with_capacity(length);
    out.extend((length as u32).to_be_bytes());
    out.extend(kind);
    body.iter().for_each(|part| out.extend(*part));
    out
}

pub fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_be_bytes())
        .collect()
}

/// A second of one track. The seconds of the tracks take turns, so a player reads on without
/// jumping through the file.
struct Chunk {
    track: usize,
    samples: std::ops::Range<usize>,
}

impl Track {
    fn seconds(&self) -> Vec<std::ops::Range<usize>> {
        let (mut chunks, mut start, mut time) = (Vec::new(), 0, 0u64);
        for (index, sample) in self.samples.iter().enumerate() {
            time += u64::from(sample.duration);
            if time >= u64::from(self.timescale) * (chunks.len() as u64 + 1) {
                chunks.push(start..index + 1);
                start = index + 1;
            }
        }
        if start < self.samples.len() {
            chunks.push(start..self.samples.len());
        }
        chunks
    }

    fn in_movie_time(&self, ticks: u32) -> u32 {
        (u64::from(ticks) * u64::from(MOVIE_TIMESCALE) / u64::from(self.timescale)) as u32
    }

    fn atom(&self, id: u32, chunks: &[(&Chunk, u32)]) -> Vec<u8> {
        let count = self.samples.len() as u32;
        let whole: u32 = self.samples.iter().map(|sample| sample.duration).sum();
        let sizes: Vec<u32> = self
            .samples
            .iter()
            .map(|one| one.bytes.len() as u32)
            .collect();
        let times = runs(self.samples.iter().map(|sample| sample.duration));
        let mut held = Vec::new();
        for (index, (chunk, _)) in chunks.iter().enumerate() {
            let samples = chunk.samples.len() as u32;
            if held.last().is_none_or(|(_, last)| *last != samples) {
                held.push((index as u32 + 1, samples));
            }
        }
        let held_words: Vec<u32> = held
            .iter()
            .flat_map(|(at, count)| [*at, *count, 1])
            .collect();
        let time_words: Vec<u32> = times
            .iter()
            .flat_map(|(many, time)| [*many, *time])
            .collect();
        let places: Vec<u32> = chunks.iter().map(|(_, place)| *place).collect();
        let keys: Vec<u32> = (1..)
            .zip(&self.samples)
            .filter_map(|(number, sample)| sample.key.then_some(number))
            .collect();
        let table = atom(
            b"stbl",
            &[
                &atom(b"stsd", &[&words(&[0, 1]), &self.entry]),
                &atom(
                    b"stts",
                    &[&words(&[0, times.len() as u32]), &words(&time_words)],
                ),
                // Without this table every sample is a start.
                &if keys.len() == self.samples.len() {
                    Vec::new()
                } else {
                    atom(b"stss", &[&words(&[0, keys.len() as u32]), &words(&keys)])
                },
                &atom(
                    b"stsc",
                    &[&words(&[0, held.len() as u32]), &words(&held_words)],
                ),
                &atom(b"stsz", &[&words(&[0, 0, count]), &words(&sizes)]),
                &atom(
                    b"stco",
                    &[&words(&[0, places.len() as u32]), &words(&places)],
                ),
            ],
        );
        let (header, kind, name, volume, sides) = match self.media {
            Media::Sound => (
                atom(b"smhd", &[&words(&[0, 0])]),
                b"soun",
                &b"Sound\0"[..],
                0x0100_0000,
                [0, 0],
            ),
            Media::Picture { width, height } => (
                atom(b"vmhd", &[&words(&[1, 0, 0])]),
                b"vide",
                &b"Video\0"[..],
                0,
                [u32::from(width) << 16, u32::from(height) << 16],
            ),
        };
        let data = atom(b"dref", &[&words(&[0, 1]), &atom(b"url ", &[&words(&[1])])]);
        let media = atom(b"minf", &[&header, &atom(b"dinf", &[&data]), &table]);
        let mdia = atom(
            b"mdia",
            &[
                // Undetermined language.
                &atom(
                    b"mdhd",
                    &[&words(&[0, 0, 0, self.timescale, whole, 0x55C4_0000])],
                ),
                &atom(b"hdlr", &[&words(&[0, 0]), kind, &words(&[0, 0, 0]), name]),
                &media,
            ],
        );
        let played = self.in_movie_time(self.played);
        let tkhd = atom(
            b"tkhd",
            &[
                &words(&[7, 0, 0, id, 0, played, 0, 0, 0, volume]),
                &words(&MATRIX),
                &words(&sides),
            ],
        );
        let edit = atom(b"elst", &[&words(&[0, 1, played, self.skipped, 0x1_0000])]);
        atom(b"trak", &[&tkhd, &atom(b"edts", &[&edit]), &mdia])
    }
}

/// How often each value follows itself.
fn runs(values: impl Iterator<Item = u32>) -> Vec<(u32, u32)> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for value in values {
        match runs.last_mut() {
            Some((many, last)) if *last == value => *many += 1,
            _ => runs.push((1, value)),
        }
    }
    runs
}

pub fn file(brand: &[u8; 4], brands: &[u8], tracks: &[Track]) -> Vec<u8> {
    let mut chunks: Vec<(usize, Chunk)> = tracks
        .iter()
        .enumerate()
        .flat_map(|(track, one)| {
            let seconds = one.seconds().into_iter().enumerate();
            seconds.map(move |(second, samples)| (second, Chunk { track, samples }))
        })
        .collect();
    chunks.sort_by_key(|(second, chunk)| (*second, chunk.track));
    let ftyp = atom(b"ftyp", &[brand, &words(&[0]), brands]);
    let played = |track: &Track| track.in_movie_time(track.played);
    let length = tracks.iter().map(played).max().unwrap_or_default();
    // `moov` comes first so a player can start before it has the whole file. It names the places
    // of the media behind it, so it is built twice: its length does not depend on the numbers.
    let head = |media_at: u32| {
        let mut place = media_at;
        let places: Vec<(&Chunk, u32)> = chunks
            .iter()
            .map(|(_, chunk)| {
                let at = place;
                let samples = &tracks[chunk.track].samples[chunk.samples.clone()];
                place += samples
                    .iter()
                    .map(|one| one.bytes.len() as u32)
                    .sum::<u32>();
                (chunk, at)
            })
            .collect();
        let mvhd = atom(
            b"mvhd",
            &[
                &words(&[
                    0,
                    0,
                    0,
                    MOVIE_TIMESCALE,
                    length,
                    0x1_0000,
                    0x0100_0000,
                    0,
                    0,
                ]),
                &words(&MATRIX),
                &words(&[0, 0, 0, 0, 0, 0, tracks.len() as u32 + 1]),
            ],
        );
        let mut body = mvhd;
        for (index, track) in tracks.iter().enumerate() {
            let own: Vec<(&Chunk, u32)> = places
                .iter()
                .filter(|(chunk, _)| chunk.track == index)
                .copied()
                .collect();
            body.extend(track.atom(index as u32 + 1, &own));
        }
        atom(b"moov", &[&body])
    };
    let media_at = (ftyp.len() + head(0).len() + 8) as u32;
    let mut file = ftyp;
    file.extend(head(media_at));
    let media: Vec<&[u8]> = chunks
        .iter()
        .flat_map(|(_, chunk)| &tracks[chunk.track].samples[chunk.samples.clone()])
        .map(|sample| sample.bytes.as_slice())
        .collect();
    file.extend(atom(b"mdat", &media));
    file
}
