//! Building blocks for analogue-style voices. No plugin framework types in here.
use std::f32::consts::PI;

/// Control-rate divider: envelopes, LFOs and pitch update once per this many samples.
pub const CTL: usize = 16;

/// Rational tanh, monotonic, hard-limited beyond +-3.
#[inline]
pub fn sat(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// One-pole smoothing coefficient for a step of `dt` seconds and time constant `tau`.
#[inline]
pub fn coef(dt: f32, tau: f32) -> f32 {
    1.0 - (-dt / tau).exp()
}

#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    /// White noise in -1..1
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 * (1.0 / 2147483648.0)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Idle,
    Attack,
    Decay,
    Release,
}

/// RC-curve ADSR. The attack aims past its peak, as a capacitor charging to the rail would.
#[derive(Clone)]
pub struct Env {
    pub stage: Stage,
    pub v: f32,
}
impl Default for Env {
    fn default() -> Self {
        Self { stage: Stage::Idle, v: 0.0 }
    }
}
impl Env {
    pub fn gate(&mut self, on: bool) {
        if on {
            self.stage = Stage::Attack
        } else if self.stage != Stage::Idle {
            self.stage = Stage::Release
        }
    }
    pub fn step(&mut self, a: f32, d: f32, s: f32, r: f32) {
        match self.stage {
            Stage::Attack => {
                self.v += (1.3 - self.v) * a;
                if self.v >= 1.0 {
                    self.v = 1.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => self.v += (s - self.v) * d,
            Stage::Release => {
                self.v += (-0.001 - self.v) * r;
                if self.v <= 0.0 {
                    *self = Self::default();
                }
            }
            Stage::Idle => {}
        }
    }
}

#[derive(Clone, Default)]
pub struct Lfo {
    pub ph: f32,
    hold: f32,
}
impl Lfo {
    /// Shapes: 0 sine, 1 ramp, 2 saw, 3 square, 4 random steps
    pub fn step(&mut self, inc: f32, shape: usize, rng: &mut Rng) -> f32 {
        self.ph += inc;
        if self.ph >= 1.0 {
            self.ph -= self.ph.floor();
            self.hold = rng.next();
        }
        match shape {
            0 => (2.0 * PI * self.ph).sin(),
            1 => 2.0 * self.ph - 1.0,
            2 => 1.0 - 2.0 * self.ph,
            3 => if self.ph < 0.5 { 1.0 } else { -1.0 },
            _ => self.hold,
        }
    }
}

#[inline]
fn wrap(p: f32) -> f32 {
    if p >= 1.0 { p - 1.0 } else { p }
}
/// Residual that band-limits a step of height 2
#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}
/// Residual that band-limits a corner
#[inline]
fn blamp(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt - 1.0;
        -t * t * t / 3.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt + 1.0;
        t * t * t / 3.0
    } else {
        0.0
    }
}

/// Oscillator morphing triangle > saw > pulse, with a square locked one octave below.
#[derive(Clone, Default)]
pub struct Osc {
    pub ph: f32,
    sub: f32,
}
impl Osc {
    /// `dt` is cycles per sample. Returns (main, sub).
    #[inline]
    pub fn tick(&mut self, dt: f32, wave: f32, pw: f32) -> (f32, f32) {
        self.ph = wrap(self.ph + dt);
        self.sub = wrap(self.sub + dt * 0.5);
        let ph = self.ph;
        let mut out = 0.0;
        if wave < 0.5 {
            let t = 4.0 * (ph - 0.5).abs() - 1.0
                + 4.0 * dt * (blamp(wrap(ph + 0.5), dt) - blamp(ph, dt));
            out += t * (1.0 - 2.0 * wave);
        }
        if wave > 0.0 {
            let w = if wave < 0.5 { 2.0 * wave } else { 2.0 - 2.0 * wave };
            out += (2.0 * ph - 1.0 - blep(ph, dt)) * w;
        }
        if wave > 0.5 {
            let step = if ph < pw { 1.0 } else { -1.0 };
            let p = step + blep(ph, dt) - blep(wrap(ph + 1.0 - pw), dt);
            // the second bracket removes the DC a narrow pulse carries
            out += (p - (2.0 * pw - 1.0)) * 0.8 * (2.0 * wave - 1.0);
        }
        let h = dt * 0.5;
        let sq = if self.sub < 0.5 { 1.0 } else { -1.0 };
        (out, sq + blep(self.sub, h) - blep(wrap(self.sub + 0.5), h))
    }
}

/// Four-pole zero-delay ladder. The loop is solved linearly, then saturated at its input.
#[derive(Clone, Default)]
pub struct Ladder([f32; 4]);
impl Ladder {
    /// Converts a cutoff to the per-stage gain expected by `tick`
    pub fn gain(fc: f32, sr: f32) -> f32 {
        let g = (PI * fc / sr).tan();
        g / (1.0 + g)
    }
    /// `k` is feedback; the loop self-oscillates from about 4.
    #[inline]
    pub fn tick(&mut self, x: f32, g: f32, k: f32) -> f32 {
        let s = &mut self.0;
        let x = x * (1.0 + 0.45 * k); // returns some of the bass that feedback removes
        let state = (1.0 - g) * (s[3] + g * (s[2] + g * (s[1] + g * s[0])));
        let g4 = g * g * g * g;
        let y4 = (g4 * x + state) / (1.0 + k * g4);
        let mut u = sat((x - k * y4) * 0.7) * (1.0 / 0.7);
        for z in s.iter_mut() {
            let v = (u - *z) * g;
            u = v + *z;
            *z = u + v;
        }
        u
    }
}

/// 2x decimator, 31-tap half-band FIR
#[derive(Clone)]
pub struct Decimator {
    c: [f32; 31],
    z: [f32; 62],
    p: usize,
}
impl Default for Decimator {
    fn default() -> Self {
        let mut c = [0.0f32; 31];
        for (i, c) in c.iter_mut().enumerate() {
            let n = i as f32 - 15.0;
            let sinc = if i == 15 { 0.5 } else { (PI * n * 0.5).sin() / (PI * n) };
            let a = 2.0 * PI * (i as f32 + 1.0) / 32.0;
            *c = sinc * (0.42 - 0.5 * a.cos() + 0.08 * (2.0 * a).cos());
        }
        let sum: f32 = c.iter().sum();
        c.iter_mut().for_each(|c| *c /= sum);
        Self { c, z: [0.0; 62], p: 0 }
    }
}
impl Decimator {
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.p = if self.p == 0 { 30 } else { self.p - 1 };
        self.z[self.p] = x;
        self.z[self.p + 31] = x;
    }
    #[inline]
    pub fn get(&self) -> f32 {
        self.c.iter().zip(&self.z[self.p..self.p + 31]).map(|(c, z)| c * z).sum()
    }
}

/// Delay line with fractional reads. Tap before writing the current sample.
#[derive(Clone, Default)]
pub struct Line {
    b: Vec<f32>,
    w: usize,
    lp: f32,
    hp: f32,
}
impl Line {
    pub fn new(n: usize) -> Self {
        Self { b: vec![0.0; n], ..Default::default() }
    }
    pub fn clear(&mut self) {
        self.b.fill(0.0);
        (self.lp, self.hp) = (0.0, 0.0);
    }
    #[inline]
    pub fn put(&mut self, x: f32) {
        self.b[self.w] = x;
        self.w = if self.w + 1 == self.b.len() { 0 } else { self.w + 1 };
    }
    #[inline]
    pub fn tap(&self, d: f32) -> f32 {
        let n = self.b.len();
        let whole = d as usize;
        let f = d - whole as f32;
        let i = (self.w + n - whole) % n;
        let j = if i == 0 { n - 1 } else { i - 1 };
        self.b[i] + f * (self.b[j] - self.b[i])
    }
}

const LINE_MS: [f32; 8] = [31.3, 37.9, 43.1, 49.7, 57.1, 64.9, 73.7, 83.3];
const DIFF_MS: [f32; 4] = [4.77, 3.59, 12.73, 9.31];

/// Eight-line feedback delay network with input diffusion and slow line modulation.
pub struct Reverb {
    lines: Vec<Line>,
    diff: Vec<Line>,
    sr: f32,
    size: f32,
    ph: f32,
    tone: f32,
    low: f32,
    fb: [f32; 8],
}
impl Reverb {
    pub fn new(sr: f32) -> Self {
        Self {
            lines: vec![Line::new((0.25 * sr) as usize + 8); 8],
            diff: vec![Line::new((0.03 * sr) as usize + 8); 4],
            sr,
            size: 0.6,
            ph: 0.0,
            tone: 0.5,
            low: 0.005,
            fb: [0.0; 8],
        }
    }
    pub fn clear(&mut self) {
        for l in self.lines.iter_mut().chain(&mut self.diff) {
            l.b.fill(0.0);
            (l.lp, l.hp) = (0.0, 0.0);
        }
    }
    /// Seconds to fall 60 dB for a decay fader position
    pub const DECAY: (f32, f32) = (0.3, 60.0);
    pub fn set(&mut self, decay: f32, tone: f32) {
        let rt = Self::DECAY.0 * Self::DECAY.1.powf(decay);
        let scale = 0.3 + 1.4 * self.size;
        for (fb, ms) in self.fb.iter_mut().zip(LINE_MS) {
            *fb = 10f32.powf(-3.0 * ms * 0.001 * scale / rt);
        }
        let hz = (800.0 * 20f32.powf(tone)).min(0.45 * self.sr);
        self.tone = coef(1.0 / self.sr, 1.0 / (2.0 * PI * hz));
        self.low = coef(1.0 / self.sr, 1.0 / (2.0 * PI * 90.0));
    }
    #[inline]
    pub fn tick(&mut self, mut x: f32, size: f32) -> (f32, f32) {
        self.size += (size - self.size) * 0.00005;
        self.ph = wrap(self.ph + 0.37 / self.sr);
        let ms = 0.001 * self.sr;
        for (l, t) in self.diff.iter_mut().zip(DIFF_MS) {
            let d = l.tap(t * ms);
            let v = x - 0.65 * d;
            l.put(v);
            x = d + 0.65 * v;
        }
        let scale = (0.3 + 1.4 * self.size) * ms;
        let mut o = [0.0f32; 8];
        for (i, l) in self.lines.iter_mut().enumerate() {
            let p = wrap(self.ph + i as f32 * 0.125);
            let m = if p < 0.5 { 16.0 * p * (0.5 - p) } else { -16.0 * (p - 0.5) * (1.0 - p) };
            let y = l.tap(LINE_MS[i] * scale + (m + 1.0) * 0.22 * ms);
            l.lp += (y - l.lp) * self.tone;
            l.hp += (l.lp - l.hp) * self.low;
            o[i] = (l.lp - l.hp) * self.fb[i];
        }
        let sum: f32 = o.iter().sum();
        for (l, o) in self.lines.iter_mut().zip(o) {
            l.put(x * 0.35 + o - sum * 0.25);
        }
        (o[0] - o[2] + o[4] - o[6], o[1] - o[3] + o[5] - o[7])
    }
}

/// Chorus, flanger and string-machine ensemble around one short delay line
pub struct Motion {
    line: Line,
    sr: f32,
    ph: f32,
    slow: f32,
    fb: f32,
}
impl Motion {
    pub fn new(sr: f32) -> Self {
        Self { line: Line::new((0.05 * sr) as usize + 8), sr, ph: 0.0, slow: 0.0, fb: 0.0 }
    }
    /// Kinds: 0 chorus, 1 flanger, 2 ensemble. `hz` is the sweep rate, `depth` and `mix` 0..1.
    #[inline]
    pub fn tick(&mut self, x: f32, kind: usize, hz: f32, depth: f32, mix: f32) -> (f32, f32) {
        self.ph = wrap(self.ph + (hz / self.sr).min(0.5));
        self.slow = wrap(self.slow + 0.6 / self.sr);
        let ms = 0.001 * self.sr;
        let sine = |p: f32| (2.0 * PI * p).sin();
        let ph = self.ph;
        let (l, r) = match kind {
            0 => (
                self.line.tap((12.0 + 6.0 * depth * sine(ph)) * ms),
                self.line.tap((12.0 + 6.0 * depth * sine(ph + 0.25)) * ms),
            ),
            1 => {
                let sweep = |p: f32| 0.4 + 5.0 * depth * (0.5 + 0.5 * sine(p));
                (self.line.tap(sweep(ph) * ms), self.line.tap(sweep(ph + 0.12) * ms))
            }
            _ => {
                let voice = |k: f32| {
                    let p = k / 3.0;
                    (14.0 + 4.0 * depth * sine(self.slow + p) + 0.7 * depth * sine(ph + p)) * ms
                };
                let (a, b, c) = (self.line.tap(voice(0.0)), self.line.tap(voice(1.0)), self.line.tap(voice(2.0)));
                (0.7 * (a + b) - 0.3 * c, 0.7 * (b + c) - 0.3 * a)
            }
        };
        self.fb = if kind == 1 { 0.65 * sat(0.5 * (l + r)) } else { 0.0 };
        self.line.put(x + self.fb);
        let dry = 1.0 - 0.45 * mix;
        (x * dry + l * mix * 0.75, r * mix * 0.75 + x * dry)
    }
    pub fn clear(&mut self) {
        self.line.b.fill(0.0);
    }
}

/// Ping-pong echo. Time changes glide like tape, and the loop saturates instead of running away.
pub struct Echo {
    l: Line,
    r: Line,
    sr: f32,
    time: f32,
}
impl Echo {
    pub const MAX: f32 = 2.5;
    pub fn new(sr: f32) -> Self {
        let n = (Self::MAX * sr) as usize + 8;
        Self { l: Line::new(n), r: Line::new(n), sr, time: 0.0 }
    }
    /// `time` in seconds, `tone` a one-pole coefficient. Returns the wet signal only.
    #[inline]
    pub fn tick(&mut self, x: f32, time: f32, feedback: f32, tone: f32) -> (f32, f32) {
        let time = time.clamp(0.001, Self::MAX);
        if self.time == 0.0 {
            self.time = time;
        }
        self.time += (time - self.time) * (8.0 / self.sr);
        let d = self.time * self.sr;
        let (a, b) = (self.l.tap(d), self.r.tap(d));
        let low = 500.0 / self.sr; // keeps bass from piling up in the loop
        for (line, y) in [(&mut self.l, a), (&mut self.r, b)] {
            line.lp += (y - line.lp) * tone;
            line.hp += (line.lp - line.hp) * low;
        }
        let (fa, fb) = (self.l.lp - self.l.hp, self.r.lp - self.r.hp);
        self.l.put(sat(x + fb * feedback));
        self.r.put(sat(fa * feedback.max(0.35)));
        (a, b)
    }
    pub fn clear(&mut self) {
        for l in [&mut self.l, &mut self.r] {
            l.b.fill(0.0);
            (l.lp, l.hp) = (0.0, 0.0);
        }
    }
}

/// Two-pole state-variable filter. Its band state saturates, so high resonance stays bounded.
#[derive(Clone, Default)]
pub struct Svf {
    s1: f32,
    s2: f32,
}
impl Svf {
    pub fn gain(fc: f32, sr: f32) -> f32 {
        (PI * fc / sr).tan()
    }
    /// `k` is damping: 2 is gentle, 0 rings forever. Returns (low, band, high).
    #[inline]
    pub fn tick(&mut self, x: f32, g: f32, k: f32) -> (f32, f32, f32) {
        let hi = (x - (g + k) * self.s1 - self.s2) / (1.0 + g * (g + k));
        let band = g * hi + self.s1;
        let low = g * band + self.s2;
        self.s1 = 2.0 * sat(0.5 * (g * hi + band));
        self.s2 = (g * band + low).clamp(-8.0, 8.0);
        (low, band, hi)
    }
}

/// Three-pole zero-delay low-pass, 18 dB per octave. Rings on its own from a feedback of about 8.
#[derive(Clone, Default)]
pub struct ThreePole([f32; 3]);
impl ThreePole {
    /// `g` comes from `Ladder::gain`
    #[inline]
    pub fn tick(&mut self, x: f32, g: f32, k: f32) -> f32 {
        let s = &mut self.0;
        let x = x * (1.0 + 0.25 * k); // returns some of the bass that feedback removes
        let state = (1.0 - g) * (s[2] + g * (s[1] + g * s[0]));
        let g3 = g * g * g;
        let y = (g3 * x + state) / (1.0 + k * g3);
        let mut u = sat((x - k * y) * 0.6) * (1.0 / 0.6);
        for z in s.iter_mut() {
            let v = (u - *z) * g;
            u = v + *z;
            *z = u + v;
        }
        u
    }
}

/// Keys held on a mono or two-note synth, in play order, with the sustain pedal
pub struct Keys {
    held: Vec<(u8, f32, bool)>,
    pedal: bool,
}
impl Default for Keys {
    fn default() -> Self {
        Self { held: Vec::with_capacity(128), pedal: false }
    }
}
impl Keys {
    /// True for the first key down
    pub fn press(&mut self, key: u8, vel: f32) -> bool {
        self.held.retain(|h| h.0 != key);
        let first = self.held.is_empty();
        if self.held.len() < 128 {
            self.held.push((key, vel, true));
        }
        first
    }
    /// True if a key stopped sounding
    pub fn lift(&mut self, key: u8) -> bool {
        let n = self.held.len();
        if self.pedal {
            self.held.iter_mut().filter(|h| h.0 == key).for_each(|h| h.2 = false);
        } else {
            self.held.retain(|h| h.0 != key);
        }
        self.held.len() < n
    }
    /// True if a key stopped sounding
    pub fn pedal(&mut self, down: bool) -> bool {
        let n = self.held.len();
        self.pedal = down;
        if !down {
            self.held.retain(|h| h.2);
        }
        self.held.len() < n
    }
    pub fn clear(&mut self) {
        self.held.clear();
        self.pedal = false;
    }
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }
    /// The newest key and its velocity
    pub fn last(&self) -> Option<(u8, f32)> {
        self.held.last().map(|h| (h.0, h.1))
    }
    /// The key played before the newest
    pub fn previous(&self) -> Option<u8> {
        self.held.len().checked_sub(2).map(|i| self.held[i].0)
    }
}

/// A patch bay with `I` inputs, each fed by one of `O` sources. Source 0 is silent.
pub struct Patch<const I: usize, const O: usize> {
    pub from: [usize; I],
    pub amount: [f32; I],
    /// Latest value of each source
    pub out: [f32; O],
}
impl<const I: usize, const O: usize> Default for Patch<I, O> {
    fn default() -> Self {
        Self { from: [0; I], amount: [0.0; I], out: [0.0; O] }
    }
}
impl<const I: usize, const O: usize> Patch<I, O> {
    pub fn plug(&mut self, input: usize, source: f32, amount: f32) {
        self.from[input] = (source.round().max(0.0) as usize).min(O - 1);
        self.amount[input] = amount;
    }
    /// What each input receives
    #[inline]
    pub fn read(&self) -> [f32; I] {
        std::array::from_fn(|i| self.out[self.from[i]] * self.amount[i])
    }
}
