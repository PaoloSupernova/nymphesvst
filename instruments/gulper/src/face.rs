//! Panel layout for Gulper, in design units (1180 x 820).
use crate::params::*;
use shared::egui::*;
use shared::panel::{mix, Panel, Theme};

const TEAL: Color32 = Color32::from_rgb(15, 118, 125);
const CORAL: Color32 = Color32::from_rgb(208, 78, 54);
const PLUM: Color32 = Color32::from_rgb(112, 76, 140);
const INK: Color32 = Color32::from_rgb(28, 42, 51);

pub const THEME: Theme = Theme {
    bg: Color32::from_rgb(205, 213, 209),
    card: Color32::from_rgb(229, 233, 227),
    well: Color32::from_rgb(192, 201, 197),
    text: INK,
    dim: Color32::from_rgb(80, 97, 104),
    accent: CORAL,
    on_accent: Color32::from_rgb(244, 246, 240),
    cap: Color32::from_rgb(47, 66, 76),
    pointer: Color32::from_rgb(244, 246, 240),
    keys: (Color32::from_rgb(244, 246, 240), INK),
};

const W: f32 = 1148.0;
const X: f32 = 16.0;
const G: f32 = 10.0;

/// Cards in a row, widths shared out by knob count
fn row(p: &mut Panel, y: f32, h: f32, cards: &[(&str, Color32, f32, &[usize])]) -> Vec<(f32, f32)> {
    let knobs: usize = cards.iter().map(|c| c.3.len()).sum();
    let fixed: f32 = cards.iter().map(|c| c.2 + 8.0).sum::<f32>() + G * (cards.len() - 1) as f32;
    let step = (W - fixed) / knobs as f32;
    let mut x = X;
    cards.iter().map(|&(title, c, inset, params)| {
        let w = inset + 8.0 + step * params.len() as f32;
        p.knobs([x, y, w, h], title, c, inset, params);
        x += w + G;
        (x - w - G, w)
    }).collect()
}

pub fn draw(p: &mut Panel) {
    p.text(18.0, 33.0, Align2::LEFT_CENTER, 30.0, true, INK, "gulper");
    p.text(122.0, 37.0, Align2::LEFT_CENTER, 11.5, false, p.theme.dim, "deep mono synth");
    p.readout(1162.0, 32.0);

    row(p, 66.0, 112.0, &[
        ("Oscillators", TEAL, 0.0, &[WAVE1, WAVE2, WIDTH, TUNE2, FINE2, OSCMIX, FM, SUB, NOISE, GLIDE]),
        ("Filter", CORAL, 0.0, &[CUTOFF, RESO, ENVAMT, TRACK, DRIVE, FILTFM]),
    ]);
    let b = row(p, 188.0, 112.0, &[
        ("Amp envelope", TEAL, 0.0, &[A1, D1, S1, R1]),
        ("Mod envelope", CORAL, 0.0, &[A2, D2, S2, R2, ENVPITCH]),
        ("Voice", TEAL, 116.0, &[VELAMP, VELCUT, WHEEL, AGE, VOLUME]),
    ]);
    let vx = b[2].0 + 12.0;
    p.stepper(OCTAVE, vx, 214.0, TEAL);
    p.stepper(BEND, vx, 240.0, TEAL);
    p.picker(LEGATO, vx, 268.0, 98.0, TEAL);

    let w = (W - 2.0 * G) / 3.0;
    for (i, (shape, sync, target, rate, depth)) in [
        (M1SHAPE, M1SYNC, M1DEST, M1RATE, M1DEPTH),
        (M2SHAPE, M2SYNC, M2DEST, M2RATE, M2DEPTH),
        (M3SHAPE, M3SYNC, M3DEST, M3RATE, M3DEPTH),
    ].into_iter().enumerate() {
        let x = X + (w + G) * i as f32;
        p.knobs([x, 310.0, w, 112.0], ["Modulator 1", "Modulator 2", "Modulator 3"][i], PLUM, 212.0, &[rate, depth]);
        for (n, (param, name)) in [(shape, "Shape"), (sync, "Sync"), (target, "Target")].into_iter().enumerate() {
            let y = 338.0 + 26.0 * n as f32;
            p.text(x + 12.0, y + 10.0, Align2::LEFT_CENTER, 10.5, false, p.theme.dim, name);
            p.picker(param, x + 58.0, y, 146.0, PLUM);
        }
        // meter: position shows the modulator's current value
        let v = p.lamp(1 + i);
        p.fill(x + 112.0, 324.0, 92.0, 4.0, 2.0, p.theme.well);
        p.fill(x + 112.0 + 42.0 * (v + 1.0), 322.0, 8.0, 8.0, 4.0, PLUM);
    }

    let e = row(p, 432.0, 112.0, &[
        ("Grit", CORAL, 0.0, &[GRIT, GRITMIX]),
        ("Motion", PLUM, 0.0, &[MOTRATE, MOTDEPTH, MOTMIX]),
        ("Echo", TEAL, 0.0, &[ECHOFB, ECHOTONE, ECHOMIX]),
        ("Reverb", TEAL, 0.0, &[REVSIZE, REVDECAY, REVMIX]),
    ]);
    for (n, param, c) in [(0, GRITKIND, CORAL), (1, MOTKIND, PLUM), (2, ECHOTIME, TEAL)] {
        p.picker(param, e[n].0 + e[n].1 - 122.0, 438.0, 114.0, c);
    }

    // sequencer
    p.fill(X, 554.0, W, 146.0, 8.0, p.theme.card);
    p.text(X + 12.0, 570.0, Align2::LEFT_CENTER, 13.0, true, CORAL, "Sequencer");
    p.picker(SEQ, X + 12.0, 586.0, 98.0, CORAL);
    p.picker(SEQRATE, X + 12.0, 612.0, 98.0, CORAL);
    p.stepper(SEQLEN, X + 12.0, 640.0, CORAL);
    p.text(X + 12.0, 680.0, Align2::LEFT_CENTER, 10.0, false, p.theme.dim, "Hold a key to run");
    p.knob(SEQGATE, X + 146.0, 591.0, 14.0, CORAL);
    p.knob(SWING, X + 146.0, 655.0, 14.0, CORAL);
    let now = p.lamp(4) as usize;
    let len = p.value(SEQLEN) as usize;
    let (sx, sw) = (X + 180.0, (W - 192.0) / STEPS as f32);
    for i in 0..STEPS {
        let c = if (i / 4) % 2 == 0 { CORAL } else { TEAL };
        p.step(NOTE00 + i, GATE00 + i, sx + sw * i as f32, 562.0, sw, 132.0, i < len, now == i + 1, c);
    }

    eel(p, 710.0, now, len);
    p.keyboard(604.0, 710.0, 560.0, 94.0, 36, 4);
    p.preset_bar(410.0, 16.0, 360.0);
}

/// The jaw opens with the amp envelope; the lights along the tail count the sequencer's steps.
fn eel(p: &mut Panel, y: f32, now: usize, len: usize) {
    p.fill(X, y, 576.0, 94.0, 8.0, INK);
    let open = p.lamp(0);
    let spine = |t: f32| -> (f32, f32) {
        let x = X + 128.0 + 424.0 * t;
        (x, y + 40.0 + 20.0 * t.powf(0.7) * (t * 9.0 + 0.4).sin())
    };
    let body = mix(INK, Color32::from_rgb(120, 176, 178), 0.55);
    let n = 90;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (a, b) = (spine(t), spine((i as f32 + 1.4) / n as f32));
        let thick = 24.0 * (1.0 - t).powf(1.3) + 2.0;
        p.painter.line_segment([p.pos(a.0, a.1), p.pos(b.0, b.1)], Stroke::new(p.s(thick), body));
    }
    // throat pouch, swelling as it opens
    let (hx, hy) = (X + 128.0, y + 40.0);
    let drop = 14.0 + 30.0 * open;
    let pouch: Vec<Pos2> = (0..=24).map(|k| {
        let th = k as f32 / 24.0 * std::f32::consts::PI;
        p.pos(hx - 42.0 + 56.0 * th.cos(), hy + 2.0 + drop * th.sin())
    }).collect();
    p.painter.add(Shape::convex_polygon(pouch, mix(INK, CORAL, 0.55 + 0.45 * open), Stroke::NONE));
    let lift = 5.0 + 9.0 * open;
    let skull = vec![
        p.pos(hx + 14.0, hy + 10.0), p.pos(hx + 10.0, hy - 11.0), p.pos(hx - 40.0, hy - 13.0 - lift * 0.7),
        p.pos(hx - 88.0, hy - 6.0 - lift), p.pos(hx - 96.0, hy - lift), p.pos(hx - 60.0, hy + 3.0 - lift * 0.5),
    ];
    p.painter.add(Shape::convex_polygon(skull, body, Stroke::NONE));
    let eye = p.pos(hx - 74.0, hy - 5.0 - lift);
    p.painter.circle_filled(eye, p.s(3.6), THEME.on_accent);
    p.painter.circle_filled(eye, p.s(1.7), INK);
    for i in 0..len.min(STEPS) {
        let (x, sy) = spine(0.1 + 0.88 * i as f32 / (len.max(2) - 1) as f32);
        let on = now == i + 1;
        if on {
            p.painter.circle_filled(p.pos(x, sy), p.s(10.0), Color32::from_rgba_unmultiplied(255, 196, 92, 70));
        }
        let c = if on { Color32::from_rgb(255, 208, 112) } else { mix(INK, THEME.bg, 0.45) };
        p.painter.circle_filled(p.pos(x, sy), p.s(if on { 5.0 } else { 2.2 }), c);
    }
}
