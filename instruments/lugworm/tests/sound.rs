use lugworm::{engine::Engine, params::*, presets::PRESETS};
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
/// Dry, open, driftless saw with no subs
fn plain() -> Engine {
    let mut e = Engine::new(SR);
    for (i, v) in [(SUB1, 0.0), (AGE, 0.0), (CUTOFF, 1.0), (RESO, 0.0), (ENVCUT, 0.0), (DRIVE, 0.0), (BLEND, 0.0), (GRIT, 0.0),
        (VELCUT, 0.0), (AMPATT, 0.0), (AMPREL, 0.3)] {
        e.p[i] = v;
    }
    e
}
fn patch(e: &mut Engine, to: usize, from: usize, amount: f32) {
    e.p[SRC00 + to] = from as f32;
    e.p[AMT00 + to] = amount;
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
fn presets_are_audible_bounded_and_decay() {
    for i in 0..PRESETS.len() {
        let mut e = load(i);
        let (mut loud, mut top) = (0.0f32, 0.0f32);
        for k in [28u8, 35, 40] {
            e.note_on(k, 0.8);
            let (l, r) = run(&mut e, 1.5);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()));
            loud = loud.max(rms(&l)).max(rms(&r));
            top = top.max(peak(&l)).max(peak(&r));
        }
        e.p[HOLDING] = 0.0; // latched notes stop once the mode is left
        for k in [28u8, 35, 40] {
            e.note_off(k);
        }
        let (l, _) = run(&mut e, 20.0);
        let tail = rms(&l[l.len() - 4800..]);
        println!("{:18} rms {:6.1} dB  peak {:5.1} dB  tail {:6.1} dB", PRESETS[i].name,
            20.0 * loud.log10(), 20.0 * top.log10(), 20.0 * (tail + 1e-9).log10());
        assert!(loud > 0.03 && top <= 1.0, "{} level", PRESETS[i].name);
        assert!(tail < 0.001 && !e.active(), "{} hangs", PRESETS[i].name);
    }
}

#[test]
fn tuning_is_within_two_cents() {
    for key in [24u8, 33, 45, 69] {
        let mut e = plain();
        e.note_on(key, 1.0);
        run(&mut e, 0.2);
        let (l, _) = run(&mut e, 2.0);
        let f = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let lv = |c: i32| level_at(&l, f * 2f32.powf(c as f32 * 0.5 / 1200.0));
        let best = (-20..=20).max_by(|a, b| lv(*a).total_cmp(&lv(*b))).unwrap() as f32 * 0.5;
        println!("key {key}: {best} cents");
        assert!(best.abs() <= 2.0);
    }
}

#[test]
fn subs_sit_one_and_two_octaves_down() {
    let mut e = plain();
    (e.p[LEVEL], e.p[SUB1], e.p[SUB2]) = (0.0, 0.7, 0.0);
    e.note_on(57, 1.0);
    run(&mut e, 0.2);
    let l = run(&mut e, 1.0).0;
    assert!(level_at(&l, 110.0) > 0.1 && level_at(&l, 220.0) < 0.01 && level_at(&l, 55.0) < 0.01);
    (e.p[SUB1], e.p[SUB2]) = (0.0, 0.7);
    run(&mut e, 0.2);
    let l = run(&mut e, 1.0).0;
    assert!(level_at(&l, 55.0) > 0.1 && level_at(&l, 110.0) < 0.01);
}

/// Noise through the filter: average level around some frequencies
fn noise_levels(e: &mut Engine, freqs: &[f32]) -> Vec<f64> {
    e.note_on(60, 1.0);
    run(e, 0.3);
    let (l, _) = run(e, 5.0);
    freqs.iter().map(|c| {
        let sum: f64 = (0..100).map(|i| level_at(&l, c * (0.9 + 0.2 * i as f32 / 100.0)).powi(2)).sum();
        10.0 * (sum / 100.0).log10()
    }).collect()
}

#[test]
fn filter_falls_eighteen_decibels_an_octave() {
    let mut e = plain();
    for (i, v) in [(LEVEL, 0.0), (NOISE, 0.2), (TRACK, 0.0), (CUTOFF, 0.5)] {
        e.p[i] = v;
    }
    let v = noise_levels(&mut e, &[2300.0, 4600.0, 9200.0]);
    println!("falls {:.1}, then {:.1} dB per octave", v[0] - v[1], v[1] - v[2]);
    assert!((15.5..20.5).contains(&(v[1] - v[2])));
}

#[test]
fn full_resonance_whistles_and_stays_bounded() {
    let mut e = plain();
    for (i, v) in [(LEVEL, 0.0), (NOISE, 0.001), (CUTOFF, 0.55), (RESO, 1.0)] {
        e.p[i] = v;
    }
    e.note_on(36, 1.0);
    run(&mut e, 0.5);
    let l = run(&mut e, 1.0).0;
    println!("whistle {:.2} rms, {:.2} peak", rms(&l), peak(&l));
    assert!(rms(&l) > 0.1 && peak(&l) < 1.0);
}

#[test]
fn grit_adds_harmonics_without_a_level_jump() {
    let play = |grit: f32| {
        let mut e = plain();
        // the sub alone through a closed filter is close to a sine
        for (i, v) in [(LEVEL, 0.0), (SUB1, 0.8), (CUTOFF, 0.2), (TRACK, 0.0), (BLEND, 1.0), (GRITTONE, 1.0), (GRIT, grit)] {
            e.p[i] = v;
        }
        e.note_on(48, 1.0);
        run(&mut e, 0.3);
        let l = run(&mut e, 1.0).0;
        (rms(&l), level_at(&l, 65.406 * 5.0) / level_at(&l, 65.406), l.iter().sum::<f32>() / l.len() as f32)
    };
    let (clean, dirty) = (play(0.0), play(0.8));
    println!("fifth harmonic {:.4} to {:.4}, level {:.2} to {:.2}, offset {:.4}", clean.1, dirty.1, clean.0, dirty.0, dirty.2);
    assert!(dirty.1 > 3.0 * clean.1 && dirty.0 < 4.0 * clean.0 && dirty.2.abs() < 0.01);
}

#[test]
fn legato_latch_and_pedal() {
    // legato leaves the envelope falling; retrigger restarts it
    let second = |mode: f32| {
        let mut e = plain();
        (e.p[TRIGGER], e.p[SUSTAIN], e.p[DECAY], e.p[ATTACK]) = (mode, 0.0, 0.55, 0.0);
        e.note_on(36, 1.0);
        run(&mut e, 1.0);
        e.note_on(43, 1.0);
        run(&mut e, 0.01);
        e.lamps()[0]
    };
    assert!(second(1.0) < 0.05 && second(0.0) > 0.5);

    let mut e = plain();
    e.p[HOLDING] = 1.0;
    e.note_on(57, 1.0);
    e.note_off(57);
    run(&mut e, 2.0);
    assert!(level_at(&run(&mut e, 0.5).0, 220.0) > 0.05, "latch holds the note");
    e.p[HOLDING] = 0.0;
    run(&mut e, 2.0);
    assert!(!e.active(), "and lets go when switched off");

    e.note_on(57, 1.0);
    e.control(64, 1.0);
    e.note_off(57);
    run(&mut e, 1.0);
    assert!(e.active());
    e.control(64, 0.0);
    run(&mut e, 2.0);
    assert!(!e.active());

    // letting go of the newer of two keys returns to the older
    e.note_on(45, 1.0);
    e.note_on(57, 1.0);
    e.note_off(57);
    run(&mut e, 0.2);
    assert!(level_at(&run(&mut e, 0.5).0, 110.0) > 0.05);
}

/// Plays the same note with one thing changed; engines repeat exactly, so any difference is that change.
fn difference(setup: impl Fn(&mut Engine), change: impl Fn(&mut Engine)) -> f32 {
    let play = |changed: bool| {
        let mut e = plain();
        setup(&mut e);
        if changed {
            change(&mut e);
        }
        e.control(1, 0.8);
        e.note_on(52, 0.9);
        run(&mut e, 0.1);
        run(&mut e, 1.2).0
    };
    let still = play(false);
    assert_eq!(still, play(false), "runs must repeat exactly");
    let d: Vec<f32> = play(true).iter().zip(&still).map(|(a, b)| a - b).collect();
    rms(&d) / rms(&still)
}
#[test]
fn each_cable_changes_the_sound() {
    for to in 0..input::COUNT {
        let d = difference(|e| {
            for (i, v) in [(SUB1, 0.4), (WAVE, 0.4), (CUTOFF, 0.4), (RESO, 0.3), (ENVCUT, 0.3), (BLEND, 0.8), (LFOCUT, 0.2)] {
                e.p[i] = v;
            }
        }, |e| patch(e, to, source::WHEEL, 0.5));
        println!("input {to}: difference {d:.3}");
        assert!(d > 0.02, "input {to} does nothing");
    }
    for from in 1..source::COUNT {
        let d = difference(|_| {}, |e| patch(e, input::LEVEL, from, -0.9));
        println!("source {from}: difference {d:.3}");
        assert!(d > 0.02, "source {from} sends nothing");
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
            e.render(&mut l, &mut r);
            assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() <= 1.0), "sr {sr} block {i}");
        }
    }
}

#[test]
fn cpu_leaves_headroom() {
    let mut e = load(PRESETS.len() - 1);
    e.note_on(48, 1.0);
    let t = std::time::Instant::now();
    run(&mut e, 10.0);
    let load = t.elapsed().as_secs_f32() / 10.0;
    println!("busiest patch: {:.1}% of one core", load * 100.0);
    assert!(load < 0.5);
}
