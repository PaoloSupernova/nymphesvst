//! Panel layout for Moonjelly, in design units (1360 x 818).
use crate::params::*;
use shared::egui::*;
use shared::panel::{mix, Panel, Theme};
use std::sync::atomic::Ordering;

const PINK: Color32 = Color32::from_rgb(186, 44, 112);
const BLUE: Color32 = Color32::from_rgb(74, 76, 186);
const SEA: Color32 = Color32::from_rgb(10, 116, 128);
const INK: Color32 = Color32::from_rgb(44, 34, 70);
const DEEP: Color32 = Color32::from_rgb(28, 24, 62);
const PEARL: Color32 = Color32::from_rgb(248, 245, 252);

pub const THEME: Theme = Theme {
    bg: Color32::from_rgb(209, 203, 224),
    card: Color32::from_rgb(233, 229, 241),
    well: Color32::from_rgb(196, 189, 213),
    text: INK,
    dim: Color32::from_rgb(92, 82, 118),
    accent: PINK,
    on_accent: PEARL,
    cap: Color32::from_rgb(64, 54, 98),
    pointer: PEARL,
    keys: (PEARL, INK),
};

const LX: f32 = 16.0;
const LW: f32 = 300.0;
const X: f32 = 326.0;
const W: f32 = 1018.0;

pub fn draw(p: &mut Panel) {
    p.text(18.0, 29.0, Align2::LEFT_CENTER, 30.0, true, INK, "moonjelly");
    p.text(172.0, 33.0, Align2::LEFT_CENTER, 11.5, false, p.theme.dim, "six-oscillator grid synth");
    p.readout(1342.0, 28.0);

    let a = p.knob_row(X, 56.0, W, &[
        ("Osc 1", PINK, 0.0, &[TUNE1, FINE1, LEVEL1]),
        ("Osc 2", PINK, 0.0, &[TUNE2, FINE2, LEVEL2]),
        ("Osc 3", PINK, 0.0, &[TUNE3, FINE3, LEVEL3]),
        ("Cross", PINK, 112.0, &[WIDTH, FM]),
    ]);
    for (n, i) in [SHAPE1, SHAPE2, SHAPE3].into_iter().enumerate() {
        p.picker(i, a[n].0 + a[n].1 - 122.0, 62.0, 114.0, PINK);
    }
    p.picker(SYNC, a[3].0 + 12.0, 92.0, 102.0, PINK);
    p.picker(FMTO, a[3].0 + 12.0, 120.0, 102.0, PINK);

    let b = p.knob_row(X, 178.0, W, &[
        ("Wave 1", BLUE, 0.0, &[WTUNE1, WFINE1, WLEVEL1]),
        ("Wave 2", BLUE, 0.0, &[WTUNE2, WFINE2, WLEVEL2]),
        ("Wave 3", BLUE, 0.0, &[WTUNE3, WFINE3, WLEVEL3]),
        ("Table", BLUE, 0.0, &[POS, SPREAD]),
        ("Noise", SEA, 0.0, &[NOISE, COLOUR]),
    ]);
    p.picker(TABLE, b[3].0 + b[3].1 - 98.0, 184.0, 90.0, BLUE);

    let c = p.knob_row(X, 300.0, W, &[
        ("Filter", SEA, 0.0, &[CUTOFF, RESO, ENVAMT, TRACK, DRIVE]),
        ("Filter env", SEA, 0.0, &[EFDEL, EFATT, EFDEC, EFSUS, EFREL]),
        ("Amp env", PINK, 0.0, &[EADEL, EAATT, EADEC, EASUS, EAREL]),
    ]);
    p.picker(FMODE, c[0].0 + c[0].1 - 118.0, 306.0, 110.0, SEA);
    p.picker(EFLOOP, c[1].0 + c[1].1 - 94.0, 306.0, 86.0, SEA);
    p.picker(EALOOP, c[2].0 + c[2].1 - 94.0, 306.0, 86.0, PINK);

    let d = p.knob_row(X, 422.0, W, &[
        ("Env 1", BLUE, 0.0, &[E1DEL, E1ATT, E1DEC, E1SUS, E1REL, E1AMT]),
        ("Env 2", BLUE, 0.0, &[E2DEL, E2ATT, E2DEC, E2SUS, E2REL, E2AMT]),
        ("Env 3", BLUE, 0.0, &[E3DEL, E3ATT, E3DEC, E3SUS, E3REL, E3AMT]),
    ]);
    for (n, (to, looping)) in [(E1TO, E1LOOP), (E2TO, E2LOOP), (E3TO, E3LOOP)].into_iter().enumerate() {
        let right = d[n].0 + d[n].1 - 8.0;
        p.picker(looping, right - 218.0, 428.0, 86.0, BLUE);
        p.picker(to, right - 126.0, 428.0, 126.0, BLUE);
    }

    let w = (W - 40.0) / 5.0;
    for n in 0..5 {
        let (x, at) = (X + (w + 10.0) * n as f32, n * (L2SHAPE - L1SHAPE));
        let title = ["LFO 1", "LFO 2", "LFO 3", "LFO 4", "LFO 5"][n];
        p.knobs([x, 544.0, w, 136.0], title, SEA, 0.0, &[L1SHAPE + at, L1RATE + at, L1AMT + at]);
        p.picker(L1SYNC + at, x + w - 102.0, 550.0, 94.0, SEA);
        p.picker(L1TO + at, x + 12.0, 576.0, w - 20.0, SEA);
    }

    let e = p.knob_row(X, 690.0, W, &[
        ("Voices", PINK, 224.0, &[GLIDE, VELAMP, VELCUT, AGE, VOLUME]),
        ("Touch", BLUE, 142.0, &[XAMT, YAMT, ZAMT]),
    ]);
    let vx = e[0].0 + 12.0;
    p.selector(MODE, vx + 56.0, 696.0, 158.0, 22.0, PINK);
    p.stepper(OCTAVE, vx, 730.0, PINK);
    p.stepper(BEND, vx, 760.0, PINK);
    p.picker(ORDER, vx + 116.0, 730.0, 98.0, PINK);
    p.picker(LEGATO, vx + 116.0, 760.0, 98.0, PINK);
    for (n, (i, name)) in [(XTO, "X"), (YTO, "Y"), (ZTO, "Z")].into_iter().enumerate() {
        let y = 716.0 + 27.0 * n as f32;
        p.text(e[1].0 + 12.0, y + 10.0, Align2::LEFT_CENTER, 11.0, true, p.theme.dim, name);
        p.picker(i, e[1].0 + 26.0, y, 120.0, BLUE);
    }

    grid(p, 56.0);
    p.knob_row(LX, 474.0, LW, &[
        ("Timing", PINK, 0.0, &[SEQGATE, SWING]),
        ("Space", SEA, 0.0, &[CHORUS, REVMIX, REVDECAY]),
    ]);
    jelly(p, 596.0, 206.0);
    p.preset_bar(490.0, 12.0, 380.0);
}

/// The note a pad plays, counting from the bottom left. Rows are three scale steps apart.
fn pad_note(scale: usize, root: usize, column: usize, row: usize) -> u8 {
    let notes = SCALE_NOTES[scale.min(SCALE_NOTES.len() - 1)];
    let degree = column + row * if notes.len() == 12 { 5 } else { 3 };
    (36 + root + 12 * (degree / notes.len()) + notes[degree % notes.len()] as usize) as u8
}

fn grid(p: &mut Panel, y: f32) {
    p.fill(LX, y, LW, 408.0, 8.0, p.theme.card);
    p.text(LX + 12.0, y + 17.0, Align2::LEFT_CENTER, 13.0, true, PINK, "Grid");
    // which layer the pads show belongs to the window, not the sound
    let id = Id::new("grid layer");
    let mut layer = p.ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0);
    let tab = 58.0;
    p.fill(LX + 58.0, y + 6.0, 4.0 * tab, 22.0, 4.0, p.theme.well);
    for (n, name) in ["Play", "Notes", "Lane A", "Lane B"].into_iter().enumerate() {
        let x = LX + 58.0 + tab * n as f32;
        if p.button((COUNT, n), x, y + 6.0, tab, 22.0, [SCALE, SEQLEN, LANEA, LANEB][n]) {
            layer = n;
            p.ui.data_mut(|d| d.insert_temp(id, n));
        }
        if layer == n {
            p.fill(x + 2.0, y + 8.0, tab - 4.0, 18.0, 3.0, PINK);
        }
        let c = if layer == n { PEARL } else { p.theme.dim };
        p.text(x + tab * 0.5, y + 17.0, Align2::CENTER_CENTER, 11.0, layer == n, c, name);
    }

    let (gx, gy, cell) = (LX + 10.0, y + 36.0, 35.0);
    let now = p.lamp(1) as usize;
    let len = p.value(SEQLEN) as usize;
    let hold = held(p);
    if layer == 0 {
        play(p, gx, gy, cell, hold);
    } else {
        press(p, hold);
        p.link.pad.iter().for_each(|k| k.store(0.0, Ordering::Relaxed));
        for i in 0..STEPS {
            let (x, y) = (gx + cell * (i % 8) as f32, gy + cell * (i / 8) as f32);
            let value = [NOTE00, A00, B00][layer - 1] + i;
            let hot = p.adjust(value, p.rect(x, y, cell, cell), 150.0);
            let state = p.value(GATE00 + i) as usize;
            if p.button((GATE00 + i, 0), x, y, cell, cell, value) {
                p.set(GATE00 + i, ((state + 1) % 4) as f32);
            }
            let used = i < len;
            let hue = [PINK, SEA, BLUE][layer - 1];
            let base = if !used { mix(THEME.card, THEME.well, 0.45) } else if state == 0 { THEME.well } else { mix(THEME.well, hue, 0.8) };
            let c = if now == i + 1 { INK } else if hot { mix(base, INK, 0.15) } else { base };
            p.fill(x + 1.5, y + 1.5, cell - 3.0, cell - 3.0, 5.0, c);
            let ink = if now == i + 1 || used && state != 0 { PEARL } else { mix(base, INK, 0.55) };
            let v = p.value(value);
            if layer == 1 {
                p.text(x + 17.5, y + 15.5, Align2::CENTER_CENTER, 11.5, true, ink, &if v == 0.0 { "0".into() } else { format!("{v:+}") });
            } else {
                // a bar up or down from the middle of the pad
                let h = 13.0 * v.abs();
                p.fill(x + 6.0, y + 16.0, cell - 12.0, 1.0, 0.0, ink);
                p.fill(x + 10.0, if v > 0.0 { y + 16.5 - h } else { y + 16.5 }, cell - 20.0, h, 1.0, ink);
            }
            // accent has a dot, slide a bar
            match state {
                2 => { p.painter.circle_filled(p.pos(x + 17.5, y + 27.0), p.s(2.4), ink); }
                3 => p.fill(x + 8.0, y + 26.0, cell - 16.0, 2.2, 1.0, ink),
                _ => {}
            }
        }
    }

    let y = y + 324.0;
    p.picker(SEQ, LX + 10.0, y, 94.0, PINK);
    p.picker(SEQRATE, LX + 110.0, y, 78.0, PINK);
    p.stepper(SEQLEN, LX + 196.0, y, PINK);
    p.picker(SCALE, LX + 10.0, y + 28.0, 118.0, PINK);
    p.picker(ROOT, LX + 134.0, y + 28.0, 62.0, PINK);
    // shuffles the layer on show
    let on = layer > 0;
    p.fill(LX + 202.0, y + 28.0, 88.0, 20.0, 4.0, if on { PINK } else { p.theme.well });
    p.text(LX + 246.0, y + 38.0, Align2::CENTER_CENTER, 11.0, true, if on { PEARL } else { p.theme.dim }, "Shuffle");
    if p.button((COUNT, 9), LX + 202.0, y + 28.0, 88.0, 20.0, SEQLEN) && on {
        shuffle(p, layer, len);
    }
    p.text(LX + 12.0, y + 66.0, Align2::LEFT_CENTER, 11.0, true, p.theme.dim, "A");
    p.picker(LANEA, LX + 26.0, y + 56.0, 118.0, SEA);
    p.text(LX + 154.0, y + 66.0, Align2::LEFT_CENTER, 11.0, true, p.theme.dim, "B");
    p.picker(LANEB, LX + 168.0, y + 56.0, 122.0, BLUE);
}

/// The key kept down by the Hold note button, so a pattern can run while its steps are edited
fn held(p: &mut Panel) -> Option<u8> {
    let id = Id::new("hold note");
    let mut on = p.ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let (x, y) = (LX + 204.0, 772.0);
    // drawn with the jellyfish, which paints over this area later
    if p.button((COUNT, 10), x, y, 88.0, 22.0, ROOT) {
        on = !on;
        p.ui.data_mut(|d| d.insert_temp(id, on));
    }
    on.then(|| 48 + p.value(ROOT) as u8)
}

fn press(p: &Panel, key: Option<u8>) {
    for word in 0..2u8 {
        let bits = key.filter(|k| k / 64 == word).map_or(0, |k| 1u64 << (k % 64));
        p.link.keys[word as usize].store(bits, Ordering::Relaxed);
    }
}

/// Pads as a keyboard: press for a note, slide for X and Y
fn play(p: &mut Panel, gx: f32, gy: f32, cell: f32, hold: Option<u8>) {
    let (scale, root) = (p.value(SCALE) as usize, p.value(ROOT) as usize);
    let area = p.rect(gx, gy, cell * 8.0, cell * 8.0);
    let r = p.ui.interact(area, Id::new("pads"), Sense::click_and_drag());
    let down = r.is_pointer_button_down_on() || r.dragged();
    // the note stays with the pad first touched, so a slide bends it
    let origin = p.ui.input(|i| i.pointer.press_origin()).filter(|o| down && area.contains(*o));
    let hit = origin.map(|o| {
        let at = (o - area.min) / p.s(cell);
        ((at.x as usize).min(7), 7 - (at.y as usize).min(7))
    });
    let slide = match (origin, r.interact_pointer_pos()) {
        (Some(o), Some(now)) => (now - o) / p.s(cell * 1.5),
        _ => Vec2::ZERO,
    };
    p.link.pad[0].store(slide.x.clamp(-1.0, 1.0), Ordering::Relaxed);
    p.link.pad[1].store((-slide.y).clamp(-1.0, 1.0), Ordering::Relaxed);
    let key = hit.map(|(c, r)| pad_note(scale, root, c, r));
    press(p, key.or(hold));
    for row in 0..8 {
        for c in 0..8 {
            let note = pad_note(scale, root, c, row);
            let (x, y) = (gx + cell * c as f32, gy + cell * (7 - row) as f32);
            let home = note as usize % 12 == root;
            let fill = if key == Some(note) { PINK } else if home { mix(THEME.well, BLUE, 0.75) } else { THEME.well };
            p.fill(x + 1.5, y + 1.5, cell - 3.0, cell - 3.0, 5.0, fill);
            let name = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][note as usize % 12];
            let ink = if home || key == Some(note) { PEARL } else { THEME.dim };
            p.text(x + cell * 0.5, y + cell * 0.5, Align2::CENTER_CENTER, 11.0, home, ink, name);
        }
    }
}

fn shuffle(p: &mut Panel, layer: usize, len: usize) {
    let time = p.ui.input(|i| i.time);
    let mut rng = shared::dsp::Rng((time * 1000.0) as u32 | 1);
    for _ in 0..8 {
        rng.next();
    }
    let notes = SCALE_NOTES[(p.value(SCALE) as usize).min(SCALE_NOTES.len() - 1)];
    for i in 0..len.min(STEPS) {
        let r = rng.next();
        if layer == 1 {
            let note = notes[((0.5 + 0.5 * r) * notes.len() as f32) as usize % notes.len()] as f32;
            let octave = if rng.next() > 0.6 { 12.0 } else { 0.0 };
            p.set(NOTE00 + i, note + octave);
            let g = rng.next();
            p.set(GATE00 + i, if g < -0.5 { 0.0 } else if g < 0.45 { 1.0 } else if g < 0.75 { 2.0 } else { 3.0 });
        } else {
            p.set([A00, B00][layer - 2] + i, r * 0.7);
        }
    }
}

/// The bell swells with the sound, and each of six arms lights with its own note.
fn jelly(p: &mut Panel, y: f32, h: f32) {
    p.fill(LX, y, LW, h, 8.0, DEEP);
    let time = p.ui.input(|i| i.time) as f32;
    let level = p.lamp(0).clamp(0.0, 1.0);
    let (cx, cy) = (LX + LW * 0.5, y + 84.0 - 6.0 * level);
    let (rx, ry) = (68.0 + 8.0 * level, 54.0 - 5.0 * level);
    for k in 0..26 {
        // plankton, drifting up
        let f = k as f32;
        let (px, py) = ((f * 61.8) % (LW - 24.0), (f * 37.3 - time * (2.0 + f % 3.0)).rem_euclid(h - 20.0));
        p.painter.circle_filled(p.pos(LX + 12.0 + px, y + 10.0 + py), p.s(0.9 + 0.4 * (f % 2.0)), mix(DEEP, PEARL, 0.28));
    }
    for i in 0..6 {
        let lit = p.lamp(2 + i).clamp(0.0, 1.0);
        let hue = if i < 3 { Color32::from_rgb(255, 128, 186) } else { Color32::from_rgb(140, 160, 255) };
        let x = cx + (i as f32 - 2.5) * 20.0;
        let points: Vec<Pos2> = (0..=28).map(|k| {
            let t = k as f32 / 28.0;
            let sway = (t * 5.5 - time * 1.4 + i as f32 * 0.8).sin() * (3.0 + 9.0 * t);
            p.pos(x + sway + (i as f32 - 2.5) * 5.0 * t, cy + 4.0 + (96.0 + 10.0 * (i % 2) as f32) * t)
        }).collect();
        if lit > 0.02 {
            p.painter.add(Shape::line(points.clone(), Stroke::new(p.s(9.0), hue.gamma_multiply(0.22 * lit))));
        }
        p.painter.add(Shape::line(points, Stroke::new(p.s(2.4), mix(mix(DEEP, hue, 0.4), hue, lit))));
    }
    let dome = |k: f32| -> Vec<Pos2> {
        (0..=40).map(|i| {
            let a = std::f32::consts::PI * (1.0 + i as f32 / 40.0);
            p.pos(cx + rx * k * a.cos(), cy + ry * k * a.sin())
        }).chain((1..24).map(|i| {
            let a = std::f32::consts::PI * i as f32 / 24.0;
            p.pos(cx + rx * k * a.cos(), cy + 9.0 * k * a.sin())
        })).collect()
    };
    let glow = Color32::from_rgb(206, 186, 248);
    for (k, a) in [(1.14, 0.10), (1.0, 0.55), (0.72, 0.30)] {
        let c = mix(glow, PEARL, level * 0.5).gamma_multiply(a + 0.15 * level);
        p.painter.add(Shape::convex_polygon(dome(k), c, Stroke::NONE));
    }
    // the four pale rings that give a moon jelly its name
    for i in 0..4 {
        let x = cx + (i as f32 - 1.5) * 21.0;
        let lift = 24.0 - 5.0 * ((i as f32 - 1.5).abs() - 0.5);
        p.painter.circle_stroke(p.pos(x, cy - lift), p.s(7.0), Stroke::new(p.s(2.6), PEARL.gamma_multiply(0.55 + 0.4 * level)));
    }
    let on = p.ui.data(|d| d.get_temp::<bool>(Id::new("hold note"))).unwrap_or(false);
    p.fill(LX + 204.0, 772.0, 88.0, 22.0, 4.0, if on { PINK } else { mix(DEEP, PEARL, 0.16) });
    p.text(LX + 248.0, 783.0, Align2::CENTER_CENTER, 11.0, true, PEARL, "Hold note");
}
