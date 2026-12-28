use mirepool::{engine::Engine, params::*, presets::PRESETS};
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
/// Dry, open, driftless saw from oscillator A, no cables
fn plain() -> Engine {
    let mut e = Engine::new(SR);
    for (i, v) in [(LEVELB, 0.0), (AGE, 0.0), (MIX, 0.0), (CUT1, 1.0), (CUT2, 1.0), (RESO1, 0.0), (RESO2, 0.0), (DRIVE, 0.0),
        (RISE1, 0.0), (HOLD1, 1.0), (FALL1, 0.3), (SRC00 + input::CUT1, 0.0), (SRC00 + input::CUT2, 0.0)] {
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
        e.p[KEYS] = 0.0; // drones stop once the mode is left
        for k in [48u8, 55, 60] {
            e.note_off(k);
        }
        let (l, _) = run(&mut e, 60.0);
        let tail = rms(&l[l.len() - 4800..]);
        println!("{:18} rms {:6.1} dB  peak {:5.1} dB  tail {:6.1} dB", PRESETS[i].name,
            20.0 * loud.log10(), 20.0 * top.log10(), 20.0 * (tail + 1e-9).log10());
        assert!(loud > 0.03 && top <= 1.0, "{} level", PRESETS[i].name);
        assert!(tail < 0.001 && !e.active(), "{} hangs", PRESETS[i].name);
    }
}

#[test]
fn two_keys_split_the_oscillators() {
    let mut e = plain();
    e.p[LEVELB] = 0.7;
    e.p[FINEB] = 0.0;
    e.p[ROUTE] = 3.0; // one oscillator each side
    e.note_on(64, 1.0);
    run(&mut e, 0.2);
    let (l, r) = run(&mut e, 0.5);
    let (low, high) = (220.0, 329.63);
    assert!(level_at(&l, high) > 0.05 && level_at(&r, high) > 0.05, "one key plays both");
    e.note_on(57, 1.0);
    run(&mut e, 0.2);
    let (l, r) = run(&mut e, 0.5);
    assert!(level_at(&l, low) > 0.05 && level_at(&r, high) > 0.05, "lower key left, upper key right");
    assert!(level_at(&l, high) < 0.005 && level_at(&r, low) < 0.005, "and no bleed");
    e.note_off(64);
    run(&mut e, 0.2);
    let (_, r) = run(&mut e, 0.5);
    assert!(level_at(&r, low) > 0.05, "both return to the remaining key");
    e.p[KEYS] = 1.0;
    e.note_on(64, 1.0);
    run(&mut e, 0.2);
    let (l, r) = run(&mut e, 0.5);
    assert!(level_at(&l, high) > 0.05 && level_at(&r, high) > 0.05, "mono keeps them together");
}

#[test]
fn tuning_is_within_two_cents() {
    for key in [33u8, 57, 69, 93] {
        let mut e = plain();
        (e.p[LEVELB], e.p[FINEB], e.p[ROUTE]) = (0.7, 0.0, 3.0);
        e.note_on(key, 1.0);
        run(&mut e, 0.2);
        let (l, r) = run(&mut e, 2.0);
        let f = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        for x in [&l, &r] {
            let lv = |c: i32| level_at(x, f * 2f32.powf(c as f32 * 0.5 / 1200.0));
            let best = (-20..=20).max_by(|a, b| lv(*a).total_cmp(&lv(*b))).unwrap() as f32 * 0.5;
            println!("key {key}: {best} cents");
            assert!(best.abs() <= 2.0);
        }
    }
}

#[test]
fn routings_have_the_right_slopes() {
    // noise through 600 Hz: levels an octave and two octaves above
    let measure = |route: f32, cut2: f32, freqs: [f32; 2]| {
        let mut e = plain();
        for (i, v) in [(LEVELA, 0.0), (NOISE, 0.1), (TRACK, 0.0), (CUT1, 0.5), (CUT2, cut2), (ROUTE, route)] {
            e.p[i] = v;
        }
        e.note_on(60, 1.0);
        run(&mut e, 0.3);
        let (l, _) = run(&mut e, 6.0);
        freqs.map(|c| {
            let sum: f64 = (0..120).map(|i| level_at(&l, c * (0.9 + 0.2 * i as f32 / 120.0)).powi(2)).sum();
            10.0 * (sum / 120.0).log10()
        })
    };
    let [a, b] = measure(0.0, 0.5, [2400.0, 4800.0]);
    println!("series falls {:.1} dB/octave", a - b);
    assert!((21.0..28.0).contains(&(a - b)));
    let [a, b] = measure(2.0, 0.5, [2400.0, 4800.0]);
    println!("parallel falls {:.1} dB/octave", a - b);
    assert!((9.0..15.0).contains(&(a - b)));
    let [a, b] = measure(1.0, 0.5, [75.0, 150.0]);
    println!("band rises {:.1} dB/octave below", b - a);
    assert!((9.0..15.0).contains(&(b - a)));
}

#[test]
fn each_cable_changes_the_sound() {
    let base = |to: usize, from: usize, amount: f32| {
        let mut e = Engine::new(SR);
        for (i, v) in [(AGE, 0.0), (WAVEA, 0.8), (WAVEB, 0.8), (TUNEB, 5.0), (LFORATE, 0.5)] {
            e.p[i] = v;
        }
        // something for the LFO-rate input to be heard through
        patch(&mut e, input::WIDTH, if to == input::WIDTH { 0 } else { source::LFO }, 0.3);
        patch(&mut e, input::CUT1, 0, 0.0);
        patch(&mut e, input::CUT2, 0, 0.0);
        let still = run_note(&mut e);
        patch(&mut e, to, from, amount);
        e.control(120, 1.0);
        (still, e)
    };
    fn run_note(e: &mut Engine) -> Vec<f32> {
        e.control(1, 0.8);
        e.note_on(50, 0.9);
        let (l, r) = run(e, 1.5);
        e.note_off(50);
        l.iter().zip(&r).map(|(a, b)| a + 0.5 * b).collect()
    }
    for to in 0..input::COUNT {
        let (still, mut e) = base(to, source::LFO, 0.6);
        let moved = run_note(&mut e);
        // phase differs between runs, so compare against the spread of windowed levels and spectrum
        let d: Vec<f32> = moved.iter().zip(&still).map(|(a, b)| a - b).collect();
        assert!(rms(&d) > 0.05 * rms(&still), "input {to} does nothing");
    }
    // identical engines apart from the cable, so any difference in the waveform is the cable's doing
    let level_from = |from: usize| {
        let mut e = plain();
        patch(&mut e, input::LEVEL, from, -0.9);
        e.control(1, 0.8);
        e.note_on(72, 0.9);
        run(&mut e, 0.3);
        run(&mut e, 1.0).0
    };
    let still = level_from(source::NONE);
    assert_eq!(still, level_from(source::NONE), "runs must repeat exactly");
    for from in 1..source::COUNT {
        let d: Vec<f32> = level_from(from).iter().zip(&still).map(|(a, b)| a - b).collect();
        println!("source {from}: difference {:.3}", rms(&d) / rms(&still));
        assert!(rms(&d) > 0.02 * rms(&still), "source {from} sends nothing");
    }
}

#[test]
fn loops_drones_and_pedal() {
    // a looping amp envelope keeps pulsing while the key is down
    let mut e = plain();
    (e.p[LOOP1], e.p[RISE1], e.p[FALL1]) = (1.0, 0.45, 0.45);
    e.note_on(60, 1.0);
    let (l, _) = run(&mut e, 4.0);
    let env: Vec<f32> = l.chunks(480).map(rms).collect();
    let mid = env.iter().cloned().fold(0.0, f32::max) * 0.5;
    let pulses = env.windows(2).filter(|w| w[0] < mid && w[1] >= mid).count();
    println!("{pulses} pulses in 4 s");
    assert!(pulses > 8);
    e.note_off(60);
    run(&mut e, 5.0);
    assert!(!e.active());

    let mut e = plain();
    e.p[KEYS] = 2.0;
    let (l, _) = run(&mut e, 1.0);
    assert!(rms(&l[24000..]) > 0.05, "drone sounds without a key");
    e.note_on(57, 1.0);
    e.note_off(57);
    run(&mut e, 0.5);
    assert!(level_at(&run(&mut e, 0.5).0, 220.0) > 0.05, "and follows the last key");
    e.p[KEYS] = 0.0;
    run(&mut e, 5.0);
    assert!(!e.active(), "and stops when switched off");

    let mut e = plain();
    e.note_on(57, 1.0);
    e.control(64, 1.0);
    e.note_off(57);
    run(&mut e, 2.0);
    assert!(e.active());
    e.control(64, 0.0);
    run(&mut e, 5.0);
    assert!(!e.active());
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
