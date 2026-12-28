//! One oscillator with subs one and two octaves down, a three-pole filter, grit, and a patch bay
//! read once per sample.
use crate::params::*;
use shared::dsp::*;

pub struct Engine {
    pub p: [f32; COUNT],
    sr: f32,
    osc: Osc,
    /// Runs an octave down: its own wave is the first sub, its sub the second
    low: Osc,
    filter: ThreePole,
    dec: Decimator,
    env: Env,
    amp: Env,
    lfo: Lfo,
    random: Lfo,
    rng: Rng,
    keys: Keys,
    gate: bool,
    note: f32,
    target: f32,
    vel: f32,
    played: bool,
    bend: [f32; 2],
    wheel: [f32; 2],
    touch: [f32; 2],
    drift: [f32; 2],
    phase: usize,
    patch: Patch<{ input::COUNT }, { source::COUNT }>,
    // control-rate values
    semi: f32,
    base: f32,
    vol: [f32; 2],
    lfo_inc: f32,
    times: [f32; 5],
    tone: f32,
    // smoothed or filtered per sample
    level: f32,
    shade: f32,
    dc: f32,
    show: f32,
}

fn exp(c: (f32, f32), v: f32) -> f32 {
    c.0 * c.1.powf(v)
}

impl Engine {
    pub fn new(sr: f32) -> Self {
        let mut p = [0.0; COUNT];
        p.iter_mut().zip(&PARAMS).for_each(|(p, d)| *p = d.default);
        Self {
            p, sr,
            osc: Default::default(), low: Default::default(), filter: Default::default(), dec: Default::default(),
            env: Default::default(), amp: Default::default(), lfo: Default::default(), random: Default::default(),
            rng: Rng(0x10_6303), keys: Default::default(), gate: false,
            note: 36.0, target: 36.0, vel: 0.8, played: false,
            bend: [0.0; 2], wheel: [0.0; 2], touch: [0.0; 2], drift: [0.0; 2], phase: 0,
            patch: Default::default(), semi: 36.0, base: 300.0, vol: [0.5; 2], lfo_inc: 0.0, times: [0.01; 5], tone: 0.5,
            level: 0.0, shade: 0.0, dc: 0.0, show: 0.0,
        }
    }

    pub fn active(&self) -> bool {
        self.amp.stage != Stage::Idle
    }
    /// Filter envelope, amp envelope, LFO, random, output level
    pub fn lamps(&self) -> [f32; 8] {
        let o = &self.patch.out;
        [self.env.v, self.amp.v, o[source::LFO], o[source::RANDOM], self.show, 0.0, 0.0, 0.0]
    }

    fn follow(&mut self) {
        let Some((key, vel)) = self.keys.last() else { return };
        (self.target, self.vel) = (key as f32, vel);
        if !self.played {
            (self.note, self.played) = (self.target, true);
        }
    }
    fn set_gate(&mut self, on: bool) {
        self.gate = on;
        self.env.gate(on);
        self.amp.gate(on);
        if on && self.p[LFOSTART] >= 0.5 {
            self.lfo.ph = 0.0;
        }
    }
    pub fn note_on(&mut self, key: u8, vel: f32) {
        self.keys.press(key, vel);
        self.follow();
        if !self.gate || self.p[TRIGGER] < 0.5 {
            self.set_gate(true);
        }
    }
    pub fn note_off(&mut self, key: u8) {
        if self.keys.lift(key) {
            self.follow();
        }
    }
    pub fn control(&mut self, cc: u8, x: f32) {
        match cc {
            1 => self.wheel[1] = x,
            64 => {
                if self.keys.pedal(x >= 0.5) {
                    self.follow();
                }
            }
            120 | 123 => {
                self.keys.clear();
                self.set_gate(false);
                if cc == 120 {
                    (self.env, self.amp) = Default::default();
                    (self.filter, self.dec) = Default::default();
                    (self.level, self.shade, self.dc) = (0.0, 0.0, 0.0);
                    self.patch.out = [0.0; source::COUNT];
                }
            }
            _ => {}
        }
    }
    pub fn bend(&mut self, x: f32) {
        self.bend[1] = x;
    }
    pub fn pressure(&mut self, x: f32) {
        self.touch[1] = x;
    }

    fn update(&mut self) {
        // latch keeps the last note until the next one
        if self.gate && self.keys.is_empty() && self.p[HOLDING] < 0.5 {
            self.set_gate(false);
        }
        let dt = CTL as f32 / self.sr;
        let p = &self.p;
        let sm = coef(dt, 0.006);
        for x in [&mut self.bend, &mut self.wheel, &mut self.touch] {
            x[0] += (x[1] - x[0]) * sm;
        }
        let glide = if p[GLIDE] > 0.0 { coef(dt, 0.004 * 200f32.powf(p[GLIDE])) } else { 1.0 };
        self.note += (self.target - self.note) * glide;
        if self.rng.next() > 0.995 {
            self.drift[1] = self.rng.next();
        }
        self.drift[0] += (self.drift[1] - self.drift[0]) * dt * 1.2;
        self.semi = self.note + p[TUNE] + 12.0 * p[OCTAVE] + self.bend[0] * p[BEND] + 0.12 * p[AGE] * self.drift[0];
        let oct = p[TRACK] * (self.note + 12.0 * p[OCTAVE] - 36.0) / 12.0
            + p[VELCUT] * 4.0 * (self.vel - 0.5) + self.touch[0] * 2.0 - 0.08 * p[AGE] * self.drift[0];
        self.base = exp(CUT, p[CUTOFF]) * 2f32.powf(oct);
        self.lfo_inc = exp(LFO, p[LFORATE]) / self.sr;
        // attack aims past its peak; falls count four time constants
        let one = 1.0 / self.sr;
        let (rise, fall) = (|i: usize| coef(one, exp(TIME, p[i]) * 0.68), |i: usize| coef(one, exp(TIME, p[i]) * 0.25));
        self.times = [rise(ATTACK), exp(TIME, p[DECAY]) * 0.25, fall(RELEASE), rise(AMPATT), fall(AMPREL)];
        self.tone = coef(0.5 * one, 1.0 / (std::f32::consts::TAU * exp(TONE, p[GRITTONE])));
        for i in 0..input::COUNT {
            let a = p[AMT00 + i];
            let scaled = match i {
                input::PITCH => a * a.abs() * 24.0, // semitones
                input::CUTOFF | input::LFORATE => a * 7.0,
                input::DECAY => a * 4.0,
                _ => a,
            };
            self.patch.plug(i, p[SRC00 + i], scaled);
        }
        let o = &mut self.patch.out;
        o[source::VELOCITY] = self.vel;
        o[source::KEY] = (self.target - 36.0) / 24.0;
        o[source::WHEEL] = self.wheel[0];
        self.vol[1] = p[VOLUME] * p[VOLUME] * 1.7;
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let os = self.sr * 2.0;
        let top = 19000f32.min(0.44 * self.sr);
        for (l, r) in left.iter_mut().zip(right) {
            if self.phase == 0 {
                self.update();
            }
            self.phase = (self.phase + 1) % CTL;
            let m = self.patch.read();
            let p = &self.p;

            let inc = (self.lfo_inc * 2f32.powf(m[input::LFORATE].clamp(-10.0, 10.0))).min(0.5);
            let shape = p[LFOSHAPE].round() as usize;
            let lfo = if shape == 0 {
                self.lfo.step(inc, 1, &mut self.rng);
                1.0 - 4.0 * (self.lfo.ph - 0.5).abs()
            } else {
                self.lfo.step(inc, shape, &mut self.rng)
            };
            let random = self.random.step(inc, 4, &mut self.rng);
            let [a, d, rel, aa, ar] = self.times;
            let d = coef(1.0 / self.sr, d * 2f32.powf(m[input::DECAY].clamp(-8.0, 4.0)));
            self.env.step(a, d, p[SUSTAIN], rel);
            self.amp.step(aa, 1.0, 1.0, ar);
            let o = &mut self.patch.out;
            (o[source::ENV], o[source::AMP], o[source::LFO], o[source::RANDOM]) = (self.env.v, self.amp.v, lfo, random);

            let level = self.amp.v * (1.0 - p[VELAMP] * (1.0 - self.vel)) * (1.0 + m[input::LEVEL]).clamp(0.0, 1.5);
            self.level += (level - self.level) * 0.2;
            if self.active() || self.level > 1e-6 {
                let dt = (440.0 * 2f32.powf(((self.semi + m[input::PITCH]).clamp(-60.0, 200.0) - 69.0) / 12.0) / os).clamp(1e-7, 0.24);
                let wave = 0.5 + 0.5 * (p[WAVE] + m[input::WAVE]).clamp(0.0, 1.0);
                let pw = (0.5 + 0.45 * (p[WIDTH] + m[input::WIDTH])).clamp(0.05, 0.95);
                let subs = (1.0 + m[input::SUBS]).clamp(0.0, 2.0);
                let oct = p[ENVCUT] * 8.0 * self.env.v + p[LFOCUT] * 4.0 * lfo + m[input::CUTOFF];
                let g = Ladder::gain((self.base * 2f32.powf(oct.clamp(-14.0, 14.0))).clamp(10.0, top), os);
                let k = 10.0 * (p[RESO] + m[input::RESO]).clamp(0.0, 1.0);
                let drive = 0.4 + 2.6 * p[DRIVE] * p[DRIVE];
                let make = 0.9 / (0.55 + p[DRIVE]);
                let dirt = (p[GRIT] + m[input::GRIT]).clamp(0.0, 1.0);
                let (push, lean) = (1.0 + 30.0 * dirt * dirt, 0.35 * dirt);
                let rest = sat(lean);
                let (mut x, mut s, mut n) = (0.0, (0.0, 0.0), 0.0);
                for _ in 0..2 {
                    x = self.osc.tick(dt, wave, pw).0;
                    s = self.low.tick(dt * 0.5, 1.0, 0.5);
                    n = self.rng.next();
                    let mix = 0.7 * x * p[LEVEL] + subs * (0.75 * s.0 * p[SUB1] + 0.6 * s.1 * p[SUB2]) + 0.6 * n * p[NOISE];
                    let y = self.filter.tick(sat(mix * drive) * make, g, k);
                    // lopsided clipping adds even harmonics; the tone control follows it
                    let hot = (sat(y * push + lean) - rest) * (0.9 - 0.55 * dirt);
                    self.shade += (hot - self.shade) * self.tone;
                    self.dec.push((y + (self.shade - y) * p[BLEND]) * self.level);
                }
                let o = &mut self.patch.out;
                (o[source::OSC], o[source::SUB], o[source::NOISE]) = (x, s.0, n);
            } else {
                self.dec.push(0.0);
                self.dec.push(0.0);
            }
            let y = self.dec.get();
            self.dc += (y - self.dc) * (30.0 / self.sr); // about 5 Hz
            self.vol[0] += (self.vol[1] - self.vol[0]) * 0.001;
            let y = sat((y - self.dc) * self.vol[0]);
            (*l, *r) = (y, y);
            self.show += (y.abs() - self.show) * 0.0005;
        }
    }
}
