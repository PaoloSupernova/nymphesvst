use toktokkie::{engine::{hit, Engine}, params::*, presets::PRESETS};
use shared::bank::{preset_value, Kind};

const SR: f32 = 48000.0;

fn run(e: &mut Engine, seconds: f32) -> (Vec<f32>, Vec<f32>) {
    let n = (SR * seconds) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.render(l, r);
    }
    (l, r)
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |a, v| a.max(v.abs()))
}
/// Hann-windowed level at one frequency
fn level_at(x: &[f32], hz: f32) -> f64 {
    let (mut re, mut im, n) = (0.0f64, 0.0f64, x.len() as f64);
    for (i, v) in x.iter().enumerate() {
        let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
        let a = std::f64::consts::TAU * hz as f64 * i as f64 / SR as f64;
        re += *v as f64 * w * a.cos();
        im += *v as f64 * w * a.sin();
    }
    4.0 * (re * re + im * im).sqrt() / n
}
/// Voice 1 alone: a plain sine, stopped patterns, no extras
fn plain() -> Engine {
    let mut e = Engine::new(SR);
    for i in [RUN, ACLICK, ABEND, AMORPH, ANOISE, ADRIVE, AVEL, BLEVEL, GLUE, ROOM] {
        e.p[i] = 0.0;
    }
    e.p[ATIMBRE] = 0.6;
    e
}
fn tune(hz: f32) -> f32 {
    (hz / TUNE.0).ln() / TUNE.1.ln()
}
/// Times, in samples, at which voice `i` is struck; pattern 2 when `i` is 1
fn strikes(e: &mut Engine, i: usize, seconds: f32, host: Option<f64>) -> Vec<usize> {
    let (mut l, mut r) = ([0.0; 16], [0.0; 16]);
    let (mut out, mut before) = (Vec::new(), e.lamps()[1 + 2 * i]);
    for b in 0..(SR * seconds) as usize / 16 {
        if let Some(start) = host {
            if b % 32 == 0 {
                e.transport(true, start + b as f64 * 16.0 / SR as f64 * e.bpm as f64 / 60.0);
            }
        }
        e.render(&mut l, &mut r);
        let bend = e.lamps()[1 + 2 * i];
        if bend > before {
            out.push(b * 16);
        }
        before = bend;
    }
    out
}
fn load(i: usize) -> Engine {
    let mut e = Engine::new(SR);
    for k in 0..COUNT {
        e.p[k] = preset_value(&PARAMS, &PRESETS[i], k);
    }
    e
}

#[test]
fn table_is_sane() {
    for (i, d) in PARAMS.iter().enumerate() {
        assert!(PARAMS[..i].iter().all(|o| o.id != d.id && o.name != d.name), "duplicate {}", d.id);
    }
    for p in PRESETS {
        for i in 0..COUNT {
            let v = preset_value(&PARAMS, p, i);
            let (lo, hi) = match PARAMS[i].kind {
                Kind::Pct | Kind::Exp(..) => (0.0, 1.0),
                Kind::BiPct => (-1.0, 1.0),
                Kind::Int(a, b) => (a as f32, b as f32),
                Kind::Choice(c) => (0.0, c.len() as f32 - 1.0),
            };
            assert!((lo..=hi).contains(&v), "{}: {} = {v}", p.name, PARAMS[i].id);
        }
    }
}

#[test]
fn tuning_and_key_tracking() {
    for (morph, hz) in [(0.0, 55.0f32), (0.0, 440.0), (0.25, 110.0), (0.25, 880.0)] {
        for octave in [0u8, 12] {
            let mut e = plain();
            for (i, v) in [(AMORPH, morph), (ATUNE, tune(hz)), (ADRONE, 1.0), (KEYS, 1.0)] {
                e.p[i] = v;
            }
            e.note_on(36 + octave, 1.0);
            run(&mut e, 0.5);
            let l = run(&mut e, 2.0).0;
            let f = hz * if octave > 0 { 2.0 } else { 1.0 };
            let at = |c: f32| level_at(&l, f * 2f32.powf(c / 1200.0));
            let best = (-20..=20).map(|c| c as f32).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap();
            println!("morph {morph} {f} Hz: {best} cents, level {:.2}", at(best));
            assert!(best.abs() <= 2.0 && at(best) > 0.05);
        }
    }
}

#[test]
fn hits_are_spread_evenly() {
    for len in 2..=16 {
        for hits in 0..=16 {
            for shift in 0..16 {
                let on: Vec<usize> = (0..len).filter(|s| hit(*s, len, hits, shift)).collect();
                assert_eq!(on.len(), hits.min(len));
                assert!(hits == 0 || hit(shift % len, len, hits, shift));
                let gaps: Vec<usize> = (0..on.len()).map(|k| (on[(k + 1) % on.len()] + len - on[k] - 1) % len + 1).collect();
                assert!(gaps.iter().max().unwrap_or(&1) - gaps.iter().min().unwrap_or(&1) <= 1);
            }
        }
    }
}

#[test]
fn patterns_lock_to_the_host() {
    for (bpm, start) in [(120.0f32, 0.0f64), (97.0, 0.0), (133.0, 64.0), (120.0, 6.1)] {
        let mut e = Engine::new(SR);
        e.bpm = bpm;
        for (i, v) in [(RUN, 1.0), (ALEN, 3.0), (AHITS, 1.0), (ASHIFT, 0.0), (BLEN, 5.0), (BHITS, 1.0), (BSHIFT, 1.0), (BDIV, 1.0)] {
            e.p[i] = v;
        }
        let mut again = Engine::new(SR);
        (again.p, again.bpm) = (e.p, bpm);
        for (v, e, len, shift, step) in [(0usize, &mut e, 3i64, 0i64, 0.25f64), (1, &mut again, 5, 1, 0.5)] {
            let got = strikes(e, v, 12.0, Some(start));
            let per_beat = SR as f64 * 60.0 / bpm as f64;
            let first = (start / step).ceil() as i64;
            let want: Vec<f64> = (first..).filter(|s| s.rem_euclid(len) == shift).map(|s| (s as f64 * step - start) * per_beat)
                .take_while(|t| *t < 12.0 * SR as f64 - 32.0).collect();
            assert_eq!(got.len(), want.len(), "voice {v} at {bpm} from {start}");
            let worst = got.iter().zip(&want).map(|(a, b)| (*a as f64 - b).abs()).fold(0.0, f64::max);
            println!("voice {} at {bpm} bpm from beat {start}: {} strikes, worst {:.2} ms", v + 1, got.len(), worst / 48.0);
            assert!(worst < 48.0);
        }
    }
}

#[test]
fn stopping_and_looping_the_host() {
    let mut e = plain();
    for (i, v) in [(RUN, 1.0), (ALEN, 4.0), (AHITS, 1.0)] {
        e.p[i] = v;
    }
    assert!(strikes(&mut e, 0, 2.0, None).is_empty(), "silent until the host plays");
    assert!(!strikes(&mut e, 0, 2.0, Some(0.0)).is_empty());
    // the host loops back to the top: the first step sounds straight away
    assert_eq!(strikes(&mut e, 0, 0.1, Some(0.0)), [0]);
    e.transport(false, 0.0);
    assert!(strikes(&mut e, 0, 1.0, None).is_empty() && e.current_step(0).is_none());
    e.p[RUN] = 2.0;
    assert_eq!(strikes(&mut e, 0, 2.05, None).len(), 5, "runs alone, four sixteenths apart");
}

#[test]
fn decay_bend_drone_and_attack() {
    let mut e = plain();
    e.p[ADECAY] = (1f32 / DECAY.0).ln() / DECAY.1.ln();
    e.note_on(36, 1.0);
    let l = run(&mut e, 1.5).0;
    let db = 20.0 * (rms(&l[43200..52800]) / rms(&l[1000..5800])).log10();
    println!("a one second decay is {db:.0} dB down after a second");
    assert!((-62.0..-46.0).contains(&db));

    let mut e = plain();
    (e.p[ABEND], e.p[ATUNE]) = (0.9, tune(60.0));
    e.note_on(36, 1.0);
    let l = run(&mut e, 0.5).0;
    let crossings = |x: &[f32]| x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
    assert!(crossings(&l[..4800]) > crossings(&l[14400..19200]) + 3, "pitch falls");

    let peak_at = |soft: f32| {
        let mut e = plain();
        (e.p[AATTACK], e.p[ATUNE], e.p[ADECAY]) = (soft, tune(400.0), 0.9);
        e.note_on(36, 1.0);
        let l = run(&mut e, 0.2).0;
        let top = peak(&l);
        l.iter().position(|v| v.abs() > 0.8 * top).unwrap()
    };
    println!("attack: {} and {} samples", peak_at(0.0), peak_at(1.0));
    assert!(peak_at(0.0) < 150 && peak_at(1.0) > 900);

    let mut e = plain();
    e.p[ADRONE] = 1.0;
    run(&mut e, 5.0);
    assert!(rms(&run(&mut e, 1.0).0) > 0.05, "a drone needs no key");
    e.p[ADRONE] = 0.0;
    run(&mut e, 1.0);
    assert!(rms(&run(&mut e, 1.0).0) < 1e-4);
}

#[test]
fn each_cable_changes_the_sound() {
    let render = |to: usize, from: usize, amount: f32| {
        let mut e = Engine::new(SR);
        for (i, v) in [(RUN, 2.0), (AMORPH, 0.4), (BNOISE, 0.2), (ANOISE, 0.1), (LFOSYNC, 5.0), (SRC01, 7.0), (AMT01, 0.1)] {
            e.p[i] = v;
        }
        if from > 0 {
            e.p[SRC00 + to] = from as f32;
            e.p[AMT00 + to] = amount;
        }
        e.control(1, 0.8);
        run(&mut e, 3.0).0
    };
    let base = render(0, 0, 0.0);
    let differs = |x: Vec<f32>| rms(&x.iter().zip(&base).map(|(a, b)| a - b).collect::<Vec<_>>()) / rms(&base);
    for to in 0..input::COUNT {
        let d = differs(render(to, source::SQUARE, 0.7));
        println!("input {to}: {d:.2}");
        assert!(d > 0.05, "input {to} does nothing");
    }
    for from in 1..source::COUNT {
        let d = differs(render(input::TIMBRE, from, 0.6));
        println!("source {from}: {d:.2}");
        assert!(d > 0.03, "source {from} sends nothing");
    }
}

#[test]
fn presets_are_audible_and_bounded() {
    for i in 0..PRESETS.len() {
        let mut e = load(i);
        e.p[RUN] = if e.p[RUN] > 0.0 { 2.0 } else { 0.0 };
        let (mut loud, mut top) = (0.0f32, 0.0f32);
        for k in 0..8 {
            if e.p[RUN] == 0.0 {
                e.note_on([36, 60][k % 2], 0.9);
            }
            let (l, r) = run(&mut e, 0.5);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()));
            loud = loud.max(rms(&l)).max(rms(&r));
            top = top.max(peak(&l)).max(peak(&r));
        }
        let drones = e.p[ADRONE] + e.p[BDRONE] > 0.0;
        e.p[RUN] = 0.0;
        e.p[SRC05] = 0.0;
        e.p[SRC11] = 0.0;
        run(&mut e, 12.0);
        let tail = rms(&run(&mut e, 0.5).0);
        println!("{:18} rms {:6.1} dB  peak {:5.1} dB  tail {:6.1} dB", PRESETS[i].name, 20.0 * loud.log10(), 20.0 * top.log10(), 20.0 * (tail + 1e-9).log10());
        assert!(loud > 0.04 && top > 0.25 && top <= 1.0, "{} level", PRESETS[i].name);
        assert!(drones || tail < 0.001, "{} hangs", PRESETS[i].name);
    }
}

#[test]
fn survives_wild_automation_at_every_rate() {
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        let mut e = Engine::new(sr);
        let mut rng = shared::dsp::Rng(99);
        let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
        for i in 0..6000 {
            for (k, d) in PARAMS.iter().enumerate() {
                if rng.next() > 0.8 {
                    let u = 0.5 + 0.5 * rng.next();
                    e.p[k] = match d.kind {
                        Kind::BiPct => 2.0 * u - 1.0,
                        Kind::Int(a, b) => (a as f32 + u * (b - a) as f32).round(),
                        Kind::Choice(c) => (u * (c.len() - 1) as f32).round(),
                        _ => u,
                    };
                }
            }
            let key = (64.0 + 63.0 * rng.next()) as u8;
            if i % 3 == 0 { e.note_on(key, 0.5 + 0.5 * rng.next()) } else { e.note_off(key) }
            e.bend(rng.next());
            e.bpm = 120.0 + 100.0 * rng.next();
            e.transport(rng.next() > -0.5, 50.0 + 50.0 * rng.next() as f64);
            e.control(1, rng.next().abs());
            e.render(&mut l, &mut r);
            assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() <= 1.0), "sr {sr} block {i}");
        }
    }
}

#[test]
fn cpu_leaves_headroom() {
    let mut e = load(7);
    e.p[RUN] = 2.0;
    let t = std::time::Instant::now();
    run(&mut e, 10.0);
    let load = t.elapsed().as_secs_f32() / 10.0;
    println!("busiest patch: {:.1}% of one core", load * 100.0);
    assert!(load < 0.5);
}
