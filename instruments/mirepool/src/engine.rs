//! Two oscillators that split across two keys, twin 12 dB filters, three envelopes that can loop,
//! and a patch bay read once per sample so audio can modulate anything.
use crate::params::*;
use shared::dsp::*;

const DUO: usize = 0;
const DRONE: usize = 2;

#[derive(Clone, Copy, PartialEq, Default)]
enum Move {
    #[default]
    Rest,
    Rise,
    Fall,
    Release,
}

/// Rise, fall to a held level, fall to nothing; or rise and fall round and round
#[derive(Default)]
struct Slope {
    at: Move,
    v: f32,
    rise: f32,
    fall: f32,
    hold: f32,
    looping: bool,
}
impl Slope {
    #[inline]
    fn tick(&mut self) {
        match self.at {
            Move::Rise => {
                self.v += (1.3 - self.v) * self.rise;
                if self.v >= 1.0 {
                    self.v = 1.0;
                    self.at = Move::Fall;
                }
            }
            Move::Fall if self.looping => {
                self.v += (-0.05 - self.v) * self.fall;
                if self.v <= 0.0 {
                    self.v = 0.0;
                    self.at = Move::Rise;
                }
            }
            Move::Fall => self.v += (self.hold - self.v) * self.fall,
            Move::Release => {
                self.v += (-0.001 - self.v) * self.fall;
                if self.v <= 0.0 {
                    self.v = 0.0;
                    self.at = Move::Rest;
                }
            }
            Move::Rest => {}
        }
    }
}

pub struct Engine {
    pub p: [f32; COUNT],
    sr: f32,
    osc: [Osc; 2],
    filt: [Svf; 2],
    dec: [Decimator; 2],
    env: [Slope; 3],
    lfo: f32,
    random: f32,
    rng: Rng,
    /// Keys in play order: key, velocity, still physically down
    held: Vec<(u8, f32, bool)>,
    pedal: bool,
    gate: bool,
    note: [f32; 2],
    target: [f32; 2],
    vel: f32,
    played: bool,
    bend: [f32; 2],
    wheel: [f32; 2],
    touch: [f32; 2],
    drift: [[f32; 2]; 2],
    phase: usize,
    /// Patch bay: each input's source and scaled amount, and the latest value of each source
    from: [usize; input::COUNT],
    amount: [f32; input::COUNT],
    out: [f32; source::COUNT],
    // control-rate values
    semi: [f32; 2],
    base: [f32; 2],
    vol: [f32; 2],
    mix: f32,
    amp: f32,
    lfo_inc: f32,
    level: f32,
    pre: Line,
    pre_s: f32,
    swirl: [Motion; 2],
    reverb: Reverb,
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
            osc: Default::default(), filt: Default::default(), dec: Default::default(),
            env: Default::default(), lfo: 0.0, random: 0.4, rng: Rng(0x3130_D001),
            held: Vec::with_capacity(128), pedal: false, gate: false,
            note: [48.0; 2], target: [48.0; 2], vel: 0.8, played: false,
            bend: [0.0; 2], wheel: [0.0; 2], touch: [0.0; 2], drift: [[0.0; 2]; 2], phase: 0,
            from: [0; input::COUNT], amount: [0.0; input::COUNT], out: [0.0; source::COUNT],
            semi: [48.0; 2], base: [500.0; 2], vol: [0.5; 2], mix: 0.0, amp: 0.0, lfo_inc: 0.0, level: 0.0,
            pre: Line::new((0.3 * sr) as usize + 8), pre_s: 0.01,
            swirl: [Motion::new(sr), Motion::new(sr)], reverb: Reverb::new(sr),
        }
    }

    fn choice(&self, i: usize) -> usize {
        self.p[i].round().max(0.0) as usize
    }
    pub fn active(&self) -> bool {
        self.env[0].at != Move::Rest
    }
    /// Three envelopes, LFO, output level, gate
    pub fn lamps(&self) -> [f32; 8] {
        let e = |i: usize| self.env[i].v;
        [e(0), e(1), e(2), self.out[source::LFO], self.level, self.gate as u8 as f32, 0.0, 0.0]
    }

    // ---- notes ----------------------------------------------------------

    /// Share the held keys between the oscillators: two keys split them, one key gets both.
    fn assign(&mut self) {
        let n = self.held.len();
        let Some(&(new, vel, _)) = self.held.last() else { return };
        let other = if n > 1 && self.choice(KEYS) == DUO { self.held[n - 2].0 } else { new };
        // the lower key goes to oscillator A, so its tuning stays the reference
        self.target = [new.min(other) as f32, new.max(other) as f32];
        self.vel = vel;
        if !self.played {
            self.note = self.target;
            self.played = true;
        }
    }
    fn trigger(&mut self) {
        self.gate = true;
        for (i, e) in self.env.iter_mut().enumerate() {
            // looping envelopes 2 and 3 run free
            if i == 0 || !e.looping {
                e.at = Move::Rise;
            }
        }
    }
    fn gate_off(&mut self) {
        self.gate = false;
        for (i, e) in self.env.iter_mut().enumerate() {
            if (i == 0 || !e.looping) && e.at != Move::Rest {
                e.at = Move::Release;
            }
        }
    }

    pub fn note_on(&mut self, key: u8, vel: f32) {
        self.held.retain(|h| h.0 != key);
        let first = self.held.is_empty();
        if self.held.len() < 128 {
            self.held.push((key, vel, true));
        }
        self.assign();
        if first || self.p[TRIGGER] < 0.5 {
            self.trigger();
        }
    }
    pub fn note_off(&mut self, key: u8) {
        if self.pedal {
            self.held.iter_mut().filter(|h| h.0 == key).for_each(|h| h.2 = false);
        } else {
            self.held.retain(|h| h.0 != key);
            self.released();
        }
    }
    fn released(&mut self) {
        if self.held.is_empty() {
            self.gate_off();
        } else {
            self.assign();
        }
    }

    pub fn control(&mut self, cc: u8, x: f32) {
        match cc {
            1 => self.wheel[1] = x,
            64 => {
                self.pedal = x >= 0.5;
                if !self.pedal && self.held.iter().any(|h| !h.2) {
                    self.held.retain(|h| h.2);
                    self.released();
                }
            }
            120 | 123 => {
                self.held.clear();
                self.pedal = false;
                self.gate_off();
                if cc == 120 {
                    self.env.iter_mut().for_each(|e| (e.at, e.v) = (Move::Rest, 0.0));
                    (self.filt, self.dec) = Default::default();
                    self.amp = 0.0;
                    self.out = [0.0; source::COUNT];
                    self.pre.clear();
                    self.swirl.iter_mut().for_each(Motion::clear);
                    self.reverb.clear();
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

    // ---- audio ----------------------------------------------------------

    fn update(&mut self) {
        let dt = CTL as f32 / self.sr;
        let drone = self.choice(KEYS) == DRONE;
        if drone && !self.gate {
            self.trigger();
        } else if !drone && self.gate && self.held.is_empty() {
            self.gate_off();
        }
        for (i, [rise, hold, fall, mode]) in
            [[RISE1, HOLD1, FALL1, LOOP1], [RISE2, HOLD2, FALL2, LOOP2], [RISE3, HOLD3, FALL3, LOOP3]].into_iter().enumerate()
        {
            let (r, f) = (exp(TIME, self.p[rise]), exp(TIME, self.p[fall]));
            let looping = self.p[mode] >= 0.5;
            let gate = self.gate;
            let sr = self.sr;
            let e = &mut self.env[i];
            // looping falls aim just below zero, which takes three time constants
            e.rise = coef(1.0 / sr, r * 0.68);
            e.fall = coef(1.0 / sr, f * if looping { 0.33 } else { 0.25 });
            e.hold = self.p[hold];
            if e.looping != looping {
                e.looping = looping;
                e.at = if looping && (i > 0 || gate) || gate { Move::Rise } else { Move::Release };
            } else if looping && i > 0 && e.at == Move::Rest {
                e.at = Move::Rise;
            }
        }
        let p = &self.p;
        let sm = coef(dt, 0.008);
        for x in [&mut self.bend, &mut self.wheel, &mut self.touch] {
            x[0] += (x[1] - x[0]) * sm;
        }
        let glide = if p[GLIDE] > 0.0 { coef(dt, 0.004 * 400f32.powf(p[GLIDE])) } else { 1.0 };
        for i in 0..2 {
            self.note[i] += (self.target[i] - self.note[i]) * glide;
            if self.rng.next() > 0.995 {
                self.drift[i][1] = self.rng.next();
            }
            self.drift[i][0] += (self.drift[i][1] - self.drift[i][0]) * dt * 1.2;
            let tune = if i == 1 { p[TUNEB] + p[FINEB] } else { 0.0 };
            self.semi[i] = self.note[i] + tune + 12.0 * p[OCTAVE] + self.bend[0] * p[BEND] + 0.16 * p[AGE] * self.drift[i][0];
            let oct = p[TRACK] * (self.note[i] - 60.0) / 12.0 + self.touch[0] * 2.0 + 0.08 * p[AGE] * self.drift[1 - i][0];
            self.base[i] = exp(CUT, p[[CUT1, CUT2][i]]) * 2f32.powf(oct);
        }
        self.lfo_inc = exp(LFO, p[LFORATE]) / self.sr;
        for i in 0..input::COUNT {
            let a = p[AMT00 + i];
            self.from[i] = (p[SRC00 + i].round().max(0.0) as usize).min(source::COUNT - 1);
            self.amount[i] = match i {
                input::PITCHA | input::PITCHB => a * a.abs() * 24.0, // semitones
                input::CUT1 | input::CUT2 => a * 7.0,                // octaves
                input::LFORATE => a * 7.0,
                _ => a,
            };
        }
        self.out[source::VELOCITY] = self.vel;
        self.out[source::KEY] = (self.target[1] - 60.0) / 24.0;
        self.out[source::WHEEL] = self.wheel[0];
        self.vol[1] = p[VOLUME] * p[VOLUME] * 1.9;
        self.reverb.set(p[DECAY], p[TONE]);
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let os = self.sr * 2.0;
        let top = 20000f32.min(0.45 * self.sr);
        for (l, r) in left.iter_mut().zip(right) {
            if self.phase == 0 {
                self.update();
            }
            self.phase = (self.phase + 1) % CTL;

            for e in &mut self.env {
                e.tick();
            }
            // what each input receives, from last sample's outputs
            let mut m = [0.0f32; input::COUNT];
            for (m, (from, amount)) in m.iter_mut().zip(self.from.iter().zip(&self.amount)) {
                *m = self.out[*from] * amount;
            }

            self.lfo += self.lfo_inc * 2f32.powf(m[input::LFORATE].clamp(-10.0, 10.0));
            if self.lfo >= 1.0 {
                self.lfo = self.lfo.fract();
                self.random = self.rng.next();
            }
            let p = &self.p;
            // the peak slides from the middle towards either end: falling saw, triangle, rising ramp
            let peak = (0.5 + 0.49 * p[LFOSKEW]).clamp(0.01, 0.99);
            let ph = self.lfo;
            let tri = if ph < peak { ph / peak } else { (1.0 - ph) / (1.0 - peak) };
            for i in 0..3 {
                self.out[source::ENV1 + i] = self.env[i].v;
            }
            self.out[source::LFO] = 2.0 * tri - 1.0;
            self.out[source::RANDOM] = self.random;

            let level = (1.0 + m[input::LEVEL]).clamp(0.0, 1.5);
            let amp = self.env[0].v * (1.0 - p[VELAMP] * (1.0 - self.vel)) * level;
            self.amp += (amp - self.amp) * 0.15;
            let route = p[ROUTE].round() as usize;
            if self.active() || self.amp > 1e-6 {
                let dt = [0, 1].map(|i| (440.0 * 2f32.powf(((self.semi[i] + m[i]).clamp(-60.0, 200.0) - 69.0) / 12.0) / os).clamp(1e-7, 0.24));
                let wave = [(p[WAVEA] + m[input::WAVEA]).clamp(0.0, 1.0), (p[WAVEB] + m[input::WAVEB]).clamp(0.0, 1.0)];
                let pw = (0.5 + 0.45 * (p[WIDTH] + m[input::WIDTH])).clamp(0.05, 0.95);
                let g = [0, 1].map(|i| Svf::gain((self.base[i] * 2f32.powf(m[input::CUT1 + i].clamp(-12.0, 12.0))).clamp(15.0, top), os));
                let k = [RESO1, RESO2].map(|i| 2.0 - 2.02 * (p[i] + m[input::RESO]).clamp(0.0, 1.0));
                let (drive, makeup) = (0.5 + 2.2 * p[DRIVE], 0.75 / (0.55 + 0.9 * p[DRIVE]));
                let (mut a, mut b, mut n) = (0.0, 0.0, 0.0);
                for _ in 0..2 {
                    a = self.osc[0].tick(dt[0], wave[0], pw).0;
                    b = self.osc[1].tick(dt[1], wave[1], pw).0;
                    n = self.rng.next();
                    let (xa, xb, xn) = (a * p[LEVELA] * 0.65, b * p[LEVELB] * 0.65, n * p[NOISE] * 0.6);
                    let heat = |x: f32| sat(x * drive) * makeup;
                    let (y, z) = match route {
                        0 => {
                            let y = self.filt[0].tick(heat(xa + xb + xn), g[0], k[0]).0;
                            let y = self.filt[1].tick(y, g[1], k[1]).0;
                            (y, y)
                        }
                        1 => {
                            let y = self.filt[0].tick(heat(xa + xb + xn), g[0], k[0]).0;
                            let y = self.filt[1].tick(y, g[1], k[1]).2;
                            (y, y)
                        }
                        2 => {
                            let x = heat(xa + xb + xn);
                            let y = 0.6 * (self.filt[0].tick(x, g[0], k[0]).0 + self.filt[1].tick(x, g[1], k[1]).0);
                            (y, y)
                        }
                        _ => (
                            1.2 * self.filt[0].tick(heat(xa + 0.7 * xn), g[0], k[0]).0,
                            1.2 * self.filt[1].tick(heat(xb + 0.7 * xn), g[1], k[1]).0,
                        ),
                    };
                    self.dec[0].push(y * self.amp);
                    self.dec[1].push(z * self.amp);
                }
                self.out[source::OSCA] = a;
                self.out[source::OSCB] = b;
                self.out[source::NOISE] = n;
            } else {
                self.dec.iter_mut().for_each(|d| {
                    d.push(0.0);
                    d.push(0.0);
                });
            }
            let pan = m[input::PAN].clamp(-1.0, 1.0);
            let a = self.dec[0].get() * (1.0 - pan.max(0.0));
            let b = self.dec[1].get() * (1.0 + pan.min(0.0));

            let pre = exp((0.001, 250.0), p[PRE]).min(0.29);
            self.pre_s += (pre - self.pre_s) * (6.0 / self.sr);
            let wet = self.pre.tap(self.pre_s * self.sr);
            self.pre.put((a + b) * 0.5);
            let (wl, wr) = self.reverb.tick(wet, p[SIZE]);
            // the ensemble turns one way on the left and the other on the right
            let wl = self.swirl[0].tick(wl, 2, 0.9, 0.8, p[SWIRL]).0;
            let wr = self.swirl[1].tick(wr, 2, 1.1, 0.8, p[SWIRL]).1;
            self.out[source::REVERB] = sat(wl + wr);
            let mix = (p[MIX] + m[input::REVERB]).clamp(0.0, 1.0);
            self.mix += (mix - self.mix) * 0.01;
            let (dry, wet) = (1.0 - self.mix * self.mix, self.mix * 1.7);
            self.vol[0] += (self.vol[1] - self.vol[0]) * 0.001;
            *l = sat((a * dry + wl * wet) * self.vol[0]);
            *r = sat((b * dry + wr * wet) * self.vol[0]);
            self.level += (l.abs().max(r.abs()) - self.level) * 0.0005;
        }
    }
}
