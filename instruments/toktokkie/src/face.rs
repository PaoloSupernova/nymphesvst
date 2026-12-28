//! Panel layout for Toktokkie, in design units (1160 x 744).
use crate::engine::hit;
use crate::params::*;
use shared::egui::*;
use shared::panel::{mix, Jack, Panel, Theme};
use std::sync::atomic::Ordering;

const AMBER: Color32 = Color32::from_rgb(244, 172, 66);
const CORAL: Color32 = Color32::from_rgb(242, 118, 84);
const SAGE: Color32 = Color32::from_rgb(134, 200, 158);
const CREAM: Color32 = Color32::from_rgb(247, 233, 208);
const DARK: Color32 = Color32::from_rgb(34, 24, 19);

pub const THEME: Theme = Theme {
    bg: Color32::from_rgb(50, 36, 28),
    card: Color32::from_rgb(73, 54, 42),
    well: Color32::from_rgb(44, 32, 25),
    text: CREAM,
    dim: Color32::from_rgb(198, 174, 146),
    accent: AMBER,
    on_accent: DARK,
    cap: Color32::from_rgb(112, 84, 64),
    pointer: CREAM,
    keys: (CREAM, DARK),
};

const X: f32 = 16.0;
const W: f32 = 1128.0;

pub fn draw(p: &mut Panel) {
    p.text(18.0, 33.0, Align2::LEFT_CENTER, 30.0, true, CREAM, "toktokkie");
    p.text(168.0, 37.0, Align2::LEFT_CENTER, 11.5, false, p.theme.dim, "two-voice drum synth");
    p.readout(1142.0, 32.0);
    p.link.keys.iter().for_each(|k| k.store(0, Ordering::Relaxed));

    voice(p, 0, X, AMBER);
    voice(p, 1, X + 569.0, CORAL);

    p.fill(X, 366.0, W, 240.0, 8.0, p.theme.card);
    let half = |v: f32| 0.5 + 0.5 * v;
    let outs = [
        ("Amp 1", AMBER, p.lamp(0)), ("Bend 1", AMBER, p.lamp(1)), ("Voice 1", AMBER, 0.0),
        ("Amp 2", CORAL, p.lamp(2)), ("Bend 2", CORAL, p.lamp(3)), ("Voice 2", CORAL, 0.0),
        ("Triangle", SAGE, half(p.lamp(6))), ("Square", SAGE, half(p.lamp(7))), ("Random", CREAM, 0.0), ("Wheel", CREAM, 0.0),
    ];
    let names = [
        "Tune 1", "Timbre 1", "Morph 1", "Decay 1", "Level 1", "Trig 1",
        "Tune 2", "Timbre 2", "Morph 2", "Decay 2", "Level 2", "Trig 2", "LFO rate", "Room",
    ];
    let ins: Vec<Jack> = names.iter().enumerate()
        .map(|(i, label)| Jack { source: SRC00 + i, amount: AMT00 + i, label }).collect();
    p.patch_bay([X + 8.0, 376.0, W - 16.0, 226.0], &outs, &ins);

    let c = p.knob_row(X, 616.0, 560.0, &[
        ("LFO", SAGE, 106.0, &[LFORATE]),
        ("Clock", SAGE, 106.0, &[SWING]),
        ("Master", AMBER, 0.0, &[GLUE, ROOM, VOLUME]),
    ]);
    p.picker(LFOSYNC, c[0].0 + 10.0, 660.0, 100.0, SAGE);
    p.picker(RUN, c[1].0 + 10.0, 646.0, 100.0, SAGE);
    p.picker(RATE, c[1].0 + 10.0, 676.0, 100.0, SAGE);
    beetles(p, 586.0, 616.0, 230.0, 112.0);

    p.fill(826.0, 616.0, 318.0, 112.0, 8.0, p.theme.card);
    p.text(838.0, 632.0, Align2::LEFT_CENTER, 11.0, true, AMBER, "Voice 1");
    p.text(985.0, 632.0, Align2::LEFT_CENTER, 11.0, true, CORAL, "Voice 2");
    p.picker(KEYS, 1040.0, 622.0, 98.0, SAGE);
    // the keyboard rewrites the held keys, so the tap buttons add theirs afterwards
    p.keyboard(834.0, 648.0, 302.0, 72.0, 36, 4);
    for (i, x) in [X, X + 569.0].into_iter().enumerate() {
        tap(p, i, x + 462.0, 74.0);
    }
    p.preset_bar(400.0, 16.0, 360.0);
}

fn voice(p: &mut Panel, i: usize, x: f32, c: Color32) {
    let (at, w) = (i * VOICE, 559.0);
    p.knobs([x, 66.0, w, 124.0], ["Voice 1", "Voice 2"][i], c, 0.0, &[ATUNE + at, ATIMBRE + at, AMORPH + at, ANOISE + at, ABEND + at, ADECAY + at]);
    // the lower half continues the same card
    p.fill(x, 180.0, w, 176.0, 8.0, p.theme.card);
    for edge in [x, x + w - 9.0] {
        p.fill(edge, 176.0, 9.0, 20.0, 0.0, p.theme.card);
    }
    let step = 74.0;
    for (n, k) in [ADRIVE, AVEL, APAN, ALEVEL].into_iter().enumerate() {
        p.knob(k + at, x + 40.0 + step * n as f32, 220.0, 17.0, c);
    }
    for (n, k) in [AATTACK, ACLICK, ALOW, ADRONE].into_iter().enumerate() {
        p.picker(k + at, x + 318.0 + 117.0 * (n % 2) as f32, 198.0 + 30.0 * (n / 2) as f32, 110.0, c);
    }

    let (len, hits, shift) = (p.value(ALEN + at) as usize, p.value(AHITS + at) as usize, p.value(ASHIFT + at) as usize);
    let now = p.lamp(4 + i) as usize;
    let cell = (w - 24.0) / 16.0;
    for s in 0..16 {
        let sx = x + 12.0 + cell * s as f32;
        let used = s < len;
        let on = used && hit(s, len, hits, shift);
        if used && p.button((ASHIFT + at, s), sx, 272.0, cell, 36.0, ASHIFT + at) {
            p.set(ASHIFT + at, s as f32);
        }
        let base = if on { c } else if used { THEME.well } else { mix(THEME.card, THEME.well, 0.35) };
        let fill = if now == s + 1 { mix(base, CREAM, if on { 0.65 } else { 0.3 }) } else { base };
        p.fill(sx + 2.0, 272.0, cell - 4.0, 36.0, 5.0, fill);
        if on && s == shift % len {
            p.painter.circle_filled(p.pos(sx + cell * 0.5, 290.0), p.s(3.6), DARK);
        }
    }
    p.stepper(ALEN + at, x + 14.0, 322.0, c);
    p.stepper(AHITS + at, x + 140.0, 322.0, c);
    p.stepper(ASHIFT + at, x + 270.0, 322.0, c);
    p.text(x + 408.0, 331.0, Align2::LEFT_CENTER, 10.5, false, p.theme.dim, "CLOCK");
    p.picker(ADIV + at, x + 452.0, 321.0, 93.0, c);
}

/// Strikes a voice for as long as it's a new press
fn tap(p: &mut Panel, i: usize, x: f32, y: f32) {
    let r = p.ui.interact(p.rect(x, y, 84.0, 22.0), Id::new(("tap", i)), Sense::click_and_drag());
    let down = r.is_pointer_button_down_on();
    let c = [AMBER, CORAL][i];
    p.fill(x, y, 84.0, 22.0, 5.0, if down { CREAM } else { c });
    p.text(x + 42.0, y + 11.0, Align2::CENTER_CENTER, 12.0, true, DARK, "Tap");
    if down {
        p.link.keys[0].fetch_or(1 << [36, 60][i], Ordering::Relaxed);
    }
}

/// Two beetles on a dune at dusk. Each dips and drums as its voice sounds.
fn beetles(p: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    p.fill(x, y, w, h, 8.0, Color32::from_rgb(96, 50, 62));
    let painter = p.painter.with_clip_rect(p.rect(x, y, w, h));
    painter.circle_filled(p.pos(x + w * 0.5, y + 56.0), p.s(26.0), Color32::from_rgb(246, 160, 92));
    let ground = |dx: f32| y + 82.0 - 7.0 * (dx / w * std::f32::consts::PI).sin();
    let mut sand: Vec<Pos2> = (0..=30).map(|k| { let dx = w * k as f32 / 30.0; p.pos(x + dx, ground(dx)) }).collect();
    sand.extend([p.pos(x + w, y + h), p.pos(x, y + h)]);
    painter.add(Shape::convex_polygon(sand, Color32::from_rgb(206, 140, 84), Stroke::NONE));
    for i in 0..2 {
        let level = p.lamp(i * 2).clamp(0.0, 1.0);
        let side = if i == 0 { 1.0 } else { -1.0 };
        let dx = if i == 0 { 58.0 } else { w - 58.0 };
        let (cx, foot) = (x + dx, ground(dx));
        let cy = foot - 21.0 + 4.0 * level;
        let hue = [AMBER, CORAL][i];
        // rings in the sand spread as the tap fades
        if level > 0.02 {
            let r = 14.0 + 26.0 * (1.0 - level);
            let ring: Vec<Pos2> = (0..=32).map(|k| {
                let a = k as f32 / 32.0 * std::f32::consts::TAU;
                p.pos(cx - side * 14.0 + r * a.cos(), foot + 6.0 + 0.28 * r * a.sin())
            }).collect();
            painter.add(Shape::line(ring, Stroke::new(p.s(2.0), CREAM.gamma_multiply(0.75 * level))));
        }
        let leg = Stroke::new(p.s(2.6), DARK);
        for (from, to) in [(-10.0, -21.0), (2.0, 1.0), (13.0, 23.0)] {
            let knee = p.pos(cx + side * (from + to) * 0.5 + side * 3.0, cy + 5.0);
            painter.line_segment([p.pos(cx + side * from, cy + 4.0), knee], leg);
            painter.line_segment([knee, p.pos(cx + side * to, foot + 3.0)], leg);
        }
        // tail end drops to strike the ground
        let tilt = 0.10 + 0.34 * level;
        let blob = |ox: f32, oy: f32, rx: f32, ry: f32| -> Vec<Pos2> {
            (0..28).map(|k| {
                let a = k as f32 / 28.0 * std::f32::consts::TAU;
                let (u, v) = (ox + rx * a.cos(), oy + ry * a.sin());
                p.pos(cx + side * (u * tilt.cos() + v * tilt.sin()), cy - u * tilt.sin() + v * tilt.cos())
            }).collect()
        };
        painter.add(Shape::convex_polygon(blob(25.0, 1.0, 8.0, 7.0), DARK, Stroke::NONE));
        painter.add(Shape::convex_polygon(blob(14.0, 0.0, 10.0, 11.0), mix(DARK, hue, 0.12), Stroke::NONE));
        painter.add(Shape::convex_polygon(blob(-7.0, -2.0, 21.0, 15.0), mix(DARK, hue, 0.22 + 0.5 * level), Stroke::NONE));
        for k in 0..3 {
            let oy = -10.0 + 5.0 * k as f32;
            let line = [blob(-20.0 + 2.0 * k as f32, oy, 0.0, 0.0)[0], blob(6.0, oy, 0.0, 0.0)[0]];
            painter.line_segment(line, Stroke::new(p.s(1.2), mix(DARK, hue, 0.6)));
        }
        painter.circle_filled(blob(28.0, -1.0, 0.0, 0.0)[0], p.s(1.5), CREAM);
        painter.line_segment([blob(31.0, -2.0, 0.0, 0.0)[0], blob(41.0, -9.0, 0.0, 0.0)[0]], Stroke::new(p.s(1.6), DARK));
    }
}
