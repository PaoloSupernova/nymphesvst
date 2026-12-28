//! Panel layout for Mirepool, in design units (1160 x 800).
use crate::params::*;
use shared::egui::*;
use shared::panel::{mix, Jack, Panel, Theme};

const MARIGOLD: Color32 = Color32::from_rgb(240, 201, 58);
const REED: Color32 = Color32::from_rgb(154, 204, 112);
const WATER: Color32 = Color32::from_rgb(118, 190, 212);
const HEATHER: Color32 = Color32::from_rgb(214, 150, 216);
const BONE: Color32 = Color32::from_rgb(232, 235, 212);
const EMBER: Color32 = Color32::from_rgb(238, 134, 86);

pub const THEME: Theme = Theme {
    bg: Color32::from_rgb(28, 38, 31),
    card: Color32::from_rgb(41, 54, 44),
    well: Color32::from_rgb(19, 26, 21),
    text: BONE,
    dim: Color32::from_rgb(163, 178, 150),
    accent: MARIGOLD,
    on_accent: Color32::from_rgb(19, 26, 21),
    cap: Color32::from_rgb(80, 99, 82),
    pointer: BONE,
    keys: (BONE, Color32::from_rgb(19, 26, 21)),
};

const W: f32 = 1128.0;
const X: f32 = 16.0;
const G: f32 = 10.0;

fn row(p: &mut Panel, y: f32, w: f32, cards: &[(&str, Color32, f32, &[usize])]) -> Vec<(f32, f32)> {
    let knobs: usize = cards.iter().map(|c| c.3.len()).sum();
    let fixed: f32 = cards.iter().map(|c| c.2 + 8.0).sum::<f32>() + G * (cards.len() - 1) as f32;
    let step = (w - fixed) / knobs as f32;
    let mut x = X;
    cards.iter().map(|&(title, c, inset, params)| {
        let w = inset + 8.0 + step * params.len() as f32;
        p.knobs([x, y, w, 112.0], title, c, inset, params);
        x += w + G;
        (x - w - G, w)
    }).collect()
}

pub fn draw(p: &mut Panel) {
    p.text(18.0, 33.0, Align2::LEFT_CENTER, 30.0, true, BONE, "mirepool");
    p.text(156.0, 37.0, Align2::LEFT_CENTER, 11.5, false, p.theme.dim, "two-note drone synth");
    p.readout(1142.0, 32.0);

    let a = row(p, 66.0, W, &[
        ("Oscillators", MARIGOLD, 0.0, &[WAVEA, WAVEB, WIDTH, TUNEB, FINEB, LEVELA, LEVELB, NOISE, GLIDE]),
        ("Twin filters", WATER, 0.0, &[CUT1, RESO1, CUT2, RESO2, TRACK, DRIVE]),
    ]);
    p.picker(ROUTE, a[1].0 + a[1].1 - 142.0, 72.0, 134.0, WATER);
    let b = row(p, 188.0, W, &[
        ("Env 1 amp", MARIGOLD, 0.0, &[RISE1, HOLD1, FALL1]),
        ("Env 2", REED, 0.0, &[RISE2, HOLD2, FALL2]),
        ("Env 3", HEATHER, 0.0, &[RISE3, HOLD3, FALL3]),
        ("LFO", WATER, 0.0, &[LFORATE, LFOSKEW]),
        ("Voice", EMBER, 0.0, &[VELAMP, AGE, VOLUME]),
    ]);
    for (n, mode, c) in [(0, LOOP1, MARIGOLD), (1, LOOP2, REED), (2, LOOP3, HEATHER)] {
        p.picker(mode, b[n].0 + b[n].1 - 92.0, 194.0, 84.0, c);
    }

    // patch bay
    p.fill(X, 310.0, W, 248.0, 8.0, p.theme.card);
    let up = |v: f32| v.clamp(0.0, 1.0);
    let lfo = 0.5 + 0.5 * p.lamp(3);
    let outs = [
        ("Env 1", MARIGOLD, up(p.lamp(0))), ("Env 2", REED, up(p.lamp(1))), ("Env 3", HEATHER, up(p.lamp(2))),
        ("LFO", WATER, up(lfo)), ("Random", EMBER, 0.0), ("Osc A", MARIGOLD, 0.0), ("Osc B", REED, 0.0),
        ("Noise", BONE, 0.0), ("Velocity", HEATHER, 0.0), ("Key", WATER, 0.0), ("Wheel", EMBER, 0.0),
        ("Reverb", BONE, 0.0),
    ];
    let names = ["Pitch A", "Pitch B", "Wave A", "Wave B", "Width", "Cutoff 1", "Cutoff 2", "Reso", "Level", "LFO rate", "Reverb mix", "Pan"];
    let ins: Vec<Jack> = names.iter().enumerate()
        .map(|(i, label)| Jack { source: SRC00 + i, amount: AMT00 + i, label }).collect();
    p.patch_bay([X + 8.0, 322.0, W - 16.0, 232.0], &outs, &ins);

    row(p, 568.0, 620.0, &[("Reverb", WATER, 0.0, &[PRE, SIZE, DECAY, TONE, SWIRL, MIX])]);
    p.fill(646.0, 568.0, 498.0, 112.0, 8.0, p.theme.card);
    p.text(658.0, 584.0, Align2::LEFT_CENTER, 13.0, true, EMBER, "Play");
    p.selector(KEYS, 658.0, 600.0, 300.0, 30.0, EMBER);
    p.selector(TRIGGER, 658.0, 640.0, 300.0, 30.0, EMBER);
    p.stepper(OCTAVE, 1010.0, 606.0, EMBER);
    p.stepper(BEND, 1010.0, 646.0, EMBER);

    pool(p, X, 690.0, 470.0, 94.0);
    p.keyboard(496.0, 690.0, 648.0, 94.0, 36, 4);
    p.preset_bar(400.0, 16.0, 360.0);
}

/// Two sets of ripples, one per filter, pushed outwards by the envelopes, behind a stand of reeds
fn pool(p: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let deep = Color32::from_rgb(20, 43, 48);
    p.fill(x, y, w, h, 8.0, deep);
    let clip = p.rect(x, y, w, h);
    let painter = p.painter.with_clip_rect(clip);
    let level = (p.lamp(4) * 6.0).min(1.0);
    for (cx, cy, c, push) in [(x + 170.0, y + 54.0, MARIGOLD, p.lamp(1)), (x + 318.0, y + 44.0, WATER, p.lamp(2))] {
        for k in 0..6 {
            let t = (k as f32 + push.clamp(0.0, 1.0)) / 6.0;
            let r = 10.0 + 125.0 * t;
            let glow = (1.0 - t) * (0.25 + 0.75 * level);
            let ring = Shape::ellipse_stroke(p.pos(cx, cy), vec2(p.s(r), p.s(r * 0.34)), Stroke::new(p.s(1.8), mix(deep, c, glow)));
            painter.add(ring);
        }
    }
    let sway = p.lamp(3) * 5.0;
    for (i, (rx, tall)) in [(18.0, 78.0), (32.0, 62.0), (47.0, 84.0), (62.0, 54.0), (404.0, 58.0), (420.0, 80.0), (438.0, 68.0), (453.0, 86.0)].into_iter().enumerate() {
        let lean = sway * tall / 84.0 + if i % 2 == 0 { 4.0 } else { -4.0 };
        let stem: Vec<Pos2> = (0..=10).map(|k| {
            let t = k as f32 / 10.0;
            p.pos(x + rx + lean * t * t, y + h - tall * t)
        }).collect();
        painter.add(Shape::line(stem, Stroke::new(p.s(2.0), mix(deep, REED, 0.7))));
        if i % 3 != 1 {
            // seed head
            let at = |t: f32| p.pos(x + rx + lean * t * t, y + h - tall * t);
            painter.line_segment([at(0.74), at(0.94)], Stroke::new(p.s(6.0), mix(deep, EMBER, 0.65)));
        }
    }
}
