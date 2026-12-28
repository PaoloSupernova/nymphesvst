//! Panel layout for Pipistrelle, in design units (1160 x 812).
use crate::params::*;
use shared::egui::*;
use shared::panel::{mix, Jack, Panel, Theme};

const MOON: Color32 = Color32::from_rgb(250, 226, 150);
const CORAL: Color32 = Color32::from_rgb(255, 128, 104);
const ICE: Color32 = Color32::from_rgb(134, 206, 244);
const LILAC: Color32 = Color32::from_rgb(186, 170, 255);
const MINT: Color32 = Color32::from_rgb(138, 222, 178);
const PALE: Color32 = Color32::from_rgb(228, 234, 246);

pub const THEME: Theme = Theme {
    bg: Color32::from_rgb(15, 24, 48),
    card: Color32::from_rgb(27, 39, 72),
    well: Color32::from_rgb(10, 16, 34),
    text: PALE,
    dim: Color32::from_rgb(154, 168, 202),
    accent: MOON,
    on_accent: Color32::from_rgb(15, 24, 48),
    cap: Color32::from_rgb(62, 80, 130),
    pointer: PALE,
    keys: (PALE, Color32::from_rgb(10, 16, 34)),
};

const X: f32 = 16.0;
const W: f32 = 1128.0;

pub fn draw(p: &mut Panel) {
    p.text(18.0, 33.0, Align2::LEFT_CENTER, 30.0, true, PALE, "pipistrelle");
    p.text(186.0, 37.0, Align2::LEFT_CENTER, 11.5, false, p.theme.dim, "two-note echo synth");
    p.readout(1142.0, 32.0);

    p.knob_row(X, 66.0, W, &[
        ("Oscillators", MOON, 0.0, &[WAVEA, WAVEB, WAVEC, WIDTH, TUNEB, FINEB, TUNEC, FINEC, GLIDE]),
        ("Mixer and rings", CORAL, 0.0, &[LEVELA, LEVELB, LEVELC, RINGAB, RINGBC, RINGCA, NOISE]),
    ]);
    let b = p.knob_row(X, 188.0, W, &[
        ("Filter", ICE, 0.0, &[CUTOFF, RESO, MODE, ENVCUT, TRACK, DRIVE]),
        ("Filter envelope", ICE, 0.0, &[ATTACK, DECAY, SUSTAIN, RELEASE]),
        ("Amp envelope", MOON, 0.0, &[AMPATT, AMPDEC, AMPSUS, AMPREL]),
    ]);
    for (n, mode, c) in [(1, LOOPF, ICE), (2, LOOPA, MOON)] {
        p.picker(mode, b[n].0 + b[n].1 - 98.0, 194.0, 90.0, c);
    }
    let c = p.knob_row(X, 310.0, W, &[
        ("LFO 1", MINT, 98.0, &[RATE1]),
        ("LFO 2", LILAC, 98.0, &[RATE2]),
        ("Sample", CORAL, 0.0, &[SAMPLE]),
        ("Voice", MOON, 0.0, &[VELAMP, AGE, VOLUME]),
        ("Tape echo", ICE, 0.0, &[ECHOTIME, REPEATS, ECHOTONE, WEAR, ECHOMIX]),
    ]);
    p.picker(SHAPE1, c[0].0 + 10.0, 352.0, 92.0, MINT);
    p.picker(SHAPE2, c[1].0 + 10.0, 352.0, 92.0, LILAC);
    p.picker(SYNC, c[4].0 + c[4].1 - 108.0, 316.0, 100.0, ICE);

    p.fill(X, 432.0, W, 248.0, 8.0, p.theme.card);
    let lamp = |p: &Panel, i: usize| 0.5 + 0.5 * p.lamp(i);
    let outs = [
        ("Filter env", ICE, p.lamp(0)), ("Amp env", MOON, p.lamp(1)), ("LFO 1", MINT, lamp(p, 2)), ("LFO 2", LILAC, lamp(p, 3)),
        ("Sample", CORAL, lamp(p, 4)), ("Osc A", MOON, 0.0), ("Osc B", ICE, 0.0), ("Osc C", MINT, 0.0), ("Noise", PALE, 0.0),
        ("Velocity", LILAC, 0.0), ("Key", CORAL, 0.0), ("Wheel", PALE, 0.0),
    ];
    let names = ["Pitch A", "Pitch B", "Pitch C", "Width", "Rings", "Cutoff", "Reso", "Mode", "Level", "LFO 1 rate", "Echo time", "Echo mix"];
    let ins: Vec<Jack> = names.iter().enumerate()
        .map(|(i, label)| Jack { source: SRC00 + i, amount: AMT00 + i, label }).collect();
    p.patch_bay([X + 8.0, 444.0, W - 16.0, 232.0], &outs, &ins);

    p.fill(X, 690.0, 382.0, 108.0, 8.0, p.theme.card);
    p.selector(KEYMODE, 26.0, 700.0, 120.0, 28.0, CORAL);
    p.selector(TRIGGER, 154.0, 700.0, 128.0, 28.0, CORAL);
    p.selector(FOLLOW, 26.0, 734.0, 256.0, 28.0, CORAL);
    p.text(26.0, 780.0, Align2::LEFT_CENTER, 10.5, false, p.theme.dim, "Two keys: A takes the lower, B the higher");
    p.stepper(OCTAVE, 292.0, 705.0, CORAL);
    p.stepper(BEND, 292.0, 739.0, CORAL);
    sky(p, 408.0, 690.0, 260.0, 108.0);
    p.keyboard(678.0, 690.0, 466.0, 108.0, 48, 3);
    p.preset_bar(400.0, 16.0, 360.0);
}

/// A bat crossing the moon. Its wings beat with LFO 1, and its calls spread as the echo sounds.
fn sky(p: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let night = p.theme.well;
    p.fill(x, y, w, h, 8.0, night);
    let painter = p.painter.with_clip_rect(p.rect(x, y, w, h));
    painter.circle_filled(p.pos(x + 80.0, y + 52.0), p.s(38.0), mix(night, MOON, 0.55 + 0.45 * (p.lamp(5) * 6.0).min(1.0)));
    let echo = (p.lamp(6) * 8.0).min(1.0);
    for k in 0..6 {
        let r = 26.0 + 24.0 * k as f32;
        let arc: Vec<Pos2> = (-8..=8).map(|i| {
            let a = i as f32 * 0.055;
            p.pos(x + 104.0 + r * a.cos(), y + 50.0 + r * a.sin())
        }).collect();
        let c = mix(night, ICE, (0.18 + 0.82 * echo) * (1.0 - k as f32 / 7.0));
        painter.add(Shape::line(arc, Stroke::new(p.s(2.2), c)));
    }
    let beat = 12.0 * p.lamp(2);
    let fur = Color32::from_rgb(24, 20, 40);
    let (cx, cy) = (x + 84.0, y + 54.0);
    let q = |dx: f32, dy: f32| p.pos(cx + dx, cy + dy);
    for s in [-1.0, 1.0] {
        // each wing is a fan of convex panels between its finger tips
        let shoulder = (4.0 * s, -4.0);
        let tips = [(20.0, -16.0 - beat), (56.0, -8.0 - beat), (44.0, 10.0 - 0.6 * beat), (28.0, 9.0 - 0.3 * beat), (13.0, 12.0), (2.0, 10.0)];
        for t in tips.windows(2) {
            painter.add(Shape::convex_polygon(vec![q(shoulder.0, shoulder.1), q(t[0].0 * s, t[0].1), q(t[1].0 * s, t[1].1)], fur, Stroke::new(p.s(0.8), fur)));
        }
        painter.add(Shape::convex_polygon(vec![q(1.0 * s, -11.0), q(7.0 * s, -23.0), q(8.0 * s, -9.0)], fur, Stroke::NONE));
    }
    painter.add(Shape::ellipse_filled(q(0.0, 2.0), vec2(p.s(7.0), p.s(12.0)), fur));
    painter.circle_filled(q(0.0, -9.0), p.s(8.0), fur);
    for s in [-1.0, 1.0] {
        painter.circle_filled(q(3.2 * s, -10.0), p.s(1.4), MOON);
    }
}
