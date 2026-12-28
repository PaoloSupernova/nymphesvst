use pipistrelle::{engine::Engine, params::*, presets::PRESETS};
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
/// Dry, open, driftless saw from oscillator A
fn plain() -> Engine {
    let mut e = Engine::new(SR);
    for (i, v) in [(LEVELB, 0.0), (LEVELC, 0.0), (FINEB, 0.0), (AGE, 0.0), (CUTOFF, 1.0), (RESO, 0.0), (ENVCUT, 0.0), (DRIVE, 0.0),
        (ECHOMIX, 0.0), (AMPATT, 0.0), (AMPSUS, 1.0), (AMPREL, 0.3)] {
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
        for k in [48u8, 55, 60] {
            e.note_on(k, 0.8);
            let (l, r) = run(&mut e, 1.5);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()));
            loud = loud.max(rms(&l)).max(rms(&r));
            top = top.max(peak(&l)).max(peak(&r));
        }
        for k in [48u8, 55, 60] {
            e.note_off(k);
        }
        let (l, _) = run(&mut e, 45.0);
        let tail = rms(&l[l.len() - 4800..]);
        println!("{:18} rms {:6.1} dB  peak {:5.1} dB  tail {:6.1} dB", PRESETS[i].name,
            20.0 * loud.log10(), 20.0 * top.log10(), 20.0 * (tail + 1e-9).log10());
        assert!(loud > 0.03 && top <= 1.0, "{} level", PRESETS[i].name);
        assert!(tail < 0.001 && !e.active(), "{} hangs", PRESETS[i].name);
    }
}

#[test]
fn tuning_is_within_two_cents() {
    for key in [33u8, 57, 69, 93] {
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
fn two_keys_split_the_oscillators() {
    // only one oscillator is heard at a time; keys are A3 and E4
    let hear = |osc: usize, follow: f32, mono: f32| {
        let mut e = plain();
        (e.p[LEVELA], e.p[TUNEC], e.p[FOLLOW], e.p[KEYMODE]) = (0.0, 0.0, follow, mono);
        e.p[LEVELA + osc] = 0.7;
        e.p[WAVEC] = 0.5;
        e.note_on(64, 1.0);
        e.note_on(57, 1.0);
        run(&mut e, 0.2);
        let l = run(&mut e, 0.5).0;
        [220.0, 329.63, 261.63].map(|f| level_at(&l, f) > 0.05)
    };
    let (low, high, fixed) = ([true, false, false], [false, true, false], [false, false, true]);
    assert_eq!((hear(0, 0.0, 0.0), hear(1, 0.0, 0.0)), (low, high));
    assert_eq!((hear(2, 0.0, 0.0), hear(2, 1.0, 0.0), hear(2, 2.0, 0.0)), (low, high, fixed));
    assert_eq!((hear(0, 0.0, 1.0), hear(1, 0.0, 1.0)), (low, low), "mono keeps them together");
}

#[test]
fn rings_make_sums_and_differences() {
    for (ring, tunes) in [(RINGAB, [7.0, 0.0]), (RINGCA, [0.0, 7.0]), (RINGBC, [7.0, 0.0])] {
        let mut e = plain();
        for (i, v) in [(LEVELA, 0.0), (WAVEA, 0.0), (WAVEB, 0.0), (WAVEC, 0.0), (TUNEB, tunes[0]), (TUNEC, tunes[1]), (ring, 1.0)] {
            e.p[i] = v;
        }
        e.note_on(69, 1.0);
        run(&mut e, 0.2);
        let l = run(&mut e, 1.0).0;
        let (a, b) = (440.0, 440.0 * 2f32.powf(7.0 / 12.0));
        let v = [b - a, b + a, a, b].map(|f| level_at(&l, f));
        println!("difference {:.3}, sum {:.3}, carriers {:.4} {:.4}", v[0], v[1], v[2], v[3]);
        assert!(v[0] > 0.05 && v[1] > 0.05 && v[2] < 0.01 && v[3] < 0.01);
    }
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
fn filter_moves_from_low_pass_to_high_pass() {
    let measure = |mode: f32| {
        let mut e = plain();
        for (i, v) in [(LEVELA, 0.0), (NOISE, 0.2), (TRACK, 0.0), (CUTOFF, 0.5), (MODE, mode)] {
            e.p[i] = v;
        }
        noise_levels(&mut e, &[75.0, 150.0, 600.0, 2400.0, 4800.0])
    };
    let (low, band, high) = (measure(0.0), measure(0.5), measure(1.0));
    println!("low-pass falls {:.1}, high-pass rises {:.1}, band {:.1} and {:.1} dB per octave",
        low[3] - low[4], high[1] - high[0], band[1] - band[0], band[3] - band[4]);
    assert!((9.5..14.5).contains(&(low[3] - low[4])) && (9.5..14.5).contains(&(high[1] - high[0])));
    assert!((4.0..8.0).contains(&(band[1] - band[0])) && (4.0..8.0).contains(&(band[3] - band[4])));
}

#[test]
fn echo_lands_on_the_beat() {
    let mut e = plain();
    for (i, v) in [(AMPDEC, 0.1), (AMPSUS, 0.0), (ECHOMIX, 1.0), (WEAR, 0.0), (SYNC, 4.0), (REPEATS, 0.6)] {
        e.p[i] = v;
    }
    e.bpm = 100.0; // a quarter note is 0.6 s
    run(&mut e, 0.3); // let the mix and echo time settle
    e.note_on(69, 1.0);
    run(&mut e, 0.01); // 480 samples
    e.note_off(69);
    let (l, r) = run(&mut e, 2.0);
    let first = |x: &[f32], from: usize| from + 480 + x[from..].iter().position(|v| v.abs() > 0.02).unwrap();
    let (a, b) = (first(&l, 0), first(&r, 0));
    println!("echoes at {a} and {b} samples");
    assert!((28800..28900).contains(&a) && (57600..57750).contains(&b));

    // worn tape still dies away at full repeats of a quiet setting
    e.p[WEAR] = 1.0;
    e.p[REPEATS] = 0.7;
    run(&mut e, 20.0);
    assert!(rms(&run(&mut e, 1.0).0) < 0.001);
}

#[test]
fn loops_and_pedal() {
    let mut e = plain();
    (e.p[LOOPA], e.p[AMPATT], e.p[AMPDEC], e.p[AMPSUS]) = (1.0, 0.4, 0.45, 0.0);
    e.note_on(60, 1.0);
    let env: Vec<f32> = run(&mut e, 4.0).0.chunks(480).map(rms).collect();
    let mid = env.iter().cloned().fold(0.0, f32::max) * 0.5;
    let pulses = env.windows(2).filter(|w| w[0] < mid && w[1] >= mid).count();
    println!("{pulses} pulses in 4 s");
    assert!(pulses > 8);
    e.note_off(60);
    run(&mut e, 2.0);
    assert!(!e.active());

    e.p[LOOPA] = 0.0;
    e.p[AMPSUS] = 1.0;
    e.note_on(57, 1.0);
    e.control(64, 1.0);
    e.note_off(57);
    run(&mut e, 1.0);
    assert!(e.active());
    e.control(64, 0.0);
    run(&mut e, 2.0);
    assert!(!e.active());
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
            for (i, v) in [(WAVEA, 0.9), (LEVELB, 0.5), (LEVELC, 0.5), (RINGAB, 0.3), (CUTOFF, 0.5), (RESO, 0.3), (ECHOTIME, 0.35), (ECHOMIX, 0.4)] {
                e.p[i] = v;
            }
            patch(e, input::WIDTH, source::LFO1, 0.2); // so the LFO's speed can be heard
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
            e.bpm = 120.0 + 100.0 * rng.next();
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
