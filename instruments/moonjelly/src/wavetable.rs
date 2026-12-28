//! Eight original wavetables, built from harmonic recipes once per process and shared.
use shared::dsp::Rng;
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub const NAMES: [&str; 8] = ["Glow", "Hollow", "Vowels", "Pipes", "Glass", "Ripple", "Sweep", "Shards"];
const SIZE: usize = 2048;
const FRAMES: usize = 16;
/// Copies holding 1, 2, 4 ... 256 harmonics, so high notes don't alias
const BANDS: usize = 9;
const TOP: usize = 1 << (BANDS - 1);

pub struct Tables(Vec<f32>);

/// Strength of harmonic `n` in table `kind` at position `t`
fn harmonic(kind: usize, t: f32, n: usize) -> f32 {
    let h = n as f32;
    let bump = |centre: f32, width: f32| (-((h - centre) / width).powi(2)).exp();
    match kind {
        0 => h.powf(-4.0 + 3.0 * t),
        1 => if n % 2 == 1 { h.powf(-1.2) * (0.15 + (h * t * 0.9).cos().abs()) } else { 0.12 * t / h },
        2 => {
            // three formants gliding through five mouth shapes, for a voice around 130 Hz
            const F: [[f32; 3]; 5] = [[2.4, 4.8, 18.0], [5.6, 8.4, 19.0], [4.0, 14.5, 19.5], [2.1, 17.5, 23.0], [3.6, 6.4, 18.5]];
            let p = t * 3.999;
            let (i, f) = (p as usize, p.fract());
            let at = |k: usize| F[i][k] + (F[i + 1][k] - F[i][k]) * f;
            0.12 / h + bump(at(0), 1.3) + 0.6 * bump(at(1), 1.6) + 0.3 * bump(at(2), 2.2)
        }
        3 => {
            const BARS: [usize; 9] = [1, 2, 3, 4, 6, 8, 10, 12, 16];
            BARS.iter().position(|b| *b == n).map_or(0.0, |i| {
                (1.0 - (i as f32 - t * 8.0).abs() * 0.28).max(0.0) + if i == 0 { 0.7 } else { 0.0 }
            })
        }
        4 => {
            const PARTIALS: [usize; 8] = [1, 3, 7, 11, 17, 23, 31, 41];
            PARTIALS.iter().position(|b| *b == n).map_or(0.0, |i| (-(i as f32) * (1.3 - 1.15 * t)).exp())
        }
        5 => (std::f32::consts::PI * h * (0.5 - 0.46 * t)).sin().abs() / h,
        6 => 0.5 / h * (if h < 1.0 + 60.0 * t * t { 1.0 } else { 0.1 }) + 0.5 * bump(1.0 + 60.0 * t * t, 1.2 + 3.0 * t),
        _ => {
            let mut r = Rng(0x9E37_79B9u32.wrapping_mul((n + 311 * (t * 15.0).round() as usize) as u32 + 1) | 1);
            for _ in 0..6 {
                r.next();
            }
            r.next().powi(2) * h.powf(-0.7)
        }
    }
}

impl Tables {
    pub fn get() -> &'static Tables {
        static T: OnceLock<Tables> = OnceLock::new();
        T.get_or_init(Self::build)
    }
    fn build() -> Self {
        let sine: Vec<f32> = (0..SIZE).map(|i| (TAU * i as f32 / SIZE as f32).sin()).collect();
        let mut out = Vec::with_capacity(NAMES.len() * FRAMES * BANDS * SIZE);
        for kind in 0..NAMES.len() {
            for frame in 0..FRAMES {
                let t = frame as f32 / (FRAMES - 1) as f32;
                let amps: Vec<f32> = (1..=TOP).map(|n| harmonic(kind, t, n)).collect();
                // even loudness, held back where a wave is spiky
                let rms = (amps.iter().map(|a| a * a).sum::<f32>() * 0.5).sqrt();
                let mut wave = vec![0.0f32; SIZE];
                let start = out.len();
                for (n, a) in (1..=TOP).zip(&amps) {
                    if *a > 1e-5 {
                        // spread phases keep crests low; each harmonic keeps its phase in all frames
                        let phase = (n * n * 97) % SIZE;
                        let phase = if kind == 0 || kind == 5 { 0 } else { phase };
                        for (i, w) in wave.iter_mut().enumerate() {
                            *w += a * sine[(i * n + phase) % SIZE];
                        }
                    }
                    if n.is_power_of_two() {
                        out.extend_from_slice(&wave);
                    }
                }
                let peak = wave.iter().fold(0.0f32, |p, w| p.max(w.abs()));
                let gain = (0.5 / rms).min(1.2 / peak);
                out[start..].iter_mut().for_each(|w| *w *= gain);
            }
        }
        Self(out)
    }
    /// `dt` is cycles per sample, `pos` 0..1 through the table
    #[inline]
    pub fn read(&self, kind: usize, pos: f32, ph: f32, dt: f32) -> f32 {
        let room = (0.5 / dt.max(1e-6)).max(1.0) as usize;
        let band = (room.ilog2() as usize).min(BANDS - 1);
        let f = pos.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
        let (a, mix) = (f as usize, f.fract());
        let x = ph * SIZE as f32;
        let (i, g) = (x as usize % SIZE, x.fract());
        let at = |frame: usize| {
            let s = ((kind * FRAMES + frame) * BANDS + band) * SIZE;
            let (p, q) = (self.0[s + i], self.0[s + (i + 1) % SIZE]);
            p + (q - p) * g
        };
        let (p, q) = (at(a), at((a + 1).min(FRAMES - 1)));
        p + (q - p) * mix
    }
}
