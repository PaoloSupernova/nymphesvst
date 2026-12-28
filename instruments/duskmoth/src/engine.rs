//! Six voices: oscillator + sub + noise > drive > high-pass > ladder > amp, into a reverb.
use crate::params::*;
use shared::dsp::*;

pub const VOICES: usize = 6;

#[derive(Clone)]
struct Voice {
    osc: Osc,
    filter: Ladder,
    dec: Decimator,
    e1: Env,
    e2: Env,
    lfo: Lfo,
    rng: Rng,
    hp: f32,
    key: u8,
    held: bool,
    sustained: bool,
    note: f32,
    target: f32,
    vel: f32,
    /// Position in a detuned stack, -1..1
    spread: f32,
    gain: f32,
    pan: f32,
    fade: f32,
    drift: f32,
    drift_to: f32,
    /// Fixed component tolerances: pitch, cutoff, envelope time
    tol: [f32; 3],
    age: u64,
    dt: f32,
    pw: f32,
    hp_c: f32,
    g_to: f32,
    amp_to: f32,
    g: f32,
    amp: f32,
}

impl Voice {
    fn new(i: usize) -> Self {
        let mut rng = Rng(0x9E37_79B9u32.wrapping_mul(i as u32 + 1) ^ 0xA5A5);
        for _ in 0..8 {
            rng.next();
        }
        let tol = [rng.next(), rng.next(), rng.next()];
        let mut osc = Osc::default();
        osc.ph = 0.5 + 0.49 * rng.next();
        Self {
            osc, tol, rng,
            filter: Ladder::default(), dec: Decimator::default(),
            e1: Env::default(), e2: Env::default(), lfo: Lfo::default(),
            hp: 0.0, key: 0, held: false, sustained: false, note: 60.0, target: 60.0, vel: 1.0,
            spread: 0.0, gain: 1.0, pan: 0.0, fade: 0.0, drift: 0.0, drift_to: 0.0, age: 0,
            dt: 0.001, pw: 0.5, hp_c: 0.0, g_to: 0.1, amp_to: 0.0, g: 0.1, amp: 0.0,
        }
    }
    fn active(&self) -> bool {
        self.e2.stage != Stage::Idle
    }
    fn gate_off(&mut self) {
        self.held = false;
        self.sustained = false;
        self.e1.gate(false);
        self.e2.gate(false);
    }
}

const CHORDS: [&[u8]; 8] = [
    &[0], &[0, 7], &[0, 3, 7], &[0, 4, 7], &[0, 3, 7, 10], &[0, 4, 7, 11], &[0, 5, 7],
    &[0, 3, 7, 10, 14],
];
/// Voices stacked per note, by play mode
const STACK: [usize; 6] = [1, 2, 3, 6, 4, 1];

pub struct Engine {
    pub p: [f32; COUNT],
    sr: f32,
    v: Vec<Voice>,
    reverb: Reverb,
    lfo: Lfo,
    rng: Rng,
    held: Vec<(u8, f32)>,
    pedal: bool,
    clock: u64,
    phase: usize,
    last: Option<f32>,
    bend: [f32; 2],
    wheel: [f32; 2],
    touch: [f32; 2],
    vib: f32,
    cut: f32,
    vol: [f32; 2],
    mix: f32,
}

fn stack_pos(i: usize, n: usize) -> f32 {
    if n < 2 { 0.0 } else { 2.0 * i as f32 / (n - 1) as f32 - 1.0 }
}

impl Engine {
    pub fn new(sr: f32) -> Self {
        let mut p = [0.0; COUNT];
        p.iter_mut().zip(&PARAMS).for_each(|(p, d)| *p = d.default);
        Self {
            cut: p[CUTOFF], vol: [0.5; 2], mix: p[MIX], p, sr,
            v: (0..VOICES).map(Voice::new).collect(),
            reverb: Reverb::new(sr),
            lfo: Lfo::default(), rng: Rng(0x1234_5678),
            held: Vec::with_capacity(128), // never grows on the audio thread
            pedal: false, clock: 0, phase: 0, last: None,
            bend: [0.0; 2], wheel: [0.0; 2], touch: [0.0; 2], vib: 0.0,
        }
    }

    fn choice(&self, i: usize) -> usize {
        self.p[i].round().max(0.0) as usize
    }
    fn stack(&self) -> usize {
        STACK[self.choice(MODE).min(5)]
    }
    /// Unison and mono play one key at a time
    fn single(&self) -> bool {
        self.choice(MODE) >= 3
    }
    pub fn active(&self) -> usize {
        self.v.iter().filter(|v| v.active()).count()
    }
    pub fn level(&self, i: usize) -> f32 {
        self.v[i].e2.v
    }

    // ---- notes ----------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn begin(&mut self, i: usize, key: u8, note: f32, vel: f32, pos: f32, stack: usize, pan: f32, from: Option<f32>) {
        self.clock += 1;
        let v = &mut self.v[i];
        (v.key, v.target, v.vel, v.spread, v.pan) = (key, note, vel, pos, pan);
        (v.held, v.sustained, v.age) = (true, false, self.clock);
        v.gain = 1.0 / (stack as f32).sqrt();
        if let Some(from) = from {
            if !v.active() {
                v.filter = Ladder::default();
                v.hp = 0.0;
                v.amp = 0.0;
            }
            v.e1.gate(true);
            v.e2.gate(true);
            v.fade = 0.0;
            v.lfo.ph = 0.0;
            v.note = from;
        }
    }

    fn play_single(&mut self, key: u8, vel: f32, retrigger: bool) {
        let chord = CHORDS[self.choice(CHORD).min(7)];
        let n = chord.len().max(self.stack());
        for i in 0..VOICES {
            if i < n {
                let step = chord[i % chord.len()] as f32;
                let note = key as f32 + step;
                let v = &self.v[i];
                let from = (retrigger || !v.active() || !v.held).then(|| match self.last {
                    Some(_) if self.p[GLIDE] > 0.0 && v.active() => v.note,
                    Some(last) if self.p[GLIDE] > 0.0 => last + step,
                    _ => note,
                });
                let pos = stack_pos(i, n);
                self.begin(i, key, note, vel, pos, n, pos, from);
            } else {
                self.v[i].gate_off();
            }
        }
        self.last = Some(key as f32);
    }

    /// Free voices first, then released, then held; the oldest within each group.
    fn allocate(&self) -> usize {
        (0..VOICES)
            .min_by_key(|&i| {
                let v = &self.v[i];
                (if !v.active() { 0 } else if v.held || v.sustained { 2 } else { 1 }, v.age)
            })
            .unwrap_or(0)
    }

    pub fn note_on(&mut self, key: u8, vel: f32) {
        self.held.retain(|h| h.0 != key);
        let first = self.held.is_empty();
        self.held.push((key & 127, vel));
        if self.single() {
            return self.play_single(key, vel, first || self.p[LEGATO] < 0.5);
        }
        self.v.iter_mut().filter(|v| v.key == key && v.active()).for_each(Voice::gate_off);
        let chord = CHORDS[self.choice(CHORD).min(7)];
        let stack = self.stack();
        let n = (chord.len() * stack).min(VOICES);
        for i in 0..n {
            let step = chord[i % chord.len()] as f32;
            let copies = (n - i % chord.len()).div_ceil(chord.len());
            let from = match self.last {
                Some(last) if self.p[GLIDE] > 0.0 => last + step,
                _ => key as f32 + step,
            };
            let slot = self.allocate();
            let pan = [-0.35, 0.35, -0.65, 0.65, -0.95, 0.95][slot];
            self.begin(slot, key, key as f32 + step, vel, stack_pos(i / chord.len(), copies), stack, pan, Some(from));
        }
        self.last = Some(key as f32);
    }

    pub fn note_off(&mut self, key: u8) {
        self.held.retain(|h| h.0 != key);
        if self.single() && !self.pedal && self.v.iter().any(|v| v.held && v.key == key) {
            // fall back to the most recent key still down
            if let Some(&(k, vel)) = self.held.last() {
                return self.play_single(k, vel, self.p[LEGATO] < 0.5);
            }
        }
        let pedal = self.pedal;
        for v in self.v.iter_mut().filter(|v| v.key == key && v.held) {
            if pedal {
                v.held = false;
                v.sustained = true;
            } else {
                v.gate_off();
            }
        }
    }

    pub fn control(&mut self, cc: u8, x: f32) {
        match cc {
            1 => self.wheel[1] = x,
            64 => {
                self.pedal = x >= 0.5;
                if !self.pedal {
                    self.v.iter_mut().filter(|v| v.sustained).for_each(Voice::gate_off);
                }
            }
            120 => {
                for (i, v) in self.v.iter_mut().enumerate() {
                    *v = Voice::new(i);
                }
                self.held.clear();
                self.pedal = false;
                self.reverb.clear();
            }
            123 => {
                self.held.clear();
                self.pedal = false;
                self.v.iter_mut().for_each(Voice::gate_off);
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
        let Self { p, sr, v: voices, .. } = self;
        let (p, sr) = (&*p, *sr);
        let dt = CTL as f32 / sr;
        let os = sr * 2.0;
        let sm = coef(dt, 0.008);
        self.cut += (p[CUTOFF] - self.cut) * sm;
        for x in [&mut self.bend, &mut self.wheel, &mut self.touch] {
            x[0] += (x[1] - x[0]) * sm;
        }
        self.vol[1] = p[VOLUME] * p[VOLUME] * 2.2;
        self.reverb.set(p[DECAY], p[TONE]);
        let exp = |c: (f32, f32), v: f32| c.0 * c.1.powf(v);
        let global = self.lfo.step(exp(LFO, p[L2RATE]) * dt, p[L2WAVE] as usize, &mut self.rng);
        self.vib = (self.vib + 5.3 * dt).fract();
        let vibrato = (std::f32::consts::TAU * self.vib).sin() * self.wheel[0] * p[WHEEL];
        // fader times are roughly time-to-arrive, so convert to RC constants
        let times = [A1, D1, R1, A2, D2, R2].map(|i| exp(TIME, p[i]) * if i == A1 || i == A2 { 0.68 } else { 0.25 });
        let glide = if p[GLIDE] > 0.0 { coef(dt, 0.004 * 250f32.powf(p[GLIDE])) } else { 1.0 };
        let hp_c = coef(1.0 / os, 1.0 / (std::f32::consts::TAU * exp(HPF, p[HIPASS])));
        let age = p[AGE];

        for v in voices.iter_mut().filter(|v| v.active()) {
            let [a1, d1, r1, a2, d2, r2] = times.map(|t| coef(dt, t * (1.0 + 0.25 * age * v.tol[2])));
            v.e1.step(a1, d1, p[S1], r1);
            v.e2.step(a2, d2, p[S2], r2);
            v.note += (v.target - v.note) * glide;
            if v.rng.next() > 0.995 {
                v.drift_to = v.rng.next();
            }
            v.drift += (v.drift_to - v.drift) * dt * 1.5;
            v.fade = if p[L1FADE] > 0.0 {
                (v.fade + dt / (6.0 * p[L1FADE] * p[L1FADE] + 0.001)).min(1.0)
            } else {
                1.0
            };
            let track = 2f32.powf((v.note - 60.0) / 12.0 * p[L1KEY]);
            let lfo = v.fade * v.lfo.step(exp(LFO, p[L1RATE]) * track * dt, p[L1WAVE] as usize, &mut v.rng);

            let semi = v.note + 12.0 * p[OCTAVE] + self.bend[0] * p[BEND] + vibrato
                + lfo * p[L1PITCH] * p[L1PITCH] * 24.0
                + v.e1.v * p[ENVPITCH] * p[ENVPITCH].abs() * 36.0
                + v.spread * p[DETUNE] * p[DETUNE] * 0.6
                + age * (0.10 * v.tol[0] + 0.12 * v.drift);
            v.dt = (440.0 * 2f32.powf((semi - 69.0) / 12.0) / os).clamp(1e-6, 0.24);

            let octaves = p[ENVAMT] * 7.0 * v.e1.v
                + p[TRACK] * (v.note - 60.0) / 12.0
                + lfo * p[L1CUT] * 3.0
                + global * p[L2CUT] * 3.0
                + (v.vel - 0.5) * p[VELCUT] * 4.0
                + self.touch[0] * p[TOUCH] * 4.0
                + age * (0.12 * v.tol[1] + 0.05 * v.drift);
            let fc = (exp(CUT, self.cut) * 2f32.powf(octaves)).clamp(12.0, 20000f32.min(0.45 * sr));
            v.g_to = Ladder::gain(fc, os);
            v.hp_c = hp_c;
            v.pw = (0.5 + 0.45 * p[WIDTH] + 0.42 * global * p[L2WIDTH]).clamp(0.05, 0.95);
            v.amp_to = v.e2.v * v.gain * (1.0 - p[VELAMP] * (1.0 - v.vel))
                * (1.0 - p[L2AMP] * (0.5 - 0.5 * global));
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            if self.phase == 0 {
                self.update();
            }
            self.phase = (self.phase + 1) % CTL;
            let p = &self.p;
            let (drive, makeup) = (0.5 + 2.2 * p[DRIVE], 0.7 / (0.55 + 0.9 * p[DRIVE]));
            let feedback = p[RESO] * 4.25;
            let (mut a, mut b) = (0.0, 0.0);
            for v in self.v.iter_mut().filter(|v| v.active()) {
                // smoothing the control-rate values removes stepping
                v.amp += (v.amp_to - v.amp) * 0.06;
                v.g += (v.g_to - v.g) * 0.06;
                for _ in 0..2 {
                    let (main, sub) = v.osc.tick(v.dt, p[WAVE], v.pw);
                    let x = main * p[OSC] * 0.7 + sub * p[SUB] * 0.55 + v.rng.next() * p[NOISE] * 0.7;
                    let x = sat(x * drive) * makeup;
                    v.hp += (x - v.hp) * v.hp_c;
                    let y = v.filter.tick(x - v.hp, v.g, feedback);
                    v.dec.push(y);
                }
                let s = v.dec.get() * v.amp * 0.45;
                let pan = v.pan * p[SPREAD];
                a += s * (1.0 - pan.max(0.0));
                b += s * (1.0 + pan.min(0.0));
            }
            self.vol[0] += (self.vol[1] - self.vol[0]) * 0.001;
            self.mix += (p[MIX] - self.mix) * 0.001;
            let (wl, wr) = self.reverb.tick((a + b) * 0.5, p[SIZE]);
            let dry = 1.0 - 0.5 * self.mix;
            // soft ceiling, so stacked voices round off instead of clipping
            *l = sat((a * dry + wl * self.mix * 1.3) * self.vol[0]);
            *r = sat((b * dry + wr * self.mix * 1.3) * self.vol[0]);
        }
    }
}
