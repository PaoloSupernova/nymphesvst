//! Three oscillators over two keys, three ring modulators, a filter that sweeps from low-pass to
//! high-pass, a worn tape echo, and a patch bay read once per sample.
use crate::params::*;
use shared::dsp::*;

pub struct Engine {
    pub p: [f32; COUNT],
    pub bpm: f32,
    sr: f32,
    osc: [Osc; 3],
    filter: Svf,
    dec: Decimator,
    env: Env,
    amp: Env,
    lfo: [Lfo; 2],
    sample: Lfo,
    rng: Rng,
    keys: Keys,
    gate: bool,
    note: [f32; 3],
    target: [f32; 3],
    vel: f32,
    played: bool,
    bend: [f32; 2],
    wheel: [f32; 2],
    touch: [f32; 2],
    drift: [[f32; 2]; 3],
    phase: usize,
    patch: Patch<{ input::COUNT }, { source::COUNT }>,
    // control-rate values
    semi: [f32; 3],
    base: f32,
    vol: [f32; 2],
    incs: [f32; 3],
    /// Attack, decay, release for the filter envelope, and for the amp envelope
    times: [[f32; 3]; 2],
    delay: f32,
    tone: f32,
    level: f32,
    mix: f32,
    echo: Echo,
    /// Tape wear: phase and held value of the coarse sampling, and the wow's phase
    held: (f32, f32),
    wow: f32,
    show: [f32; 2],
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
            osc: Default::default(), filter: Default::default(), dec: Default::default(),
            env: Default::default(), amp: Default::default(), lfo: Default::default(), sample: Default::default(),
            rng: Rng(0xBA7_0045), keys: Default::default(), gate: false,
            note: [60.0; 3], target: [60.0; 3], vel: 0.8, played: false,
            bend: [0.0; 2], wheel: [0.0; 2], touch: [0.0; 2], drift: [[0.0; 2]; 3], phase: 0,
            patch: Default::default(), semi: [60.0; 3], base: 500.0, vol: [0.5; 2], incs: [0.0; 3],
            times: [[0.01; 3]; 2], delay: 0.3, tone: 0.5, level: 0.0, mix: 0.0,
            echo: Echo::new(sr), held: (0.0, 0.0), wow: 0.0, show: [0.0; 2],
        }
    }

    pub fn active(&self) -> bool {
        self.amp.stage != Stage::Idle
    }
    /// Filter envelope, amp envelope, both LFOs, sample and hold, voice level, echo level
    pub fn lamps(&self) -> [f32; 8] {
        let o = &self.patch.out;
        [self.env.v, self.amp.v, o[source::LFO1], o[source::LFO2], o[source::SAMPLE], self.show[0], self.show[1], 0.0]
    }

    /// Two keys split oscillators A and B; C goes with either, or stays put.
    fn follow(&mut self) {
        let Some((new, vel)) = self.keys.last() else { return };
        let other = if self.p[KEYMODE] < 0.5 { self.keys.previous().unwrap_or(new) } else { new };
        let (low, high) = (new.min(other) as f32, new.max(other) as f32);
        self.target[0] = low;
        self.target[1] = high;
        self.vel = vel;
        self.follow_c();
        if !self.played {
            (self.note, self.played) = (self.target, true);
        }
    }
    fn follow_c(&mut self) {
        self.target[2] = [self.target[0], self.target[1], 60.0][(self.p[FOLLOW].round().max(0.0) as usize).min(2)];
    }
    fn set_gate(&mut self, on: bool) {
        self.gate = on;
        self.env.gate(on);
        self.amp.gate(on);
    }
    pub fn note_on(&mut self, key: u8, vel: f32) {
        let first = self.keys.press(key, vel);
        self.follow();
        if first || self.p[TRIGGER] < 0.5 {
            self.set_gate(true);
        }
    }
    pub fn note_off(&mut self, key: u8) {
        if self.keys.lift(key) {
            self.released();
        }
    }
    fn released(&mut self) {
        if self.keys.is_empty() { self.set_gate(false) } else { self.follow() }
    }
    pub fn control(&mut self, cc: u8, x: f32) {
        match cc {
            1 => self.wheel[1] = x,
            64 => {
                if self.keys.pedal(x >= 0.5) {
                    self.released();
                }
            }
            120 | 123 => {
                self.keys.clear();
                self.set_gate(false);
                if cc == 120 {
                    (self.env, self.amp) = Default::default();
                    (self.filter, self.dec) = Default::default();
                    self.level = 0.0;
                    self.held = (0.0, 0.0);
                    self.patch.out = [0.0; source::COUNT];
                    self.echo.clear();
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
        self.follow_c();
        let dt = CTL as f32 / self.sr;
        let p = &self.p;
        // a looping envelope climbs again once it has fallen to its sustain level
        for (e, mode, sus) in [(&mut self.env, LOOPF, SUSTAIN), (&mut self.amp, LOOPA, AMPSUS)] {
            if p[mode] >= 0.5 && e.stage == Stage::Decay && e.v < p[sus] + 0.03 {
                e.gate(true);
            }
        }
        let sm = coef(dt, 0.008);
        for x in [&mut self.bend, &mut self.wheel, &mut self.touch] {
            x[0] += (x[1] - x[0]) * sm;
        }
        let glide = if p[GLIDE] > 0.0 { coef(dt, 0.004 * 400f32.powf(p[GLIDE])) } else { 1.0 };
        for i in 0..3 {
            self.note[i] += (self.target[i] - self.note[i]) * glide;
            if self.rng.next() > 0.995 {
                self.drift[i][1] = self.rng.next();
            }
            self.drift[i][0] += (self.drift[i][1] - self.drift[i][0]) * dt * 1.2;
            let tune = [0.0, p[TUNEB] + p[FINEB], p[TUNEC] + p[FINEC]][i];
            self.semi[i] = self.note[i] + tune + 12.0 * p[OCTAVE] + self.bend[0] * p[BEND] + 0.16 * p[AGE] * self.drift[i][0];
        }
        let oct = p[TRACK] * (self.note[0] - 60.0) / 12.0 + self.touch[0] * 2.0 + 0.08 * p[AGE] * self.drift[1][0];
        self.base = exp(CUT, p[CUTOFF]) * 2f32.powf(oct);
        self.incs = [RATE1, RATE2, SAMPLE].map(|i| exp(LFO, p[i]) / self.sr);
        // attack aims past its peak; falls count four time constants
        let one = 1.0 / self.sr;
        let (rise, fall) = (|i: usize| coef(one, exp(TIME, p[i]) * 0.68), |i: usize| coef(one, exp(TIME, p[i]) * 0.25));
        self.times = [[rise(ATTACK), fall(DECAY), fall(RELEASE)], [rise(AMPATT), fall(AMPDEC), fall(AMPREL)]];
        let beats = BEATS[(p[SYNC].round().max(0.0) as usize).min(BEATS.len() - 1)];
        self.delay = if beats > 0.0 { beats * 60.0 / self.bpm.clamp(30.0, 400.0) } else { exp(ECHO, p[ECHOTIME]) };
        self.tone = coef(one, 1.0 / (std::f32::consts::TAU * (600.0 * 20f32.powf(p[ECHOTONE]))));
        for i in 0..input::COUNT {
            let a = p[AMT00 + i];
            let scaled = match i {
                input::PITCHA | input::PITCHB | input::PITCHC => a * a.abs() * 24.0, // semitones
                input::CUTOFF | input::LFORATE => a * 7.0,
                input::ECHOTIME => a * a.abs(), // octaves
                _ => a,
            };
            self.patch.plug(i, p[SRC00 + i], scaled);
        }
        let o = &mut self.patch.out;
        o[source::VELOCITY] = self.vel;
        o[source::KEY] = (self.target[1] - 60.0) / 24.0;
        o[source::WHEEL] = self.wheel[0];
        self.vol[1] = p[VOLUME] * p[VOLUME] * 1.9;
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let os = self.sr * 2.0;
        let top = 20000f32.min(0.45 * self.sr);
        for (l, r) in left.iter_mut().zip(right) {
            if self.phase == 0 {
                self.update();
            }
            self.phase = (self.phase + 1) % CTL;
            let m = self.patch.read();
            let p = &self.p;

            let [[a, d, rel], [aa, ad, ar]] = self.times;
            self.env.step(a, d, p[SUSTAIN], rel);
            self.amp.step(aa, ad, p[AMPSUS], ar);
            let inc1 = (self.incs[0] * 2f32.powf(m[input::LFORATE].clamp(-10.0, 10.0))).min(0.5);
            let lfo1 = self.lfo[0].step(inc1, p[SHAPE1].round() as usize, &mut self.rng);
            let lfo2 = self.lfo[1].step(self.incs[1], p[SHAPE2].round() as usize, &mut self.rng);
            let sample = self.sample.step(self.incs[2], 4, &mut self.rng);
            let o = &mut self.patch.out;
            (o[source::ENV], o[source::AMP]) = (self.env.v, self.amp.v);
            (o[source::LFO1], o[source::LFO2], o[source::SAMPLE]) = (lfo1, lfo2, sample);

            let level = self.amp.v * (1.0 - p[VELAMP] * (1.0 - self.vel)) * (1.0 + m[input::LEVEL]).clamp(0.0, 1.5);
            self.level += (level - self.level) * 0.15;
            if self.active() || self.level > 1e-6 {
                let dt: [f32; 3] = std::array::from_fn(|i| {
                    (440.0 * 2f32.powf(((self.semi[i] + m[input::PITCHA + i]).clamp(-60.0, 200.0) - 69.0) / 12.0) / os).clamp(1e-7, 0.24)
                });
                let pw = (0.5 + 0.45 * (p[WIDTH] + m[input::WIDTH])).clamp(0.05, 0.95);
                let rings = [RINGAB, RINGBC, RINGCA].map(|i| (p[i] + m[input::RINGS]).clamp(0.0, 1.0));
                let oct = p[ENVCUT] * 7.0 * self.env.v + m[input::CUTOFF];
                let g = Svf::gain((self.base * 2f32.powf(oct.clamp(-12.0, 12.0))).clamp(15.0, top), os);
                let k = 2.0 - 2.02 * (p[RESO] + m[input::RESO]).clamp(0.0, 1.0);
                let mode = 2.0 * (p[MODE] + m[input::MODE]).clamp(0.0, 1.0);
                let (low, band, high) = ((1.0 - mode).max(0.0), 1.0 - (mode - 1.0).abs(), (mode - 1.0).max(0.0));
                let (drive, makeup) = (0.5 + 2.2 * p[DRIVE], 0.75 / (0.55 + 0.9 * p[DRIVE]));
                let (mut x, mut n) = ([0.0; 3], 0.0);
                for _ in 0..2 {
                    for i in 0..3 {
                        x[i] = self.osc[i].tick(dt[i], p[WAVEA + i], pw).0;
                    }
                    n = self.rng.next();
                    let [a, b, c] = x;
                    let mix = 0.55 * (a * p[LEVELA] + b * p[LEVELB] + c * p[LEVELC] + n * p[NOISE])
                        + 0.8 * (a * b * rings[0] + b * c * rings[1] + c * a * rings[2]);
                    let y = self.filter.tick(sat(mix * drive) * makeup, g, k);
                    self.dec.push((y.0 * low + y.1 * band + y.2 * high) * self.level);
                }
                let o = &mut self.patch.out;
                (o[source::OSCA], o[source::OSCB], o[source::OSCC], o[source::NOISE]) = (x[0], x[1], x[2], n);
            } else {
                self.dec.push(0.0);
                self.dec.push(0.0);
            }
            let dry = self.dec.get();

            // wear lowers the tape's sample rate and resolution, and makes its speed wander
            let wear = p[WEAR];
            self.held.0 += (48000.0 * 0.11f32.powf(wear) / self.sr).min(1.0);
            if self.held.0 >= 1.0 {
                self.held.0 = self.held.0.fract();
                let steps = 2f32.powf(14.0 - 8.0 * wear);
                self.held.1 = (dry * steps).round() / steps;
            }
            let worn = if wear > 0.0 { self.held.1 } else { dry };
            self.wow = (self.wow + 0.7 / self.sr).fract();
            let sway = 1.0 + 0.012 * wear * wear * (std::f32::consts::TAU * self.wow).sin();
            let time = self.delay * sway * 2f32.powf(m[input::ECHOTIME].clamp(-4.0, 1.0));
            let (el, er) = self.echo.tick(worn, time, 1.02 * p[REPEATS], self.tone);
            let mix = (p[ECHOMIX] + m[input::ECHOMIX]).clamp(0.0, 1.0);
            self.mix += (mix - self.mix) * 0.01;
            let (d, w) = (1.0 - self.mix * self.mix, 1.2 * self.mix);
            self.vol[0] += (self.vol[1] - self.vol[0]) * 0.001;
            *l = sat((dry * d + el * w) * self.vol[0]);
            *r = sat((dry * d + er * w) * self.vol[0]);
            self.show[0] += (dry.abs() - self.show[0]) * 0.0005;
            self.show[1] += ((el.abs() + er.abs()) * 0.5 - self.show[1]) * 0.0005;
        }
    }
}
