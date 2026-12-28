//! Scratch, never committed: times Vision on a moving photo. vision_bench <photo> <out_dir>
#[cfg(target_os = "macos")] const BUILD: &str = "new";
#[cfg(target_os = "macos")] const KEEPS: bool = true;
#[cfg(target_os = "macos")] fn make(quality: calling::segmentation::vision::Quality) -> calling::segmentation::vision::FixedVision { calling::segmentation::vision::FixedVision::new(quality) }
#[cfg(target_os = "macos")]
fn main() {
    use calling::blur::MaskInference as _;
    use calling::segmentation::vision::Quality;
    use std::time::Instant;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let photo = image::open(&args[0]).unwrap().resize_to_fill(1500, 720, image::imageops::FilterType::Triangle).to_rgba8();
    let frame = |x: u32| {
        let part = image::imageops::crop_imm(&photo, x, 0, 1280, 720).to_image();
        calling::camera::i420_from_rgba(part.as_raw(), 1280, 720)
    };
    // Moves 4 pixels a frame, stands still, then jumps.
    let path: Vec<u32> = (0..50).map(|i| i * 4).chain(std::iter::repeat_n(200, 40)).chain(std::iter::repeat_n(0, 30)).collect();
    for quality in [Quality::Balanced, Quality::Fast] {
        let mut truth: Vec<Vec<f32>> = Vec::new();
        for keep in [false, true] {
            if keep && !KEEPS { continue; }
            let mut vision = make(quality);
            let mut times = Vec::new();
            let mut masks: Vec<Vec<f32>> = Vec::new();
            for &x in &path {
                let buffer = frame(x);
                if !keep { vision = make(quality); }
                let started = Instant::now();
                let mask = vision.infer(buffer).unwrap();
                times.push(started.elapsed().as_secs_f64() * 1000.);
                if masks.is_empty() { println!("mask {}x{}", mask.width, mask.height); }
                masks.push(mask.values);
            }
            let first = times[0];
            let mut sorted = times[1..].to_vec();
            sorted.sort_by(f64::total_cmp);
            let diff = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).abs() as f64).sum::<f64>() / a.len() as f64;
            let still: f64 = (55..90).map(|i| diff(&masks[i], &masks[i - 1])).sum::<f64>() / 35.;
            println!("{BUILD} {quality:?} keep={keep}: first {first:.1} ms, median {:.1}, p90 {:.1}, max {:.1}; change while still {still:.5}", sorted[sorted.len() / 2], sorted[sorted.len() * 9 / 10], sorted[sorted.len() - 1]);
            if !keep { truth = masks.clone(); }
            else {
                let at = |i: usize| diff(&masks[i], &truth[i]);
                println!("  against a new request: moving {:.4}, still {:.4}, after the jump {:.4} {:.4} {:.4} {:.4} {:.4}", (10..50).map(at).sum::<f64>() / 40., at(88), at(90), at(91), at(92), at(95), at(115));
            }
            let last = masks.last().unwrap();
            let covered = last.iter().filter(|v| **v >= 0.5).count() as f64 / last.len() as f64;
            println!("  person covers {:.3}", covered);
            std::fs::write(format!("{}/{BUILD}-{quality:?}-{keep}.f32", args[1]), masks[88].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    }
}
#[cfg(not(target_os = "macos"))]
fn main() {}
