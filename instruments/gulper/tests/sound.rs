use gulper::{engine::Engine, params::*, presets::PRESETS};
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
/// Dry, open, driftless saw from oscillator 1
fn plain() -> Engine {
    let mut e = Engine::new(SR);
    for (i, v) in [(SUB, 0.0), (AGE, 0.0), (REVMIX, 0.0), (OSCMIX, 0.0), (ENVAMT, 0.0), (CUTOFF, 1.0), (RESO, 0.0), (DRIVE, 0.0), (S1, 1.0), (A1, 0.0), (VELCUT, 0.0)] {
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
fn presets_are_audible_bounded_and_decay() {
    for i in 0..PRESETS.len() {
        let mut e = load(i);
        let (mut loud, mut top) = (0.0f32, 0.0f32);
        for k in [48u8, 55, 60] {
            e.note_on(k, 0.8);
            let (l, r) = run(&mut e, 1.0);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()));
            loud = loud.max(rms(&l)).max(rms(&r));
            top = top.max(peak(&l)).max(peak(&r));
        }
        for k in [48u8, 55, 60] {
            e.note_off(k);
        }
        let (l, _) = run(&mut e, 40.0);
        let tail = rms(&l[l.len() - 4800..]);
        println!("{:18} rms {:6.1} dB  peak {:5.1} dB  tail {:6.1} dB", PRESETS[i].name,
            20.0 * loud.log10(), 20.0 * top.log10(), 20.0 * (tail + 1e-9).log10());
        assert!(loud > 0.03 && top <= 1.0, "{} level", PRESETS[i].name);
        assert!(tail < 0.001 && !e.active(), "{} hangs", PRESETS[i].name);
    }
}

#[test]
fn sequencer_keeps_time() {
    for (bpm, swing) in [(120.0, 0.0), (97.0, 0.0), (120.0, 0.5)] {
        let mut e = plain();
        e.p[SEQ] = 1.0;
        e.p[SWING] = swing;
        e.p[SEQLEN] = 7.0;
        e.bpm = bpm;
        e.note_on(48, 1.0);
        let step = 60.0 / bpm / 4.0;
        let (mut seen, mut last) = (Vec::new(), None);
        let (mut l, mut r) = ([0.0; 16], [0.0; 16]);
        for b in 0..(SR * 20.0) as usize / 16 {
            e.render(&mut l, &mut r);
            if e.current_step() != last {
                last = e.current_step();
                seen.push((last.unwrap(), b as f32 * 16.0 / SR));
            }
        }
        for (n, &(s, t)) in seen.iter().enumerate() {
            assert_eq!(s, n % 7);
            // odd lengths move the long and short steps around, so check the straight runs only
            if swing == 0.0 {
                assert!((t - n as f32 * step).abs() < 0.001, "step {n} at {t}, bpm {bpm}");
            }
        }
        if swing > 0.0 {
            assert!((seen[1].1 - step * 1.25).abs() < 0.001 && (seen[2].1 - step * 2.0).abs() < 0.001);
        }
        println!("{} steps on time at {bpm} bpm, swing {swing}", seen.len());
    }
}

#[test]
fn steps_rest_slide_and_transpose() {
    let mut e = plain();
    e.p[SEQ] = 1.0;
    e.p[SEQLEN] = 4.0;
    e.p[SEQRATE] = 0.0; // half a second each at 120
    e.p[SEQGATE] = 1.0;
    e.p[R1] = 0.0;
    for (i, (n, g)) in [(0.0, 1.0), (12.0, 3.0), (0.0, 0.0), (7.0, 2.0)].into_iter().enumerate() {
        e.p[NOTE00 + i] = n;
        e.p[GATE00 + i] = g;
    }
    e.note_on(57, 1.0);
    let steps: Vec<Vec<f32>> = (0..4).map(|_| run(&mut e, 0.5).0).collect();
    let mid = |s: usize| &steps[s][12000..21600];
    assert!(level_at(mid(0), 220.0) > 0.05);
    assert!(level_at(mid(1), 440.0) > 0.05, "slides up an octave");
    assert!(steps[0][23000..].chunks(480).all(|c| rms(c) > 0.02), "no gap going into the slide");
    assert!(rms(mid(2)) < 1e-3, "rest is silent");
    assert!(level_at(mid(3), 329.63) > 0.05);
    // a new key transposes the running pattern
    e.note_on(69, 1.0);
    let l = run(&mut e, 0.5).0;
    assert!(level_at(&l[12000..21600], 440.0) > 0.05);
    e.note_off(69);
    e.note_off(57);
    run(&mut e, 1.0);
    assert!(!e.active() && e.current_step().is_none());
}

#[test]
fn echo_lands_on_the_beat() {
    let mut e = plain();
    for (i, v) in [(ECHOMIX, 1.0), (ECHOTIME, 7.0), (D1, 0.2), (S1, 0.0), (R1, 0.0)] {
        e.p[i] = v;
    }
    run(&mut e, 0.5); // let the mix fader settle
    e.note_on(69, 1.0);
    let (l, r) = run(&mut e, 1.4);
    let first = l.iter().skip(9600).position(|v| v.abs() > 0.02).unwrap() + 9600;
    let second = r.iter().skip(9600).position(|v| v.abs() > 0.01).unwrap() + 9600;
    println!("echoes at {} and {} samples", first, second);
    assert!((first as f32 - 24000.0).abs() < 200.0 && (second as f32 - 48000.0).abs() < 400.0);
}

#[test]
fn each_modulation_target_changes_the_sound() {
    let render = |target: usize| {
        let mut e = Engine::new(SR);
        for (i, v) in [(AGE, 0.0), (NOISE, 0.0), (TUNE2, 5.0), (WAVE1, 0.8), (WAVE2, 0.8), (M1RATE, 0.4), (M1DEPTH, 0.6)] {
            e.p[i] = v;
        }
        e.p[M1DEST] = target as f32;
        e.note_on(50, 1.0);
        run(&mut e, 2.0).0
    };
    let base = render(0);
    for t in 1..dest::COUNT {
        let diff: Vec<f32> = render(t).iter().zip(&base).map(|(a, b)| a - b).collect();
        assert!(rms(&diff) > 0.05 * rms(&base), "target {t} does nothing");
    }
}

#[test]
fn keys_fall_back_and_pedal_holds() {
    let mut e = plain();
    e.note_on(57, 1.0);
    e.note_on(69, 1.0);
    run(&mut e, 0.2);
    e.note_off(69);
    run(&mut e, 0.1);
    assert!(level_at(&run(&mut e, 0.5).0, 220.0) > 0.05);
    e.control(64, 1.0);
    e.note_off(57);
    run(&mut e, 3.0);
    assert!(e.active());
    e.control(64, 0.0);
    run(&mut e, 10.0);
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
            e.bpm = 120.0 + 100.0 * rng.next();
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
