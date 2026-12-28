//! Panel layout for Duskmoth, in design units (1144 x 704).
use crate::params::*;
use shared::egui::*;
use shared::panel::{mix, Panel, Theme};

const AMBER: Color32 = Color32::from_rgb(242, 182, 98);
const MOSS: Color32 = Color32::from_rgb(111, 199, 178);
const ROSE: Color32 = Color32::from_rgb(226, 138, 160);
const IRIS: Color32 = Color32::from_rgb(164, 153, 236);

pub const THEME: Theme = Theme {
    bg: Color32::from_rgb(20, 18, 31),
    card: Color32::from_rgb(29, 27, 46),
    well: Color32::from_rgb(13, 12, 21),
    text: Color32::from_rgb(222, 215, 236),
    dim: Color32::from_rgb(147, 139, 172),
    accent: AMBER,
    on_accent: Color32::from_rgb(13, 12, 21),
    cap: Color32::from_rgb(66, 61, 92),
    pointer: Color32::from_rgb(222, 215, 236),
    keys: (Color32::from_rgb(198, 190, 214), Color32::from_rgb(13, 12, 21)),
};

pub fn draw(p: &mut Panel) {
    p.text(18.0, 34.0, Align2::LEFT_CENTER, 30.0, true, p.theme.text, "duskmoth");
    p.text(172.0, 38.0, Align2::LEFT_CENTER, 11.5, false, p.theme.dim, "six voice polysynth");
    p.readout(1126.0, 32.0);

    const G: f32 = 12.0;
    let row = |p: &mut Panel, y: f32, h: f32, cards: &[(&str, Color32, &[usize])]| {
        let faders: usize = cards.iter().map(|c| c.2.len()).sum();
        let n = cards.len() as f32;
        let step = (1112.0 - G * (n - 1.0) - 12.0 * n) / faders as f32;
        let mut x = 16.0;
        let mut starts = Vec::new();
        for (title, c, f) in cards {
            let w = 12.0 + step * f.len() as f32;
            p.section(x, y, w, h, title, *c, f);
            starts.push((x, w));
            x += w + G;
        }
        starts
    };
    let a = row(p, 68.0, 240.0, &[
        ("Oscillator", AMBER, &[WAVE, WIDTH, OSC, SUB, NOISE, DETUNE, GLIDE]),
        ("Filter", MOSS, &[CUTOFF, RESO, ENVAMT, TRACK, HIPASS, DRIVE]),
        ("Mod envelope", ROSE, &[A1, D1, S1, R1, ENVPITCH]),
        ("Amp envelope", AMBER, &[A2, D2, S2, R2]),
    ]);
    p.stepper(OCTAVE, a[0].0 + a[0].1 - 106.0, 76.0, AMBER);
    let b = row(p, 320.0, 222.0, &[
        ("Voice LFO", ROSE, &[L1RATE, L1FADE, L1KEY, L1PITCH, L1CUT]),
        ("Global LFO", ROSE, &[L2RATE, L2WIDTH, L2CUT, L2AMP]),
        ("Reverb", IRIS, &[SIZE, DECAY, TONE, MIX]),
        ("Touch", MOSS, &[VELAMP, VELCUT, WHEEL, TOUCH]),
        ("Output", AMBER, &[AGE, SPREAD, VOLUME]),
    ]);
    p.shapes(L1WAVE, b[0].0 + b[0].1 - 108.0, 328.0, ROSE);
    p.shapes(L2WAVE, b[1].0 + b[1].1 - 108.0, 328.0, ROSE);

    // play card
    let (x, y) = (16.0, 554.0);
    p.fill(x, y, 444.0, 134.0, 8.0, p.theme.card);
    p.text(x + 12.0, y + 17.0, Align2::LEFT_CENTER, 13.0, true, AMBER, "Play");
    p.stepper(BEND, x + 330.0, y + 8.0, AMBER);
    p.selector(MODE, x + 12.0, y + 36.0, 310.0, 38.0, AMBER);
    p.selector(LEGATO, x + 332.0, y + 36.0, 100.0, 38.0, AMBER);
    p.text(x + 270.0, y + 17.0, Align2::LEFT_CENTER, 10.5, false, p.theme.dim, "");
    p.selector(CHORD, x + 12.0, y + 84.0, 420.0, 38.0, MOSS);

    moth(p, 566.0, 616.0);
    p.keyboard(672.0, 554.0, 456.0, 134.0, 48, 3);
    p.preset_bar(392.0, 18.0, 360.0);
}

/// One wing cell per voice; each lights with that voice's amp envelope.
fn moth(p: &mut Panel, cx: f32, cy: f32) {
    let mut lift = 0.0;
    for i in 0..6 {
        lift += p.lamp(i) / 6.0;
    }
    for i in [4, 5, 2, 3, 0, 1] {
        let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        // (angle from horizontal, length, half width) for hind, middle and fore cells
        let (deg, len, half) = [(34.0, 92.0, 24.0), (6.0, 84.0, 21.0), (-42.0, 62.0, 25.0)][i / 2];
        let a = (deg + lift * 10.0f32).to_radians();
        let (dx, dy) = (a.cos() * side, -a.sin());
        let petal = |k: f32| -> Vec<Pos2> {
            (0..=40)
                .map(|t| {
                    let th = t as f32 / 40.0 * std::f32::consts::TAU;
                    // teardrop: narrow at the body, broad towards the tip
                    let u = 0.5 - 0.5 * th.cos();
                    let v = th.sin() * (0.35 + 0.75 * u) * half * k;
                    let along = 5.0 + (len - 5.0) * (0.5 + (u - 0.5) * k);
                    p.pos(cx + dx * along - dy * v * side, cy - 6.0 + dy * along + dx * v * side)
                })
                .collect()
        };
        let lit = p.lamp(i).sqrt();
        let hue = [AMBER, ROSE, IRIS][i / 2];
        let edge = mix(p.theme.card, hue, 0.45 + 0.55 * lit);
        p.painter.add(Shape::convex_polygon(petal(1.0), mix(p.theme.card, hue, 0.10 + 0.45 * lit), Stroke::new(p.s(1.4), edge)));
        p.painter.add(Shape::convex_polygon(petal(0.55), mix(p.theme.bg, hue, 0.15 + 0.85 * lit), Stroke::NONE));
    }
    let body = p.theme.text;
    p.painter.add(Shape::ellipse_filled(p.pos(cx, cy + 4.0), vec2(p.s(5.0), p.s(26.0)), body));
    p.painter.circle_filled(p.pos(cx, cy - 26.0), p.s(6.0), body);
    for side in [-1.0f32, 1.0] {
        let line = (0..=10)
            .map(|t| {
                let t = t as f32 / 10.0;
                p.pos(cx + side * (2.0 + 22.0 * t * t), cy - 30.0 - 26.0 * t)
            })
            .collect();
        p.painter.add(Shape::line(line, Stroke::new(p.s(1.6), body)));
    }
}
