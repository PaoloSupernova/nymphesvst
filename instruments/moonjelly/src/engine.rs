//! Three analogue-style oscillators, three wavetable oscillators and noise, shared out between one,
//! three or six notes, into one filter. Five envelopes, five LFOs and a 64-step sequencer.
use crate::params::*;
use crate::wavetable::Tables;
use shared::dsp::*;
use std::f32::consts::TAU;

pub const VOICES: usize = 6;
const SLIDE: f32 = 0.03;
/// Matching envelope and LFO controls sit this far apart in the table
const ENV_STRIDE: usize = E2DEL - E1DEL;
const LFO_STRIDE: usize = L2SHAPE - L1SHAPE;

/// Sine, triangle, saw or pulse with hard sync. Steps are smoothed one sample late, wherever they fall.
#[derive(Clone, Default)]
struct Osc {
    ph: f32,
    last: f32,
}
impl Osc {
    fn shape(ph: f32, shape: usize, pw: f32) -> f32 {
        match shape {
            0 => (TAU * ph).sin(),
            1 => 1.0 - 4.0 * ((ph + 0.25).fract() - 0.5).abs(),
            2 => 1.0 - 2.0 * ph,
            _ => (if ph < pw { 1.0 } else { -1.0 }) * 0.8 - (2.0 * pw - 1.0) * 0.8,
        }
    }
    /// `reset` is how long ago, in samples, a master restarted this one. Returns the output and
    /// the same measure for this oscillator's own cycle.
    #[inline]
    fn tick(&mut self, dt: f32, shape: usize, pw: f32, reset: Option<f32>) -> (f32, Option<f32>) {
        let (mut before, mut after) = (0.0, 0.0);
        let mut step = |height: f32, ago: f32| {
            before += 0.5 * height * ago * ago;
            after -= 0.5 * height * (1.0 - ago) * (1.0 - ago);
        };
        let old = self.ph;
        let mut wrapped = None;
        if let Some(ago) = reset {
            let end = (old + dt * (1.0 - ago)).fract();
            step(Self::shape(0.0, shape, pw) - Self::shape(end, shape, pw), ago);
            self.ph = ago * dt;
        } else {
            self.ph = old + dt;
            if shape == 3 && old < pw && self.ph >= pw {
                step(-1.6, (self.ph - pw) / dt);
            }
            if self.ph >= 1.0 {
                self.ph -= 1.0;
                let ago = (self.ph / dt).min(1.0);
                wrapped = Some(ago);
                match shape {
                    2 => step(2.0, ago),
                    3 => step(1.6, ago),
                    _ => {}
                }
            }
        }
        let out = self.last + before;
        self.last = Self::shape(self.ph, shape, pw) + after;
        (out, wrapped)
    }
}

/// An envelope that can wait before its attack, and repeat while the key is held
#[derive(Clone, Default)]
struct Shaper {
    env: Env,
    wait: Option<f32>,
}
impl Shaper {
    fn gate(&mut self, on: bool, delay: f32) {
        self.wait = None;
        if on && delay > 0.0 {
            self.wait = Some(delay);
        } else {
            self.env.gate(on);
        }
    }
    fn active(&self) -> bool {
        self.wait.is_some() || self.env.stage != Stage::Idle
    }
    /// `t` holds the attack, decay and release coefficients
    fn step(&mut self, dt: f32, t: [f32; 3], sustain: f32, looping: bool) {
        if let Some(w) = &mut self.wait {
            *w -= dt;
            if *w <= 0.0 {
                self.wait = None;
                self.env.gate(true);
            }
        }
        self.env.step(t[0], t[1], sustain, t[2]);
        if looping && self.env.stage == Stage::Decay && self.env.v - sustain < 0.01 {
            self.env.gate(true);
        }
    }
}

#[derive(Clone, Default)]
struct Voice {
    amp: Shaper,
    key: u8,
    down: bool,
    note: f32,
    target: f32,
    vel: f32,
    age: u64,
}

pub struct Engine {
    pub p: [f32; COUNT],
    pub bpm: f32,
    sr: f32,
    tables: &'static Tables,
    v: [Voice; VOICES],
    osc: [Osc; 3],
    wave_ph: [f32; 3],
    third: f32,
    /// Three assignable envelopes, then the filter's
    env: [Shaper; 4],
    lfo_ph: [f32; 5],
    lfo: [f32; 5],
    rng: Rng,
    /// Keys in play order: key, velocity, still physically down
    held: Vec<(u8, f32, bool)>,
    pedal: bool,
    clock: u64,
    turn: usize,
    last: Option<f32>,
    lead: f32,
    vel: f32,
    accent: f32,
    sliding: bool,
    step: Option<usize>,
    next_in: f64,
    gate_in: f64,
    bend: [f32; 2],
    /// Pad X, wheel plus pad Y, pressure: now, target
    touch: [[f32; 2]; 3],
    pad_y: f32,
    wheel: f32,
    drift: [[f32; 2]; 6],
    phase: usize,
    // refreshed at control rate
    dt: [f32; 6],
    pos: [[f32; 2]; 3],
    /// Level of each oscillator, then noise: now, target
    gain: [[f32; 2]; 7],
    pw: f32,
    fm: f32,
    fc: f32,
    reso: f32,
    drive: f32,
    g: [f32; 2],
    amp: [f32; 2],
    vol: [f32; 2],
    fx: [[f32; 2]; 2],
    noise_lp: f32,
    ladder: Ladder,
    svf: Svf,
    dec: Decimator,
    dc: f32,
    motion: Motion,
    reverb: Reverb,
}

fn exp(c: (f32, f32), v: f32) -> f32 {
    c.0 * c.1.powf(v)
}

/// Sine > triangle > square > saw
fn morph(ph: f32, shape: f32) -> f32 {
    let at = |k: usize| match k {
        0 => (TAU * ph).sin(),
        1 => 1.0 - 4.0 * ((ph + 0.25).fract() - 0.5).abs(),
        2 => if ph < 0.5 { 1.0 } else { -1.0 },
        _ => 1.0 - 2.0 * ph,
    };
    let s = shape.clamp(0.0, 1.0) * 3.0;
    let k = (s as usize).min(2);
    at(k) + (at(k + 1) - at(k)) * (s - k as f32)
}

impl Engine {
    pub fn new(sr: f32) -> Self {
        let mut p = [0.0; COUNT];
        p.iter_mut().zip(&PARAMS).for_each(|(p, d)| *p = d.default);
        Self {
            p, bpm: 120.0, sr, tables: Tables::get(),
            v: Default::default(), osc: Default::default(), wave_ph: [0.1, 0.45, 0.8], third: 0.0,
            env: Default::default(), lfo_ph: [0.0; 5], lfo: [0.0; 5], rng: Rng(0x0E11_1F15),
            held: Vec::with_capacity(128), pedal: false, clock: 0, turn: 0, last: None, lead: 60.0,
            vel: 0.8, accent: 0.0, sliding: false, step: None, next_in: 0.0, gate_in: 0.0,
            bend: [0.0; 2], touch: [[0.0; 2]; 3], pad_y: 0.0, wheel: 0.0, drift: [[0.0; 2]; 6], phase: 0,
            dt: [0.001; 6], pos: [[0.0; 2]; 3], gain: [[0.0; 2]; 7], pw: 0.5, fm: 0.0, fc: 500.0, reso: 0.0,
            drive: 0.0, g: [0.1; 2], amp: [0.0; 2], vol: [0.5; 2], fx: [[0.0; 2]; 2], noise_lp: 0.0,
            ladder: Ladder::default(), svf: Svf::default(), dec: Decimator::default(), dc: 0.0,
            motion: Motion::new(sr), reverb: Reverb::new(sr),
        }
    }

    fn choice(&self, i: usize) -> usize {
        self.p[i].round().max(0.0) as usize
    }
    /// Notes available at once
    fn voices(&self) -> usize {
        [1, 3, 6][self.choice(MODE).min(2)]
    }
    fn running(&self) -> bool {
        self.p[SEQ] >= 0.5
    }
    fn delay(&self, i: usize) -> f32 {
        DELAY * self.p[i] * self.p[i]
    }
    pub fn active(&self) -> bool {
        self.v.iter().any(|v| v.amp.active())
    }
    pub fn current_step(&self) -> Option<usize> {
        self.step
    }
    /// Overall level, step number (0 when stopped), then six notes
    pub fn lamps(&self) -> [f32; 8] {
        let v = |i: usize| self.v[i].amp.env.v;
        [self.amp[0], self.step.map_or(0.0, |s| s as f32 + 1.0), v(0), v(1), v(2), v(3), v(4), v(5)]
    }

    // ---- notes ----------------------------------------------------------

    fn play(&mut self, i: usize, key: u8, note: f32, vel: f32, retrigger: bool) {
        self.clock += 1;
        let delay = self.delay(EADEL);
        let from = self.last.unwrap_or(note);
        let glide = self.p[GLIDE] > 0.0 || self.sliding;
        let mono = self.voices() == 1;
        let v = &mut self.v[i];
        let fresh = !v.amp.active();
        if !glide {
            v.note = note;
        } else if fresh || !mono && !self.sliding {
            v.note = from;
        }
        (v.key, v.target, v.vel, v.age) = (key, note, vel, self.clock);
        if retrigger || !v.down || fresh {
            v.amp.gate(true, delay);
        }
        v.down = true;
        (self.last, self.lead, self.vel) = (Some(note), note, vel);
    }
    fn shapers(&mut self, on: bool) {
        for i in 0..4 {
            let delay = self.delay(E1DEL + i * ENV_STRIDE);
            self.env[i].gate(on, delay);
        }
    }
    fn all_off(&mut self) {
        for v in self.v.iter_mut().filter(|v| v.down) {
            v.down = false;
            v.amp.gate(false, 0.0);
        }
        self.shapers(false);
    }
    /// Idle notes before released ones before held ones, the oldest within each
    fn allocate(&mut self) -> usize {
        let n = self.voices();
        let from = if self.choice(ORDER) == 1 { self.turn } else { 0 };
        let i = (0..n).map(|k| (k + from) % n)
            .min_by_key(|&i| {
                let v = &self.v[i];
                if !v.amp.active() { (0, 0) } else { (1 + v.down as u8, v.age) }
            })
            .unwrap_or(0);
        self.turn = (i + 1) % n;
        i
    }
    fn start(&mut self, key: u8, vel: f32, first: bool) {
        (self.sliding, self.accent) = (false, 0.0);
        let retrigger = first || self.p[LEGATO] < 0.5;
        let i = if self.voices() == 1 {
            0
        } else {
            (0..self.voices()).find(|&i| self.v[i].key == key && self.v[i].amp.active()).unwrap_or_else(|| self.allocate())
        };
        self.play(i, key, key as f32, vel, retrigger || self.voices() > 1);
        if retrigger {
            self.shapers(true);
        }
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
            return; // the sequencer picks new keys up on its next step
        }
        self.start(key, vel, first);
    }
    pub fn note_off(&mut self, key: u8) {
        if self.pedal {
            self.held.iter_mut().filter(|h| h.0 == key).for_each(|h| h.2 = false);
        } else {
            self.held.retain(|h| h.0 != key);
            self.released();
        }
    }
    /// Lets go of notes whose keys are up
    fn released(&mut self) {
        let Some(&(key, vel, _)) = self.held.last() else {
            self.step = None;
            return self.all_off();
        };
        if self.running() {
            return;
        }
        if self.voices() == 1 {
            if self.v[0].key != key {
                self.start(key, vel, false);
            }
            return;
        }
        for v in &mut self.v {
            if v.down && !self.held.iter().any(|h| h.0 == v.key) {
                v.down = false;
                v.amp.gate(false, 0.0);
            }
        }
    }

    pub fn control(&mut self, cc: u8, x: f32) {
        match cc {
            1 => self.wheel = x,
            64 => {
                self.pedal = x >= 0.5;
                if !self.pedal && self.held.iter().any(|h| !h.2) {
                    self.held.retain(|h| h.2);
                    self.released();
                }
            }
            120 | 123 => {
                self.held.clear();
                (self.pedal, self.step) = (false, None);
                self.all_off();
                if cc == 120 {
                    self.v = Default::default();
                    self.env = Default::default();
                    (self.ladder, self.svf, self.dec) = (Ladder::default(), Svf::default(), Decimator::default());
                    (self.amp, self.dc, self.last) = ([0.0; 2], 0.0, None);
                    self.motion.clear();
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
        self.touch[2][1] = x;
    }
    pub fn pad(&mut self, x: f32, y: f32) {
        self.touch[0][1] = x;
        self.pad_y = y;
    }

    fn sequence(&mut self, dt: f64) {
        if !self.running() {
            if self.step.take().is_some() {
                self.all_off();
                let from = self.held.len().saturating_sub(self.voices());
                for i in from..self.held.len() {
                    let (key, vel, _) = self.held[i];
                    self.start(key, vel, i == from);
                }
            }
            return;
        }
        if self.held.is_empty() {
            return;
        }
        self.next_in -= dt;
        self.gate_in -= dt;
        if self.step.is_none() || self.next_in <= 0.0 {
            let len = (self.p[SEQLEN] as usize).clamp(1, STEPS);
            let first = self.step.is_none();
            if first {
                self.all_off();
                self.turn = 0;
            }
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
                self.all_off();
                return;
            }
            let slide = state == 3 && self.v.iter().any(|v| v.down);
            if !slide {
                self.all_off();
            }
            // each held key plays the step, so a chord moves as one
            let n = self.voices();
            let chord = self.held.len().min(n);
            let at = if self.choice(ORDER) == 1 && !slide { self.turn } else if slide { self.turn + n - chord % n } else { 0 };
            self.sliding = slide;
            self.accent = if state == 2 { 1.0 } else { 0.0 };
            for k in 0..chord {
                let (key, vel, _) = self.held[self.held.len() - chord + k];
                let vel = if state == 2 { 1.0 } else { vel * 0.8 };
                self.play((at + k) % n, key, key as f32 + self.p[NOTE00 + s], vel, !slide);
            }
            if !slide {
                self.turn = (at + chord) % n;
                self.shapers(true);
            }
        } else if self.gate_in <= 0.0 && self.v.iter().any(|v| v.down) {
            self.all_off();
        }
    }

    // ---- audio ----------------------------------------------------------

    fn update(&mut self) {
        let dt = CTL as f32 / self.sr;
        self.sequence(dt as f64);
        let os = self.sr * 2.0;
        let sm = coef(dt, 0.008);
        let n = self.voices();
        for v in self.v[n..].iter_mut().filter(|v| v.down) {
            v.down = false; // the mode changed under a held chord
            v.amp.gate(false, 0.0);
        }
        self.touch[1][1] = (self.wheel + self.pad_y).clamp(-1.0, 1.0);
        self.bend[0] += (self.bend[1] - self.bend[0]) * sm;
        for x in &mut self.touch {
            x[0] += (x[1] - x[0]) * sm;
        }
        let beat = 60.0 / self.bpm.clamp(20.0, 400.0);

        // modulation: LFOs use the previous tick for changes to themselves
        let p = &self.p;
        let mut d = [0.0f32; dest::COUNT];
        let mut add = |to: usize, v: f32| d[(p[to].round().max(0.0) as usize).min(dest::COUNT - 1)] += v;
        for (i, (to, amt)) in [(E1TO, E1AMT), (E2TO, E2AMT), (E3TO, E3AMT)].into_iter().enumerate() {
            add(to, self.env[i].env.v * p[amt]);
        }
        for (i, (to, amt)) in [(XTO, XAMT), (YTO, YAMT), (ZTO, ZAMT)].into_iter().enumerate() {
            add(to, self.touch[i][0] * p[amt]);
        }
        if let Some(s) = self.step {
            add(LANEA, p[A00 + s]);
            add(LANEB, p[B00 + s]);
        }
        for i in 1..5 {
            add(L1TO + i * LFO_STRIDE, self.lfo[i] * p[L1AMT + i * LFO_STRIDE]);
        }
        let first = self.lfo[0] * (p[L1AMT] + d[dest::DEPTH1]).clamp(-1.0, 1.0);
        d[(p[L1TO].round().max(0.0) as usize).min(dest::COUNT - 1)] += first;
        let speed = 2f32.powf(d[dest::RATES].clamp(-1.0, 1.0) * 4.0);
        for i in 0..5 {
            let at = i * LFO_STRIDE;
            let sync = SYNC_BEATS[self.choice(L1SYNC + at).min(9)];
            let hz = if sync > 0.0 { 1.0 / (sync * beat) } else { exp(LFO, self.p[L1RATE + at]) };
            self.lfo_ph[i] = (self.lfo_ph[i] + hz * speed * dt).fract();
            self.lfo[i] = morph(self.lfo_ph[i], self.p[L1SHAPE + at]);
        }

        let p = &self.p;
        let times = |at: usize| {
            let rc = |i: usize, k: f32| coef(dt, exp(TIME, p[i]) * k);
            [rc(at + 1, 0.68), rc(at + 2, 0.25), rc(at + 4, 0.25)]
        };
        for (i, e) in self.env.iter_mut().enumerate() {
            let at = E1DEL + i * ENV_STRIDE;
            e.step(dt, times(at), p[at + 3], p[at + 5] >= 0.5);
        }
        let glide = match (self.sliding, p[GLIDE] > 0.0) {
            (true, false) => coef(dt, SLIDE),
            (_, true) => coef(dt, 0.004 * 250f32.powf(p[GLIDE])),
            _ => 1.0,
        };
        let t = times(EADEL);
        for v in &mut self.v {
            v.amp.step(dt, t, p[EASUS], p[EALOOP] >= 0.5);
            v.note += (v.target - v.note) * glide;
        }

        // the loudest note sets the final amp; the others are scaled against it before the filter
        let level = |v: &Voice| v.amp.env.v * (1.0 - p[VELAMP] * (1.0 - v.vel));
        let top = self.v.iter().map(level).fold(0.0, f32::max);
        let pitch = |x: f32| x * x.abs() * 24.0; // fine near the centre, two octaves at the ends
        let common = 12.0 * p[OCTAVE] + self.bend[0] * p[BEND] + pitch(d[dest::PITCH]);
        for i in 0..6 {
            let digital = i >= 3;
            let k = i % 3;
            let v = &self.v[if n == 6 { i } else if n == 3 { k } else { 0 }];
            if self.rng.next() > 0.995 {
                self.drift[i][1] = self.rng.next();
            }
            self.drift[i][0] += (self.drift[i][1] - self.drift[i][0]) * dt * 1.5;
            // the digital half holds its pitch
            let wander = if digital { 0.0 } else { 0.14 * p[AGE] * self.drift[i][0] };
            let base = if digital { WTUNE1 } else { TUNE1 } + k * (TUNE2 - TUNE1);
            let own = if digital { dest::WPITCH } else { dest::PITCH1 + k };
            let semi = v.note + common + p[base] + p[base + 1] + wander + pitch(d[own]);
            self.dt[i] = (440.0 * 2f32.powf((semi - 69.0) / 12.0) / os).clamp(1e-6, 0.24);
            let group = (1.0 + d[if digital { dest::WAVES } else { dest::OSCS }]).clamp(0.0, 2.0);
            let share = if top > 1e-5 { level(v) / top } else { self.gain[i][1].min(1.0) };
            self.gain[i][1] = p[base + 2] * group * if top > 1e-5 { share } else { 0.0 };
        }
        self.gain[6][1] = (p[NOISE] + d[dest::NOISE]).clamp(0.0, 1.0);
        for k in 0..3 {
            self.pos[k][1] = (p[POS] + p[SPREAD] * (k as f32 - 1.0) * 0.5 + d[dest::WAVE] + d[dest::WAVE1 + k]).clamp(0.0, 1.0);
        }
        self.pw = (0.5 + 0.45 * (p[WIDTH] + d[dest::WIDTH])).clamp(0.05, 0.95);
        self.fm = (p[FM] + d[dest::FM]).clamp(0.0, 1.0).powi(2) * 3.0;
        self.reso = (p[RESO] + d[dest::RESO]).clamp(0.0, 1.0);
        self.drive = (p[DRIVE] + d[dest::DRIVE]).clamp(0.0, 1.0);
        let octaves = p[ENVAMT] * 7.0 * self.env[3].env.v * (1.0 + 0.35 * self.accent)
            + p[TRACK] * (self.lead - 60.0) / 12.0
            + d[dest::CUTOFF] * 5.0
            + (self.vel - 0.5) * p[VELCUT] * 4.0;
        self.fc = (exp(CUT, p[CUTOFF]) * 2f32.powf(octaves)).clamp(16.0, 20000f32.min(0.45 * self.sr));
        self.g[1] = self.filter_gain(self.fc);
        self.amp[1] = top * (1.0 + d[dest::VOLUME]).clamp(0.0, 1.5);
        self.vol[1] = p[VOLUME] * p[VOLUME] * 1.8;
        self.fx[0][1] = p[CHORUS];
        self.fx[1][1] = p[REVMIX];
        self.reverb.set(p[REVDECAY], 0.6);
    }

    #[inline]
    fn filter_gain(&self, fc: f32) -> f32 {
        if self.p[FMODE] < 0.5 { Ladder::gain(fc, 2.0 * self.sr) } else { Svf::gain(fc, 2.0 * self.sr) }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            if self.phase == 0 {
                self.update();
            }
            self.phase = (self.phase + 1) % CTL;
            let shapes = [SHAPE1, SHAPE2, SHAPE3].map(|i| self.p[i] as usize);
            let (table, sync, fm_to, mode) = (self.choice(TABLE).min(7), self.choice(SYNC), self.choice(FMTO), self.choice(FMODE));
            let colour = self.p[COLOUR];
            let shade = coef(0.5 / self.sr, 1.0 / (TAU * 900.0));
            let (drive, makeup) = (0.4 + 2.4 * self.drive, 0.7 / (0.5 + 0.9 * self.drive));
            for x in self.fx.iter_mut().chain(&mut self.pos) {
                x[0] += (x[1] - x[0]) * 0.004;
            }
            for x in &mut self.gain {
                x[0] += (x[1] - x[0]) * 0.06;
            }
            self.amp[0] += (self.amp[1] - self.amp[0]) * 0.06;
            self.g[0] += (self.g[1] - self.g[0]) * 0.06;
            for _ in 0..2 {
                let mut y = 0.0;
                if self.amp[0] > 1e-6 || self.active() {
                    let push = 2f32.powf(self.fm * self.third);
                    let bent = |i: usize, dt: f32| if fm_to == i || fm_to == 2 || fm_to == 4 { (dt * push).min(0.24) } else { dt };
                    let (a, cycle) = self.osc[0].tick(bent(0, self.dt[0]), shapes[0], self.pw, None);
                    let (b, _) = self.osc[1].tick(bent(1, self.dt[1]), shapes[1], self.pw, cycle.filter(|_| sync & 1 == 1));
                    let (c, _) = self.osc[2].tick(self.dt[2], shapes[2], self.pw, cycle.filter(|_| sync & 2 == 2));
                    self.third = c;
                    let mut x = a * self.gain[0][0] + b * self.gain[1][0] + c * self.gain[2][0];
                    for k in 0..3 {
                        let dt = self.dt[k + 3];
                        self.wave_ph[k] = (self.wave_ph[k] + dt).fract();
                        if self.gain[k + 3][0] > 1e-5 {
                            x += self.tables.read(table, self.pos[k][0], self.wave_ph[k], dt) * 1.2 * self.gain[k + 3][0];
                        }
                    }
                    let white = self.rng.next();
                    self.noise_lp += (white - self.noise_lp) * shade;
                    let tint = if colour < 0.0 { self.noise_lp * 4.0 } else { white - self.noise_lp };
                    x += (white + (tint - white) * colour.abs()) * self.gain[6][0] * 0.7;
                    let x = sat(x * 0.45 * drive) * makeup * 1.6;
                    let g = if fm_to >= 3 && self.fm > 0.0 {
                        self.filter_gain((self.fc * push * push).clamp(16.0, 0.45 * self.sr))
                    } else {
                        self.g[0]
                    };
                    y = if mode == 0 {
                        self.ladder.tick(x, g, self.reso * 4.25)
                    } else {
                        let k = 2.0 - 1.94 * self.reso;
                        let (low, band, high) = self.svf.tick(x, g, k);
                        [low, band * (0.6 + 0.4 * k), high][(mode - 1).min(2)]
                    } * self.amp[0];
                }
                self.dec.push(y);
            }
            let mut x = self.dec.get();
            self.dc += (x - self.dc) * (30.0 / self.sr);
            x -= self.dc;
            let (a, b) = self.motion.tick(x, 0, 0.5, 0.45, self.fx[0][0]);
            let m = self.fx[1][0];
            let (wl, wr) = self.reverb.tick((a + b) * 0.5, 0.75);
            let dry = 1.0 - 0.5 * m;
            self.vol[0] += (self.vol[1] - self.vol[0]) * 0.001;
            *l = sat((a * dry + wl * m * 1.3) * self.vol[0]);
            *r = sat((b * dry + wr * m * 1.3) * self.vol[0]);
        }
    }
}
