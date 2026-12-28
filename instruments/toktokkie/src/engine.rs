//! Two drum voices, each with its own pattern clocked by the host, an LFO, and a patch bay read once
//! per sample. The mix runs through a soft clipper and a small room.
use crate::params::*;
use shared::dsp::*;
use std::f32::consts::TAU;

/// One voice: oscillators and noise > low-pass > low cut > drive
#[derive(Clone)]
struct Voice {
    sine: f32,
    square: Osc,
    tri: Osc,
    /// Second oscillator, and a third that only the metal tone uses
    second: Osc,
    third: Osc,
    lp: Svf,
    hp: Svf,
    dec: Decimator,
    amp: f32,
    rising: bool,
    bend: f32,
    click: f32,
    vel: f32,
    key: f32,
    level: f32,
    /// The trigger input is high
    high: bool,
    rest: u32,
    /// Last pattern step counted, from the start of the song
    count: Option<i64>,
}
impl Default for Voice {
    fn default() -> Self {
        Self {
            sine: 0.0, square: Osc::default(), tri: Osc::default(), second: Osc::default(), third: Osc::default(),
            lp: Svf::default(), hp: Svf::default(), dec: Decimator::default(),
            amp: 0.0, rising: false, bend: 0.0, click: 0.0, vel: 0.8, key: 0.0, level: 0.0, high: false, rest: 0, count: None,
        }
    }
}

/// Values worked out once per control tick
#[derive(Clone, Copy, Default)]
struct Tick {
    tune: f32,
    decay: f32,
    drive: f32,
    pan: [f32; 2],
    gain: f32,
}

pub struct Engine {
    pub p: [f32; COUNT],
    pub bpm: f32,
    sr: f32,
    v: [Voice; 2],
    t: [Tick; 2],
    patch: Patch<{ input::COUNT }, { source::COUNT }>,
    lfo: f32,
    lfo_inc: f32,
    rng: Rng,
    playing: bool,
    /// Song position in beats
    clock: f64,
    /// The clock has jumped, so a step already under way must not sound
    jumped: bool,
    wheel: [f32; 2],
    bend: [f32; 2],
    phase: usize,
    room: Reverb,
    wet: f32,
    dc: [f32; 2],
    vol: [f32; 2],
}

fn exp(c: (f32, f32), v: f32) -> f32 {
    c.0 * c.1.powf(v)
}

/// Whether a step sounds: `hits` spread evenly over `len`, the first at `shift`
pub fn hit(step: usize, len: usize, hits: usize, shift: usize) -> bool {
    let s = (step + len - shift % len) % len;
    (s * hits.min(len)) % len < hits.min(len)
}

impl Engine {
    pub fn new(sr: f32) -> Self {
        let mut p = [0.0; COUNT];
        p.iter_mut().zip(&PARAMS).for_each(|(p, d)| *p = d.default);
        Self {
            p, bpm: 120.0, sr, v: Default::default(), t: Default::default(), patch: Default::default(),
            lfo: 0.0, lfo_inc: 0.0, rng: Rng(0x70C_70C), playing: false, clock: 0.0, jumped: true,
            wheel: [0.0; 2], bend: [0.0; 2], phase: 0, room: Reverb::new(sr), wet: 0.0, dc: [0.0; 2], vol: [p[VOLUME] * p[VOLUME] * 1.8; 2],
        }
    }

    fn choice(&self, i: usize) -> usize {
        self.p[i].round().max(0.0) as usize
    }
    fn running(&self) -> bool {
        match self.choice(RUN) {
            0 => false,
            1 => self.playing,
            _ => true,
        }
    }
    pub fn active(&self) -> bool {
        self.v.iter().any(|v| v.amp > 1e-4)
    }
    fn length(&self, i: usize) -> usize {
        (self.p[ALEN + i * VOICE] as usize).clamp(2, 16)
    }
    /// Beats per step of a voice's pattern
    fn step_beats(&self, i: usize) -> f64 {
        RATE_BEATS[self.choice(RATE).min(4)] * (self.choice(ADIV + i * VOICE).min(3) + 1) as f64
    }
    pub fn current_step(&self, i: usize) -> Option<usize> {
        self.v[i].count.map(|c| c.rem_euclid(self.length(i) as i64) as usize)
    }
    /// Amp and bend of each voice, step of each pattern (0 when stopped), triangle, square
    pub fn lamps(&self) -> [f32; 8] {
        let step = |i: usize| self.current_step(i).map_or(0.0, |s| s as f32 + 1.0);
        let [a, b] = &self.v;
        [a.amp, a.bend, b.amp, b.bend, step(0), step(1), self.patch.out[source::TRIANGLE], self.patch.out[source::SQUARE]]
    }

    // ---- playing --------------------------------------------------------

    fn strike(&mut self, i: usize, vel: f32, key: f32) {
        let drone = self.p[ADRONE + i * VOICE] >= 0.5;
        let v = &mut self.v[i];
        (v.vel, v.key, v.bend, v.rising) = (vel, key, 1.0, true);
        v.rest = (0.004 * self.sr) as u32;
        v.click = [0.0, 0.45, 1.1][(self.p[ACLICK + i * VOICE] as usize).min(2)];
        if !drone && v.amp < 0.02 {
            // the same phase each time makes each hit land alike
            v.sine = 0.0;
            for o in [&mut v.square, &mut v.tri, &mut v.second, &mut v.third] {
                *o = Osc::default();
                o.ph = 0.75;
            }
        }
        self.patch.out[source::RANDOM] = self.rng.next();
    }
    pub fn note_on(&mut self, key: u8, vel: f32) {
        let (i, home) = if key < 60 { (0, 36.0) } else { (1, 60.0) };
        let shift = if self.p[KEYS] >= 0.5 { key as f32 - home } else { 0.0 };
        self.strike(i, vel, shift);
    }
    pub fn note_off(&mut self, _key: u8) {}
    pub fn control(&mut self, cc: u8, x: f32) {
        match cc {
            1 => self.wheel[1] = x,
            120 => {
                self.v = Default::default();
                self.patch.out = [0.0; source::COUNT];
                self.room.clear();
                (self.dc, self.jumped) = ([0.0; 2], true);
            }
            _ => {}
        }
    }
    pub fn bend(&mut self, x: f32) {
        self.bend[1] = x;
    }
    pub fn pressure(&mut self, _x: f32) {}
    pub fn transport(&mut self, playing: bool, beat: f64) {
        if playing && (!self.playing || (beat - self.clock).abs() > 0.004) {
            (self.clock, self.jumped) = (beat, true);
        }
        self.playing = playing;
    }

    fn sequence(&mut self, dt: f64) {
        let on = self.running();
        if !on {
            self.v.iter_mut().for_each(|v| v.count = None);
            self.jumped = true;
            if !self.playing {
                self.clock = 0.0;
            }
        } else {
            for i in 0..2 {
                let at = self.clock / self.step_beats(i) + 1e-6;
                let (mut count, mut part) = (at.floor() as i64, at.fract().abs());
                let late = self.p[SWING] as f64 * 0.5;
                if count.rem_euclid(2) == 1 {
                    if part < late {
                        count -= 1;
                        part += 1.0;
                    } else {
                        part -= late;
                    }
                }
                let new = self.v[i].count != Some(count);
                self.v[i].count = Some(count);
                if new && (!self.jumped || part < 0.05) {
                    let at = i * VOICE;
                    let step = self.current_step(i).unwrap_or(0);
                    if hit(step, self.length(i), self.p[AHITS + at] as usize, self.p[ASHIFT + at] as usize) {
                        self.strike(i, 0.9, 0.0);
                    }
                }
            }
            self.jumped = false;
        }
        if on || self.playing {
            self.clock += dt * self.bpm.clamp(20.0, 400.0) as f64 / 60.0;
        }
    }

    // ---- audio ----------------------------------------------------------

    fn update(&mut self) {
        let dt = CTL as f32 / self.sr;
        self.sequence(dt as f64);
        let sm = coef(dt, 0.008);
        for x in [&mut self.wheel, &mut self.bend] {
            x[0] += (x[1] - x[0]) * sm;
        }
        let beat = 60.0 / self.bpm.clamp(20.0, 400.0);
        let sync = self.choice(LFOSYNC);
        let beats = match sync {
            0..=7 => SYNC_BEATS[sync],
            _ => (self.step_beats(sync.min(9) - 8) * self.length(sync.min(9) - 8) as f64) as f32,
        };
        self.lfo_inc = if beats > 0.0 {
            if self.running() {
                // stays in step with the song, whatever the position
                let want = (self.clock / beats as f64).rem_euclid(1.0) as f32;
                let off = (want - self.lfo + 1.5).fract() - 0.5;
                self.lfo = (self.lfo + off * 0.2).rem_euclid(1.0);
            }
            1.0 / (beats * beat * self.sr)
        } else {
            exp(LFO, self.p[LFORATE]) / self.sr
        };
        let p = &self.p;
        for i in 0..2 {
            let at = i * VOICE;
            let pan = p[APAN + at];
            self.t[i] = Tick {
                tune: exp(TUNE, p[ATUNE + at]) * 2f32.powf((self.v[i].key + 2.0 * self.bend[0]) / 12.0),
                decay: exp(DECAY, p[ADECAY + at]),
                drive: p[ADRIVE + at],
                pan: [1.0 - pan.max(0.0), 1.0 + pan.min(0.0)],
                gain: p[ALEVEL + at].powi(2) * 1.5,
            };
        }
        for i in 0..input::COUNT {
            let a = p[AMT00 + i];
            let scaled = match i {
                input::LFORATE => a * 7.0,
                _ if i < 12 && i % 6 == input::TUNE => a * a.abs() * 4.0, // octaves
                _ if i < 12 && i % 6 == input::DECAY => a * 5.0,
                _ => a,
            };
            self.patch.plug(i, p[SRC00 + i], scaled);
        }
        self.patch.out[source::WHEEL] = self.wheel[0];
        self.vol[1] = p[VOLUME] * p[VOLUME] * 1.8;
        self.room.set(0.18, 0.55);
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let (one, os) = (1.0 / self.sr, self.sr * 2.0);
        let top = 18500f32.min(0.42 * self.sr);
        let (soft, snap, click) = (one / 0.035, one / 0.0006, coef(one, 0.0016));
        for (l, r) in left.iter_mut().zip(right) {
            if self.phase == 0 {
                self.update();
            }
            self.phase = (self.phase + 1) % CTL;
            let m = self.patch.read();
            self.lfo = (self.lfo + (self.lfo_inc * 2f32.powf(m[input::LFORATE].clamp(-8.0, 8.0))).min(0.45)).fract();
            self.patch.out[source::TRIANGLE] = 1.0 - 4.0 * (self.lfo - 0.5).abs();
            self.patch.out[source::SQUARE] = if self.lfo < 0.5 { 1.0 } else { -1.0 };

            let mut sum = [0.0f32; 2];
            for i in 0..2 {
                let (at, jack) = (i * VOICE, i * 6);
                // a cable into Trig strikes when its source rises; the amount sets how hard
                let (from, amount) = (self.patch.from[jack + input::TRIG], self.patch.amount[jack + input::TRIG]);
                let wire = self.patch.out[from] * amount.signum();
                self.v[i].rest = self.v[i].rest.saturating_sub(1);
                if self.v[i].high {
                    self.v[i].high = wire > 0.25;
                } else if wire > 0.5 && self.v[i].rest == 0 && amount.abs() > 0.01 {
                    self.v[i].high = true;
                    self.strike(i, 0.4 + 0.6 * amount.abs(), 0.0);
                }

                let (p, t) = (&self.p, self.t[i]);
                let v = &mut self.v[i];
                let drone = p[ADRONE + at] >= 0.5;
                let decay = (t.decay * 2f32.powf(m[jack + input::DECAY].clamp(-8.0, 4.0))).max(0.004);
                if v.rising {
                    v.amp += if p[AATTACK + at] >= 0.5 { soft } else { snap };
                    if v.amp >= 1.0 {
                        (v.amp, v.rising) = (1.0, false);
                    }
                } else {
                    v.amp -= v.amp * (6.9 * one / decay).min(1.0);
                }
                // the bend falls faster than the sound, and never drags
                v.bend -= v.bend * (6.9 * one / (0.35 * decay).clamp(0.01, 0.9)).min(1.0);
                v.click -= v.click * click;
                let hit = v.amp * (1.0 - p[AVEL + at] * (1.0 - v.vel));
                let level = if drone { 0.55 } else { hit } * (1.0 + m[jack + input::LEVEL]).clamp(0.0, 2.0);
                v.level += (level - v.level) * if drone { 0.002 } else { 0.5 };

                let out = if v.level > 1e-5 || v.click > 1e-4 {
                    let b = p[ABEND + at];
                    let octaves = (b * b.abs() * 5.0 * v.bend + m[jack + input::TUNE]).clamp(-8.0, 8.0);
                    let hz = (t.tune * 2f32.powf(octaves)).clamp(8.0, 9000.0);
                    let timbre = (p[ATIMBRE + at] + m[jack + input::TIMBRE]).clamp(0.0, 1.0);
                    let morph = (p[AMORPH + at] + m[jack + input::MORPH]).clamp(0.0, 1.0) * 4.0;
                    let noise = p[ANOISE + at];
                    // tune carries the filter with it; timbre opens it and spreads the second oscillator
                    let g = Svf::gain((hz * 2f32.powf(1.2 + 6.0 * timbre)).clamp(40.0, top), os);
                    let ratio = 1.0 + 2.7 * timbre * timbre;
                    let cut: f32 = [0.0, 100.0, 300.0][(p[ALOW + at] as usize).min(2)];
                    let hg = Svf::gain(cut.max(10.0), os);
                    let (dt, stage) = (hz / os, (morph as usize).min(3));
                    let blend = morph - stage as f32;
                    let push = 0.8 + 5.0 * t.drive * t.drive;
                    let make = 1.0 / (0.75 + 1.1 * t.drive);
                    for _ in 0..2 {
                        v.sine = (v.sine + dt).fract();
                        let square = v.square.tick(dt, 1.0, 0.5).0;
                        let tri = v.tri.tick(dt, 0.0, 0.5).0;
                        let second = v.second.tick((dt * ratio).min(0.24), 0.0, 0.5).0;
                        let third = v.third.tick((dt * ratio * 1.483).min(0.24), 1.0, 0.5).0;
                        let tone = |k: usize| match k {
                            0 => (TAU * v.sine).sin(),
                            1 => square * 0.8,
                            2 => (tri + second) * 0.65,
                            3 => (TAU * v.sine + second * (0.8 + 5.0 * timbre)).sin(),
                            _ => square * third * 1.1,
                        };
                        let osc = tone(stage) + (tone(stage + 1) - tone(stage)) * blend;
                        let white = self.rng.next();
                        let x = osc * (1.0 - noise) + white * noise * 1.1;
                        let mut y = v.lp.tick(x, g, 0.9).0;
                        if cut > 0.0 {
                            y = v.hp.tick(y, hg, 1.3).2;
                        }
                        y = sat(y * push) * make * v.level + white * v.click * v.vel * 0.7;
                        v.dec.push(y);
                    }
                    v.dec.get()
                } else {
                    v.dec.push(0.0);
                    v.dec.push(0.0);
                    v.dec.get()
                };
                let from = 1 + i * 3;
                self.patch.out[from] = v.amp;
                self.patch.out[from + 1] = v.bend;
                self.patch.out[from + 2] = out;
                sum[0] += out * t.gain * t.pan[0];
                sum[1] += out * t.gain * t.pan[1];
            }

            let glue = self.p[GLUE];
            let (push, make) = (0.7 + 3.0 * glue, 1.0 / (0.7 + 1.5 * glue));
            let wet = (self.p[ROOM] + m[input::ROOM]).clamp(0.0, 1.0);
            self.wet += (wet - self.wet) * 0.01;
            let (a, b) = self.room.tick((sum[0] + sum[1]) * 0.5, 0.25);
            self.vol[0] += (self.vol[1] - self.vol[0]) * 0.001;
            for (k, (out, w)) in [(l, a), (r, b)].into_iter().enumerate() {
                let x = sat(sum[k] * push) * make + w * self.wet * 1.4;
                self.dc[k] += (x - self.dc[k]) * (25.0 * one);
                *out = sat((x - self.dc[k]) * self.vol[0]);
            }
        }
    }
}
