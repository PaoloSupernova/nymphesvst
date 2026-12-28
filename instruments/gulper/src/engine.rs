//! One voice: two oscillators, FM, 24 dB ladder, two envelopes and three modulators, played by hand
//! or by the step sequencer, then grit > motion > echo and reverb.
use crate::params::*;
use shared::dsp::*;
use std::f32::consts::{PI, TAU};

/// Three control blocks (`M1SHAPE`, `M2SHAPE`, ...) sit this far apart in the table
const MOD_STRIDE: usize = M2SHAPE - M1SHAPE;
const SLIDE: f32 = 0.03;

#[derive(Default)]
struct Modulator {
    ph: f32,
    from: f32,
    to: f32,
    v: f32,
}
impl Modulator {
    fn step(&mut self, inc: f32, shape: usize, rng: &mut Rng) {
        self.ph += inc;
        if shape == 6 {
            // one-shot fall after each note, over one cycle
            self.v = (1.0 - self.ph.min(1.0)).powi(2);
            self.ph = self.ph.min(1.0);
            return;
        }
        if self.ph >= 1.0 {
            self.ph = self.ph.fract();
            self.from = self.to;
            self.to = rng.next();
        }
        let p = self.ph;
        self.v = match shape {
            0 => (TAU * p).sin(),
            1 => 1.0 - 4.0 * ((p + 0.25).fract() - 0.5).abs(),
            2 => 1.0 - 2.0 * p,
            3 => if p < 0.5 { 1.0 } else { -1.0 },
            4 => self.to,
            _ => self.from + (self.to - self.from) * (0.5 - 0.5 * (PI * p).cos()),
        };
    }
}

pub struct Engine {
    pub p: [f32; COUNT],
    pub bpm: f32,
    sr: f32,
    osc: [Osc; 2],
    filter: Ladder,
    dec: Decimator,
    amp: Env,
    env: Env,
    mods: [Modulator; 3],
    rng: Rng,
    /// Keys in play order: key, velocity, still physically down
    held: Vec<(u8, f32, bool)>,
    pedal: bool,
    note: f32,
    target: f32,
    vel: f32,
    accent: f32,
    sliding: bool,
    played: bool,
    // sequencer: current step, seconds to the next one, seconds of gate left
    step: Option<usize>,
    next_in: f64,
    gate_in: f64,
    bend: [f32; 2],
    wheel: [f32; 2],
    touch: [f32; 2],
    drift: [f32; 4],
    phase: usize,
    // values refreshed at control rate, then smoothed or used as they are
    dt: [f32; 2],
    wave: [f32; 2],
    pw: f32,
    mix: f32,
    fm: f32,
    fc: f32,
    k: f32,
    g_to: f32,
    g: f32,
    amp_to: f32,
    amp_now: f32,
    vol: [f32; 2],
    grit: f32,
    /// Grit, motion, echo and reverb mixes: now, target
    fx: [[f32; 2]; 4],
    crush: (f32, f32),
    dc: f32,
    tone: f32,
    echo_s: f32,
    motion: Motion,
    echo: Echo,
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
            p, bpm: 120.0, sr,
            osc: Default::default(), filter: Ladder::default(), dec: Decimator::default(),
            amp: Env::default(), env: Env::default(), mods: Default::default(), rng: Rng(0x5EA_EE15),
            held: Vec::with_capacity(128), pedal: false,
            note: 60.0, target: 60.0, vel: 0.8, accent: 0.0, sliding: false, played: false,
            step: None, next_in: 0.0, gate_in: 0.0,
            bend: [0.0; 2], wheel: [0.0; 2], touch: [0.0; 2], drift: [0.0; 4], phase: 0,
            dt: [0.001; 2], wave: [0.5; 2], pw: 0.5, mix: 0.5, fm: 0.0, fc: 500.0, k: 0.0,
            g_to: 0.1, g: 0.1, amp_to: 0.0, amp_now: 0.0, vol: [0.5; 2], grit: 0.0, fx: [[0.0; 2]; 4],
            crush: (0.0, 0.0), dc: 0.0, tone: 0.5, echo_s: 0.3,
            motion: Motion::new(sr), echo: Echo::new(sr), reverb: Reverb::new(sr),
        }
    }

    fn choice(&self, i: usize) -> usize {
        self.p[i].round().max(0.0) as usize
    }
    fn running(&self) -> bool {
        self.p[SEQ] >= 0.5
    }
    pub fn active(&self) -> bool {
        self.amp.stage != Stage::Idle
    }
    pub fn current_step(&self) -> Option<usize> {
        self.step
    }
    /// Amp level, three modulators, then the step number (0 when stopped)
    pub fn lamps(&self) -> [f32; 8] {
        let m = |i: usize| self.mods[i].v;
        [self.amp.v, m(0), m(1), m(2), self.step.map_or(0.0, |s| s as f32 + 1.0), 0.0, 0.0, 0.0]
    }

    // ---- notes ----------------------------------------------------------

    fn play(&mut self, note: f32, vel: f32, retrigger: bool) {
        self.target = note;
        self.vel = vel;
        if retrigger || !self.active() || self.amp.stage == Stage::Release {
            self.amp.gate(true);
            self.env.gate(true);
            for i in 0..3 {
                if self.choice(M1SHAPE + i * MOD_STRIDE) == 6 {
                    self.mods[i].ph = 0.0;
                }
            }
        }
        if !self.played || (self.p[GLIDE] <= 0.0 && !self.sliding) {
            self.note = note;
        }
        self.played = true;
    }
    fn gate_off(&mut self) {
        self.amp.gate(false);
        self.env.gate(false);
    }

    pub fn note_on(&mut self, key: u8, vel: f32) {
        self.held.retain(|h| h.0 != key);
        let first = self.held.is_empty();
        if self.held.len() < 128 {
            self.held.push((key, vel, true));
        }
        if self.running() {
            if first {
                self.step = None;
                self.next_in = 0.0;
            }
            return; // the sequencer picks the new key up on its next step
        }
        (self.sliding, self.accent) = (false, 0.0);
        self.play(key as f32, vel, first || self.p[LEGATO] < 0.5);
    }

    pub fn note_off(&mut self, key: u8) {
        if self.pedal {
            self.held.iter_mut().filter(|h| h.0 == key).for_each(|h| h.2 = false);
        } else {
            let before = self.held.last().map(|h| h.0);
            self.held.retain(|h| h.0 != key);
            self.released(before);
        }
    }
    fn released(&mut self, before: Option<u8>) {
        match self.held.last().copied() {
            None => {
                self.step = None;
                self.gate_off();
            }
            Some((key, vel, _)) if !self.running() && before != Some(key) => {
                self.play(key as f32, vel, self.p[LEGATO] < 0.5)
            }
            _ => {}
        }
    }

    pub fn control(&mut self, cc: u8, x: f32) {
        match cc {
            1 => self.wheel[1] = x,
            64 => {
                self.pedal = x >= 0.5;
                if !self.pedal && self.held.iter().any(|h| !h.2) {
                    let before = self.held.last().map(|h| h.0);
                    self.held.retain(|h| h.2);
                    self.released(before);
                }
            }
            120 | 123 => {
                self.held.clear();
                (self.pedal, self.step) = (false, None);
                self.gate_off();
                if cc == 120 {
                    (self.amp, self.env) = (Env::default(), Env::default());
                    (self.filter, self.dec) = (Ladder::default(), Decimator::default());
                    (self.amp_now, self.amp_to, self.dc) = (0.0, 0.0, 0.0);
                    self.motion.clear();
                    self.echo.clear();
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

    fn sequence(&mut self, dt: f64) {
        if !self.running() {
            if self.step.take().is_some() {
                self.sliding = false;
                self.accent = 0.0;
                match self.held.last().copied() {
                    Some((key, vel, _)) => self.play(key as f32, vel, true),
                    None => self.gate_off(),
                }
            }
            return;
        }
        let Some(&(key, vel, _)) = self.held.last() else { return };
        self.next_in -= dt;
        self.gate_in -= dt;
        if self.step.is_none() || self.next_in <= 0.0 {
            let len = (self.p[SEQLEN] as usize).clamp(1, STEPS);
            let first = self.step.is_none();
            let s = self.step.map_or(0, |s| (s + 1) % len);
            let swing = self.p[SWING] as f64 * 0.5 * if s % 2 == 0 { 1.0 } else { -1.0 };
            let beats = RATE_BEATS[self.choice(SEQRATE).min(5)] * (1.0 + swing);
            let length = beats * 60.0 / self.bpm.clamp(20.0, 400.0) as f64;
            self.next_in = if first { length } else { self.next_in + length };
            self.step = Some(s);
            let state = self.choice(GATE00 + s);
            let into_slide = self.choice(GATE00 + (s + 1) % len) == 3;
            self.gate_in = if into_slide && state != 0 { f64::MAX } else { length * (0.05 + 0.93 * self.p[SEQGATE] as f64) };
            if state == 0 {
                self.gate_off();
            } else {
                self.sliding = state == 3;
                self.accent = if state == 2 { 1.0 } else { 0.0 };
                let v = if state == 2 { 1.0 } else { vel * 0.8 };
                self.play(key as f32 + self.p[NOTE00 + s], v, state != 3);
            }
        } else if self.gate_in <= 0.0 && matches!(self.amp.stage, Stage::Attack | Stage::Decay) {
            self.gate_off();
        }
    }

    // ---- audio ----------------------------------------------------------

    fn update(&mut self) {
        let dt = CTL as f32 / self.sr;
        self.sequence(dt as f64);
        let os = self.sr * 2.0;
        let sm = coef(dt, 0.008);
        for x in [&mut self.bend, &mut self.wheel, &mut self.touch] {
            x[0] += (x[1] - x[0]) * sm;
        }
        let beat = 60.0 / self.bpm.clamp(20.0, 400.0);

        let mut d = [0.0f32; dest::COUNT];
        for i in 0..3 {
            let at = i * MOD_STRIDE;
            let sync = SYNC_BEATS[self.choice(M1SYNC + at).min(8)];
            let hz = if sync > 0.0 { 1.0 / (sync * beat) } else { exp(LFO, self.p[M1RATE + at]) };
            let shape = self.choice(M1SHAPE + at);
            self.mods[i].step(hz * dt, shape, &mut self.rng);
            d[self.choice(M1DEST + at).min(dest::COUNT - 1)] += self.mods[i].v * self.p[M1DEPTH + at];
        }

        let p = &self.p;
        let rc = |i: usize, k: f32| coef(dt, exp(TIME, p[i]) * k);
        self.amp.step(rc(A1, 0.68), rc(D1, 0.25), p[S1], rc(R1, 0.25));
        self.env.step(rc(A2, 0.68), rc(D2, 0.25), p[S2], rc(R2, 0.25));
        let glide = match (self.sliding, p[GLIDE] > 0.0) {
            (true, false) => coef(dt, SLIDE),
            (_, true) => coef(dt, 0.004 * 250f32.powf(p[GLIDE])),
            _ => 1.0,
        };
        self.note += (self.target - self.note) * glide;
        for i in 0..2 {
            if self.rng.next() > 0.995 {
                self.drift[i + 2] = self.rng.next();
            }
            self.drift[i] += (self.drift[i + 2] - self.drift[i]) * dt * 1.5;
        }

        let pitch = |x: f32| x * x.abs() * 24.0; // fine near the centre, two octaves at the ends
        let semi = self.note + 12.0 * p[OCTAVE] + self.bend[0] * p[BEND]
            + self.env.v * p[ENVPITCH] * p[ENVPITCH].abs() * 36.0
            + pitch(d[dest::PITCH]);
        let semi2 = semi + p[TUNE2] + p[FINE2] + pitch(d[dest::PITCH2]) + 0.12 * p[AGE] * self.drift[1];
        let hz = |s: f32| (440.0 * 2f32.powf((s - 69.0) / 12.0) / os).clamp(1e-6, 0.24);
        self.dt = [hz(semi + 0.12 * p[AGE] * self.drift[0]), hz(semi2)];
        let unit = |i: usize, t: usize| (p[i] + d[t]).clamp(0.0, 1.0);
        self.wave = [unit(WAVE1, dest::SHAPE), unit(WAVE2, dest::SHAPE)];
        self.pw = (0.5 + 0.45 * (p[WIDTH] + d[dest::WIDTH])).clamp(0.05, 0.95);
        self.mix = unit(OSCMIX, dest::MIX);
        self.fm = unit(FM, dest::FM).powi(2) * 4.0;
        self.k = unit(RESO, dest::RESO) * 4.25;

        let octaves = p[ENVAMT] * 7.0 * self.env.v * (1.0 + 0.35 * self.accent)
            + p[TRACK] * (self.note - 60.0) / 12.0
            + d[dest::CUTOFF] * 4.0
            + (self.vel - 0.5) * p[VELCUT] * 4.0
            + (self.wheel[0] + self.touch[0]) * p[WHEEL] * 5.0
            + 0.06 * p[AGE] * self.drift[0];
        self.fc = (exp(CUT, p[CUTOFF]) * 2f32.powf(octaves)).clamp(12.0, 20000f32.min(0.45 * self.sr));
        self.g_to = Ladder::gain(self.fc, os);
        let level = (1.0 + d[dest::LEVEL].min(0.0)).max(0.0);
        self.amp_to = self.amp.v * (1.0 - p[VELAMP] * (1.0 - self.vel)) * level;
        self.vol[1] = p[VOLUME] * p[VOLUME] * 1.8;
        self.grit = p[GRIT];
        for (i, (mix, t)) in [(GRITMIX, dest::GRIT), (MOTMIX, dest::MOTION), (ECHOMIX, dest::ECHO), (REVMIX, dest::REVERB)].into_iter().enumerate() {
            self.fx[i][1] = unit(mix, t);
        }
        let tone = exp(TONE, p[ECHOTONE]).min(0.45 * self.sr);
        self.tone = coef(1.0 / self.sr, 1.0 / (TAU * tone));
        self.echo_s = TIME_BEATS[(p[ECHOTIME].round() as usize).min(9)] * beat;
        self.reverb.set(p[REVDECAY], 0.6);
    }

    #[inline]
    fn dirt(&mut self, x: f32, kind: usize) -> f32 {
        let a = self.grit;
        match kind {
            0 => (sat(x * (1.0 + 12.0 * a) + 0.35 * a) - sat(0.35 * a)) / (1.0 + 1.2 * a),
            1 => (x * (1.0 + 20.0 * a)).clamp(-0.6, 0.6),
            2 => (x * (1.5 + 9.0 * a)).sin() * 0.6,
            _ => {
                // hold rate and word length fall together
                self.crush.0 += (0.5 * 0.02f32.powf(a)).min(1.0);
                if self.crush.0 >= 1.0 {
                    self.crush.0 -= 1.0;
                    let q = 2f32.powf(10.0 - 8.0 * a);
                    self.crush.1 = (x * q).round() / q;
                }
                self.crush.1
            }
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let os = self.sr * 2.0;
        for (l, r) in left.iter_mut().zip(right) {
            if self.phase == 0 {
                self.update();
            }
            self.phase = (self.phase + 1) % CTL;
            let kind = self.choice(GRITKIND);
            let p = &self.p;
            let (drive, makeup) = (0.5 + 2.2 * p[DRIVE], 0.7 / (0.55 + 0.9 * p[DRIVE]));
            let (sub_l, noise_l, filtfm, size) = (p[SUB] * 0.6, p[NOISE] * 0.7, p[FILTFM] * 2.0, p[REVSIZE]);
            let (rate, depth, feedback) = (0.05 * 160f32.powf(p[MOTRATE]), p[MOTDEPTH], p[ECHOFB] * 1.05);
            let motion = p[MOTKIND] as usize;
            for f in &mut self.fx {
                f[0] += (f[1] - f[0]) * 0.002;
            }
            self.amp_now += (self.amp_to - self.amp_now) * 0.06;
            self.g += (self.g_to - self.g) * 0.06;
            // the voice and its distortion run at twice the host rate
            for _ in 0..2 {
                let mut y = 0.0;
                if self.active() || self.amp_now > 1e-6 {
                    let (b, _) = self.osc[1].tick(self.dt[1], self.wave[1], self.pw);
                    let dt = (self.dt[0] * (1.0 + self.fm * b)).clamp(1e-6, 0.24);
                    let (a, sub) = self.osc[0].tick(dt, self.wave[0], self.pw);
                    let x = (a * (1.0 - self.mix) + b * self.mix) * 0.85 + sub * sub_l + self.rng.next() * noise_l;
                    let x = sat(x * drive) * makeup;
                    let g = if filtfm > 0.0 {
                        Ladder::gain((self.fc * 2f32.powf(filtfm * b)).clamp(12.0, 0.45 * self.sr), os)
                    } else {
                        self.g
                    };
                    y = self.filter.tick(x, g, self.k) * self.amp_now;
                }
                if self.fx[0][0] > 1e-4 {
                    y += (self.dirt(y, kind) - y) * self.fx[0][0];
                }
                self.dec.push(y);
            }
            let mut x = self.dec.get();
            self.dc += (x - self.dc) * (60.0 / self.sr); // asymmetric distortion leaves an offset
            x -= self.dc;
            let (ml, mr) = self.motion.tick(x, motion, rate, depth, self.fx[1][0]);
            let (el, er) = self.echo.tick((ml + mr) * 0.5 * self.fx[2][0], self.echo_s, feedback, self.tone);
            let (a, b) = (ml + el, mr + er);
            let (wl, wr) = self.reverb.tick((a + b) * 0.5, size);
            let m = self.fx[3][0];
            let dry = 1.0 - 0.5 * m;
            self.vol[0] += (self.vol[1] - self.vol[0]) * 0.001;
            *l = sat((a * dry + wl * m * 1.3) * self.vol[0]);
            *r = sat((b * dry + wr * m * 1.3) * self.vol[0]);
        }
    }
}
