//! Panel layout for Lugworm, in design units (1160 x 692).
use crate::params::*;
use shared::egui::*;
use shared::panel::{mix, Jack, Panel, Theme};

const INK: Color32 = Color32::from_rgb(52, 34, 28);
const BRICK: Color32 = Color32::from_rgb(178, 58, 36);
const SEA: Color32 = Color32::from_rgb(20, 104, 116);
const KELP: Color32 = Color32::from_rgb(94, 104, 24);
const PLUM: Color32 = Color32::from_rgb(128, 48, 92);

pub const THEME: Theme = Theme {
    bg: Color32::from_rgb(214, 186, 146),
    card: Color32::from_rgb(235, 214, 180),
    well: Color32::from_rgb(200, 170, 128),
    text: INK,
    dim: Color32::from_rgb(104, 76, 56),
    accent: BRICK,
    on_accent: Color32::from_rgb(255, 244, 226),
    cap: INK,
    pointer: Color32::from_rgb(255, 244, 226),
    keys: (Color32::from_rgb(255, 246, 230), INK),
};

const X: f32 = 16.0;
const W: f32 = 1128.0;

pub fn draw(p: &mut Panel) {
    p.text(18.0, 33.0, Align2::LEFT_CENTER, 30.0, true, INK, "lugworm");
    p.text(150.0, 37.0, Align2::LEFT_CENTER, 11.5, false, p.theme.dim, "bass synth");
    p.readout(1142.0, 32.0);

    p.knob_row(X, 66.0, W, &[
        ("Oscillator and subs", BRICK, 0.0, &[WAVE, WIDTH, TUNE, LEVEL, SUB1, SUB2, NOISE, GLIDE]),
        ("Three-pole filter", SEA, 0.0, &[CUTOFF, RESO, ENVCUT, LFOCUT, TRACK, DRIVE]),
    ]);
    let b = p.knob_row(X, 188.0, W, &[
        ("Envelope", SEA, 0.0, &[ATTACK, DECAY, SUSTAIN, RELEASE]),
        ("Amp", BRICK, 0.0, &[AMPATT, AMPREL]),
        ("LFO", KELP, 114.0, &[LFORATE]),
        ("Grit", PLUM, 0.0, &[GRIT, GRITTONE, BLEND]),
        ("Voice", BRICK, 0.0, &[VELAMP, VELCUT, AGE, VOLUME]),
    ]);
    p.picker(LFOSHAPE, b[2].0 + 10.0, 224.0, 108.0, KELP);
    p.picker(LFOSTART, b[2].0 + 10.0, 256.0, 108.0, KELP);

    p.fill(X, 310.0, W, 248.0, 8.0, p.theme.card);
    let lamp = |p: &Panel, i: usize| 0.5 + 0.5 * p.lamp(i);
    let outs = [
        ("Env", SEA, p.lamp(0)), ("Amp env", BRICK, p.lamp(1)), ("LFO", KELP, lamp(p, 2)), ("Random", PLUM, lamp(p, 3)),
        ("Osc", BRICK, 0.0), ("Sub", INK, 0.0), ("Noise", SEA, 0.0), ("Velocity", KELP, 0.0), ("Key", PLUM, 0.0), ("Wheel", INK, 0.0),
    ];
    let names = ["Pitch", "Wave", "Width", "Subs", "Cutoff", "Reso", "Grit", "Level", "LFO rate", "Env decay"];
    let ins: Vec<Jack> = names.iter().enumerate()
        .map(|(i, label)| Jack { source: SRC00 + i, amount: AMT00 + i, label }).collect();
    p.patch_bay([X + 8.0, 322.0, W - 16.0, 232.0], &outs, &ins);

    p.fill(X, 568.0, 300.0, 108.0, 8.0, p.theme.card);
    p.selector(TRIGGER, 28.0, 580.0, 160.0, 38.0, BRICK);
    p.selector(HOLDING, 28.0, 626.0, 160.0, 38.0, BRICK);
    p.stepper(OCTAVE, 204.0, 590.0, BRICK);
    p.stepper(BEND, 204.0, 636.0, BRICK);
    burrow(p, 326.0, 568.0, 290.0, 108.0);
    p.keyboard(626.0, 568.0, 518.0, 108.0, 24, 3);
    p.preset_bar(400.0, 16.0, 360.0);
}

/// A worm in its U-shaped burrow. It swells with the filter envelope and creeps with the LFO.
fn burrow(p: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let sand = Color32::from_rgb(150, 98, 62);
    p.fill(x, y, w, h, 8.0, sand);
    p.fill(x, y, w, 20.0, 8.0, Color32::from_rgb(120, 172, 170));
    p.fill(x, y + 16.0, w, 8.0, 0.0, mix(sand, p.theme.card, 0.5));
    let painter = p.painter.with_clip_rect(p.rect(x, y, w, h));
    // down one side, round, along and up the other; 0 is the left mouth, 1 the right
    let (half, top, down, bend) = (92.0, 20.0, 34.0, 32.0);
    let (arc, flat) = (std::f32::consts::FRAC_PI_2 * bend, half - bend);
    let at = |t: f32| {
        let d = (0.5 - (t - 0.5).abs()) * 2.0 * (down + arc + flat);
        let (dx, dy) = if d < down {
            (half, d)
        } else if d < down + arc {
            let a = (d - down) / bend;
            (flat + bend * a.cos(), down + bend * a.sin())
        } else {
            (half - bend - (d - down - arc), down + bend)
        };
        p.pos(x + w * 0.5 + if t < 0.5 { -dx } else { dx }, y + top + dy)
    };
    let tunnel: Vec<Pos2> = (0..=60).map(|i| at(i as f32 / 60.0)).collect();
    painter.add(Shape::line(tunnel, Stroke::new(p.s(26.0), Color32::from_rgb(92, 54, 38))));
    // the coiled cast it leaves at one end
    for (dx, dy, r) in [(-9.0, 0.0, 7.0), (7.0, 0.0, 7.0), (-1.0, -6.0, 7.0), (0.0, -12.0, 4.5)] {
        let c = at(1.0) + vec2(p.s(dx), p.s(dy));
        painter.circle_filled(c, p.s(r), sand);
        painter.circle_stroke(c, p.s(r), Stroke::new(p.s(1.2), Color32::from_rgb(92, 54, 38)));
    }
    let creep = 0.02 * p.lamp(2);
    let swell = p.lamp(0).clamp(0.0, 1.0);
    let glow = (p.lamp(4) * 5.0).min(1.0);
    for i in 0..34 {
        let t = i as f32 / 33.0;
        let body = 6.0 + 3.0 * (std::f32::consts::PI * t).sin() + 4.0 * swell * (-((t - 0.35) * 7.0).powi(2)).exp();
        let c = mix(Color32::from_rgb(196, 96, 78), Color32::from_rgb(255, 170, 120), glow * (1.0 - t));
        let c = if i % 2 == 0 { c } else { mix(c, INK, 0.18) };
        painter.circle_filled(at(0.08 + 0.7 * t + creep), p.s(body * (1.0 - 0.35 * t)), c);
    }
}
