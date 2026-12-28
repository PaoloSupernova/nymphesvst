use duskmoth::{engine::Engine, params::*, presets::PRESETS};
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
/// Dry, open, driftless saw
fn plain() -> Engine {
    let mut e = Engine::new(SR);
    for (i, v) in [(SUB, 0.0), (AGE, 0.0), (MIX, 0.0), (ENVAMT, 0.0), (CUTOFF, 1.0), (RESO, 0.0), (DRIVE, 0.0), (S2, 1.0), (A2, 0.0), (SPREAD, 0.0)] {
        e.p[i] = v;
    }
    e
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
        for &(i, v) in p.values {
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
fn tuning_is_within_two_cents() {
    for key in [33u8, 57, 69, 93] {
        let mut e = plain();
        e.note_on(key, 1.0);
        run(&mut e, 0.2);
        let (l, _) = run(&mut e, 2.0);
        let f = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let best = (-40..=40).map(|c| c as f32 * 0.5)
            .max_by(|a, b| {
                let lv = |c: f32| level_at(&l, f * 2f32.powf(c / 1200.0));
                lv(*a).total_cmp(&lv(*b))
            }).unwrap();
        println!("key {key}: {best} cents");
        assert!(best.abs() <= 2.0, "key {key} off by {best} cents");
    }
}

#[test]
fn aliases_stay_low() {
    // A7 is exactly 3520 Hz, so at 48 kHz each folded harmonic lands on a multiple of 320 Hz
    for wave in [0.0, 0.5, 1.0] {
        let mut e = plain();
        e.p[WAVE] = wave;
        e.note_on(105, 1.0);
        run(&mut e, 0.2);
        let (l, _) = run(&mut e, 0.5);
        let main = level_at(&l, 3520.0);
        let worst = (1..56).filter(|n| n % 11 != 0) // up to 17.6 kHz
            .map(|n| level_at(&l, 320.0 * n as f32)).fold(0.0, f64::max);
        let db = 20.0 * (worst / main).log10();
        println!("wave {wave}: worst non-harmonic {db:.1} dB");
        assert!(db < -50.0, "wave {wave}: alias at {db:.1} dB");
    }
}

#[test]
fn ladder_falls_24_db_per_octave_and_sings() {
    let mut e = plain();
    e.p[OSC] = 0.0;
    e.p[NOISE] = 0.05;
    e.p[TRACK] = 0.0;
    e.p[VELCUT] = 0.0;
    e.p[CUTOFF] = 0.5; // 600 Hz
    e.note_on(60, 1.0);
    run(&mut e, 0.3);
    let (l, _) = run(&mut e, 8.0);
    let band = |c: f32| {
        let parts = 160;
        let sum: f64 = (0..parts).map(|i| level_at(&l, c * (0.9 + 0.2 * i as f32 / parts as f32)).powi(2)).sum();
        10.0 * (sum / parts as f64).log10()
    };
    let slope = band(4800.0) - band(2400.0);
    println!("slope {slope:.1} dB/octave");
    assert!((-28.0..-20.0).contains(&slope), "{slope}");

    e.p[RESO] = 1.0;
    e.p[NOISE] = 0.001;
    run(&mut e, 1.0);
    let (l, _) = run(&mut e, 0.5);
    let hz = l.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32 / 0.5;
    println!("self-oscillates at {hz} Hz, peak {}", peak(&l));
    assert!(peak(&l) > 0.02 && (hz - 600.0).abs() < 40.0);
}

#[test]
fn presets_are_audible_bounded_and_decay() {
    for i in 0..PRESETS.len() {
        let mut e = load(i);
        let mut loud: f32 = 0.0;
        let mut top: f32 = 0.0;
        for k in [48u8, 55, 60, 64] {
            e.note_on(k, 0.8);
            let (l, r) = run(&mut e, 0.5);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()));
            loud = loud.max(rms(&l)).max(rms(&r));
            top = top.max(peak(&l)).max(peak(&r));
        }
        let (l, _) = run(&mut e, 2.0);
        top = top.max(peak(&l));
        loud = loud.max(rms(&l));
        for k in [48u8, 55, 60, 64] {
            e.note_off(k);
        }
        let (l, _) = run(&mut e, 30.0);
        let tail = rms(&l[l.len() - 4800..]);
        println!("{:18} rms {:6.1} dB  peak {:5.1} dB  tail {:6.1} dB", PRESETS[i].name,
            20.0 * loud.log10(), 20.0 * top.log10(), 20.0 * (tail + 1e-9).log10());
        assert!(loud > 0.02 && top < 1.0, "{} level", PRESETS[i].name);
        assert!(tail < 0.001 && e.active() == 0, "{} hangs", PRESETS[i].name);
    }
}

#[test]
fn voices_steal_hold_and_fall_back() {
    let mut e = plain();
    for k in 40..52 {
        e.note_on(k, 1.0);
        run(&mut e, 0.01);
    }
    assert_eq!(e.active(), 6);
    e.control(64, 1.0);
    for k in 40..52 {
        e.note_off(k);
    }
    run(&mut e, 1.0);
    assert_eq!(e.active(), 6, "pedal holds");
    e.control(64, 0.0);
    run(&mut e, 30.0);
    assert_eq!(e.active(), 0, "pedal releases");

    let mut e = plain();
    e.p[MODE] = 5.0;
    e.note_on(57, 1.0);
    e.note_on(69, 1.0);
    run(&mut e, 0.3);
    assert_eq!(e.active(), 1);
    e.note_off(69);
    run(&mut e, 0.3);
    let (l, _) = run(&mut e, 0.5);
    assert!(level_at(&l, 220.0) > 0.05, "returns to the held key");
    e.note_off(57);
    run(&mut e, 20.0);
    assert_eq!(e.active(), 0);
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
    let mut e = Engine::new(SR);
    for k in 0..6 {
        e.note_on(48 + 3 * k, 1.0);
    }
    let t = std::time::Instant::now();
    run(&mut e, 10.0);
    let load = t.elapsed().as_secs_f32() / 10.0;
    println!("six voices: {:.1}% of one core", load * 100.0);
    assert!(load < 0.5);
}
