//! Panel toolkit: faders, selectors, preset bar and keyboard, drawn in design units and scaled.
use crate::bank::{Bank, Kind, Preset};
use crate::plugin::{Instrument, Link};
use nih_plug::prelude::ParamSetter;
use nih_plug_egui::egui::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Color32,
    pub card: Color32,
    pub well: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    /// Text drawn on top of an accent fill
    pub on_accent: Color32,
    /// Fader caps and knob bodies
    pub cap: Color32,
    /// Line on a knob
    pub pointer: Color32,
    /// White and black keys
    pub keys: (Color32, Color32),
}

/// A patch cable in the hand: the output it hangs from and the input it was pulled out of or started at
#[derive(Clone, Copy)]
struct Cable {
    out: Option<usize>,
    input: Option<usize>,
}

/// A patch bay input: the parameters holding its source (0 is unplugged) and its amount
pub struct Jack {
    pub source: usize,
    pub amount: usize,
    pub label: &'static str,
}

#[derive(Default)]
pub struct UiState {
    menu: bool,
    preset: Option<usize>,
    touched: Option<usize>,
    dragging: bool,
    /// Unrounded position of the control being dragged, so whole-number ones move smoothly
    raw: f32,
    cable: Option<Cable>,
}

pub struct Panel<'a> {
    pub ui: &'a mut Ui,
    pub painter: Painter,
    pub bank: &'a Bank,
    pub link: &'a Link,
    pub theme: Theme,
    setter: &'a ParamSetter<'a>,
    state: &'a mut UiState,
    presets: &'static [Preset],
    scale: f32,
    origin: Pos2,
}

pub fn install_fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    let faces: [(&str, &'static [u8]); 2] = [
        ("medium", include_bytes!("../fonts/ChakraPetch-Medium.ttf")),
        ("semi", include_bytes!("../fonts/ChakraPetch-SemiBold.ttf")),
    ];
    for (name, data) in faces {
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(data)));
        f.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
    ctx.set_fonts(f);
}

pub fn show<I: Instrument>(ctx: &Context, setter: &ParamSetter, state: &mut UiState, bank: &Bank, link: &Link) {
    nih_plug_egui::resizable_window::ResizableWindow::new("panel")
        .min_size(vec2(I::PANEL_SIZE.0 as f32 * 0.6, I::PANEL_SIZE.1 as f32 * 0.6))
        .show(ctx, &bank.editor, |ui| {
            let area = ui.clip_rect();
            let (w, h) = (I::PANEL_SIZE.0 as f32, I::PANEL_SIZE.1 as f32);
            let scale = (area.width() / w).min(area.height() / h);
            let origin = area.center() - vec2(w, h) * scale * 0.5;
            let painter = ui.painter().clone();
            let mut p = Panel {
                ui, painter, bank, link, theme: I::THEME, setter, state, presets: I::PRESETS, scale, origin,
            };
            p.painter.rect_filled(area, 0.0, p.theme.bg);
            I::draw(&mut p);
        });
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

impl Panel<'_> {
    pub fn pos(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }
    pub fn s(&self, v: f32) -> f32 {
        v * self.scale
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.pos(x, y), vec2(w, h) * self.scale)
    }
    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color32) {
        self.painter.rect_filled(self.rect(x, y, w, h), self.s(r), c);
    }
    pub fn text(&self, x: f32, y: f32, align: Align2, size: f32, bold: bool, c: Color32, s: &str) {
        let family = FontFamily::Name(if bold { "semi" } else { "medium" }.into());
        self.painter.text(self.pos(x, y), align, s, FontId::new(self.s(size), family), c);
    }
    pub fn lamp(&self, i: usize) -> f32 {
        self.link.lamps[i].load(Ordering::Relaxed)
    }

    /// A titled card with one fader per parameter
    pub fn section(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, accent: Color32, faders: &[usize]) {
        self.fill(x, y, w, h, 8.0, self.theme.card);
        self.text(x + 12.0, y + 17.0, Align2::LEFT_CENTER, 13.0, true, accent, title);
        let step = (w - 12.0) / faders.len().max(1) as f32;
        for (n, &i) in faders.iter().enumerate() {
            self.fader(i, x + 6.0 + step * (n as f32 + 0.5), y + 36.0, step, h - 66.0, accent);
        }
    }

    /// Drag, wheel and double-click handling shared by every continuous control.
    /// `travel` is the drag distance for the full range. Returns whether it is under the pointer.
    pub fn adjust(&mut self, i: usize, hit: Rect, travel: f32) -> bool {
        let r = self.ui.interact(hit, Id::new(("adjust", i)), Sense::click_and_drag());
        if r.drag_started() {
            self.state.raw = self.bank.normalized(i);
            self.bank.begin(self.setter, i);
        }
        if r.dragged() {
            let fine = if self.ui.input(|i| i.modifiers.shift) { 0.15 } else { 1.0 };
            let d = -r.drag_delta().y / self.s(travel) * fine;
            if d != 0.0 {
                self.state.raw = (self.state.raw + d).clamp(0.0, 1.0);
                self.bank.set_normalized(self.setter, i, self.state.raw);
            }
        }
        if r.drag_stopped() {
            self.bank.end(self.setter, i);
        }
        if r.double_clicked() {
            self.bank.set(self.setter, i, self.bank.defs[i].default);
        }
        if r.hovered() && !r.dragged() {
            let wheel = self.ui.input(|i| i.raw_scroll_delta.y);
            if wheel != 0.0 {
                let step = match self.bank.defs[i].kind {
                    Kind::Int(min, max) => 1.0 / (max - min) as f32,
                    _ => 0.02,
                };
                self.bank.begin(self.setter, i);
                let v = (self.bank.normalized(i) + wheel.signum() * step).clamp(0.0, 1.0);
                self.bank.set_normalized(self.setter, i, v);
                self.bank.end(self.setter, i);
            }
        }
        let hot = r.dragged() || (r.hovered() && !self.state.dragging);
        if hot {
            self.state.touched = Some(i);
            self.ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        self.state.dragging = self.ui.input(|i| i.pointer.primary_down());
        hot
    }

    /// Where a control's lit range begins: the centre when it runs both ways
    fn zero(&self, i: usize) -> f32 {
        match self.bank.defs[i].kind {
            Kind::BiPct => 0.5,
            Kind::Int(min, max) if min < 0 => -min as f32 / (max - min) as f32,
            _ => 0.0,
        }
    }

    pub fn knob(&mut self, i: usize, cx: f32, cy: f32, r: f32, accent: Color32) {
        let hot = self.adjust(i, self.rect(cx - r - 8.0, cy - r - 8.0, 2.0 * r + 16.0, 2.0 * r + 30.0), 150.0);
        let v = self.bank.normalized(i);
        let angle = |v: f32| (-225.0 + 270.0 * v).to_radians();
        let arc = |a: f32, b: f32| -> Vec<Pos2> {
            let n = ((b - a).abs() * 40.0) as usize + 2;
            (0..n).map(|k| {
                let t = angle(a + (b - a) * k as f32 / (n - 1) as f32);
                self.pos(cx + (r + 5.0) * t.cos(), cy + (r + 5.0) * t.sin())
            }).collect()
        };
        self.painter.add(Shape::line(arc(0.0, 1.0), Stroke::new(self.s(3.0), self.theme.well)));
        let zero = self.zero(i);
        if (v - zero).abs() > 0.002 {
            self.painter.add(Shape::line(arc(zero, v), Stroke::new(self.s(3.0), accent)));
        }
        let cap = if hot { mix(self.theme.cap, accent, 0.3) } else { self.theme.cap };
        self.painter.circle_filled(self.pos(cx, cy + 1.5), self.s(r), Color32::from_black_alpha(45));
        self.painter.circle_filled(self.pos(cx, cy), self.s(r), cap);
        let t = angle(v);
        let at = |k: f32| self.pos(cx + r * k * t.cos(), cy + r * k * t.sin());
        self.painter.line_segment([at(0.35), at(0.88)], Stroke::new(self.s(2.6), self.theme.pointer));
        let c = if hot { self.theme.text } else { self.theme.dim };
        self.text(cx, cy + r + 15.0, Align2::CENTER_CENTER, 10.5, false, c, self.bank.defs[i].label);
    }

    /// A titled card with one knob per parameter, starting `inset` in from the left
    pub fn knobs(&mut self, area: [f32; 4], title: &str, accent: Color32, inset: f32, params: &[usize]) {
        let [x, y, w, h] = area;
        self.fill(x, y, w, h, 8.0, self.theme.card);
        self.text(x + 12.0, y + 16.0, Align2::LEFT_CENTER, 13.0, true, accent, title);
        let step = (w - 8.0 - inset) / params.len().max(1) as f32;
        for (n, &i) in params.iter().enumerate() {
            self.knob(i, x + 4.0 + inset + step * (n as f32 + 0.5), y + h - 48.0, 17.0, accent);
        }
    }

    /// Compact choice: click the left end for the previous option, elsewhere for the next
    /// A row of knob cards sharing the width evenly. Cards are (title, colour, space kept at the left,
    /// parameters). Returns each card's left edge and width.
    pub fn knob_row(&mut self, x: f32, y: f32, w: f32, cards: &[(&str, Color32, f32, &[usize])]) -> Vec<(f32, f32)> {
        const GAP: f32 = 10.0;
        let knobs: usize = cards.iter().map(|c| c.3.len()).sum();
        let fixed = cards.iter().map(|c| c.2 + 8.0).sum::<f32>() + GAP * (cards.len() - 1) as f32;
        let step = (w - fixed) / knobs as f32;
        let mut at = x;
        cards.iter().map(|&(title, c, inset, params)| {
            let w = inset + 8.0 + step * params.len() as f32;
            self.knobs([at, y, w, 112.0], title, c, inset, params);
            at += w + GAP;
            (at - w - GAP, w)
        }).collect()
    }

    pub fn picker(&mut self, i: usize, x: f32, y: f32, w: f32, accent: Color32) {
        let Kind::Choice(names) = self.bank.defs[i].kind else { return };
        let n = names.len();
        let now = self.bank.value(i) as usize;
        self.fill(x, y, w, 20.0, 4.0, self.theme.well);
        let back = self.button((i, 0), x, y, 20.0, 20.0, i);
        let next = self.button((i, 1), x + 20.0, y, w - 20.0, 20.0, i);
        if back || next {
            self.bank.set(self.setter, i, ((now + if back { n - 1 } else { 1 }) % n) as f32);
        }
        for (cx, dir) in [(x + 10.0, -1.0f32), (x + w - 10.0, 1.0)] {
            let tri = vec![self.pos(cx + 3.5 * dir, y + 10.0), self.pos(cx - 2.5 * dir, y + 6.0), self.pos(cx - 2.5 * dir, y + 14.0)];
            self.painter.add(Shape::convex_polygon(tri, accent, Stroke::NONE));
        }
        self.text(x + w * 0.5, y + 10.0, Align2::CENTER_CENTER, 11.0, true, self.theme.text, names[now.min(n - 1)]);
    }

    /// One sequencer column: drag the lane for pitch, click the pad for rest, play, accent, slide.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, note: usize, gate: usize, x: f32, y: f32, w: f32, h: f32, used: bool, now: bool, accent: Color32) {
        let lane = h - w - 2.0;
        let hot = self.adjust(note, self.rect(x, y, w, lane), 150.0);
        let bg = if now { mix(self.theme.well, accent, 0.35) } else { self.theme.well };
        self.fill(x + 1.0, y, w - 2.0, lane, 3.0, bg);
        let state = self.bank.value(gate) as usize;
        let live = if !used { 0.2 } else if state == 0 { 0.35 } else { 1.0 };
        let c = mix(self.theme.well, accent, live);
        let (v, zero) = (self.bank.normalized(note), self.zero(note));
        let at = |v: f32| y + 5.0 + (lane - 10.0) * (1.0 - v);
        self.fill(x + 1.0, at(zero) - 0.5, w - 2.0, 1.0, 0.0, mix(self.theme.well, self.theme.dim, 0.5));
        let (a, b) = (at(v.max(zero)), at(v.min(zero)));
        self.fill(x + w * 0.5 - 2.0, a, 4.0, b - a, 2.0, mix(self.theme.well, c, 0.6));
        self.fill(x + 4.0, at(v) - 2.5, w - 8.0, 5.0, 2.0, c);
        if hot {
            let s = format!("{:+}", self.bank.value(note));
            self.text(x + w * 0.5, y + if v > 0.6 { lane - 9.0 } else { 9.0 }, Align2::CENTER_CENTER, 11.0, true, self.theme.text, &s);
        }
        let py = y + lane + 3.0;
        if self.button((gate, 0), x, py, w, w, gate) {
            self.bank.set(self.setter, gate, ((state + 1) % 4) as f32);
        }
        let side = w - 4.0;
        self.fill(x + 2.0, py, side, side, 4.0, if state == 0 { self.theme.well } else { c });
        let (cx, cy) = (x + w * 0.5, py + side * 0.5);
        let ink = self.theme.on_accent;
        match state {
            2 => { self.painter.circle_filled(self.pos(cx, cy), self.s(side * 0.24), ink); }
            3 => {
                let line = vec![self.pos(cx - side * 0.3, cy + side * 0.18), self.pos(cx, cy - side * 0.18), self.pos(cx + side * 0.3, cy - side * 0.18)];
                self.painter.add(Shape::line(line, Stroke::new(self.s(2.2), ink)));
            }
            _ => {}
        }
    }

    /// Outputs along the top, inputs with their amount knobs below, and cables to drag between them.
    /// Outputs are (name, colour, level for its light).
    pub fn patch_bay(&mut self, area: [f32; 4], outs: &[(&str, Color32, f32)], ins: &[Jack]) {
        let [x, y, w, h] = area;
        let across = |i: usize, n: usize| x + w * (i as f32 + 0.5) / n as f32;
        let out_at = |i: usize| (across(i, outs.len()), y + 26.0);
        let in_at = |i: usize| (across(i, ins.len()), y + h - 84.0);
        let plugged = |p: &Self, i: usize| (p.bank.value(ins[i].source) as usize).checked_sub(1);

        for (i, &(name, c, level)) in outs.iter().enumerate() {
            let (cx, cy) = out_at(i);
            self.jack(cx, cy, mix(self.theme.dim, c, 0.7));
            self.text(cx, cy - 20.0, Align2::CENTER_CENTER, 11.0, true, c, name);
            self.painter.circle_filled(self.pos(cx + 18.0, cy), self.s(3.0), mix(self.theme.well, c, level));
            let r = self.ui.interact(self.rect(cx - 16.0, cy - 16.0, 32.0, 32.0), Id::new(("out", i)), Sense::drag());
            if r.drag_started() {
                self.state.cable = Some(Cable { out: Some(i), input: None });
            }
            if r.hovered() {
                self.ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
        }
        for (i, jack) in ins.iter().enumerate() {
            let (cx, cy) = in_at(i);
            self.jack(cx, cy, self.theme.dim);
            self.text(cx, cy + 20.0, Align2::CENTER_CENTER, 11.0, true, self.theme.text, jack.label);
            let c = plugged(self, i).map_or(self.theme.dim, |o| outs[o.min(outs.len() - 1)].1);
            self.knob(jack.amount, cx, y + h - 34.0, 12.0, c);
            let r = self.ui.interact(self.rect(cx - 16.0, cy - 16.0, 32.0, 32.0), Id::new(("in", i)), Sense::click_and_drag());
            if r.drag_started() {
                self.state.cable = Some(Cable { out: plugged(self, i), input: Some(i) });
            }
            if r.double_clicked() {
                self.bank.set(self.setter, jack.source, 0.0);
            }
            if r.hovered() {
                self.state.touched = Some(jack.source);
                self.ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
        }

        let held = self.state.cable;
        for i in 0..ins.len() {
            // the cable in the hand is drawn separately
            if held.is_some_and(|c| c.input == Some(i)) {
                continue;
            }
            if let Some(o) = plugged(self, i).filter(|o| *o < outs.len()) {
                let (a, b) = (out_at(o), in_at(i));
                self.cable(self.pos(a.0, a.1), self.pos(b.0, b.1), outs[o].1);
            }
        }
        let Some(cable) = held else { return };
        let Some(tip) = self.ui.input(|i| i.pointer.latest_pos()) else { return };
        let near = |p: &Self, at: (f32, f32)| p.pos(at.0, at.1).distance(tip) < p.s(26.0);
        let (from, c) = match (cable.out, cable.input) {
            (Some(o), _) => (out_at(o.min(outs.len() - 1)), outs[o.min(outs.len() - 1)].1),
            (None, Some(i)) => (in_at(i), self.theme.text),
            _ => return,
        };
        if self.ui.input(|i| i.pointer.primary_down()) {
            self.cable(self.pos(from.0, from.1), tip, c);
            self.ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            return;
        }
        self.state.cable = None;
        let (plug, source) = match cable.out {
            Some(o) => ((0..ins.len()).find(|&i| near(self, in_at(i))), Some(o)),
            None => {
                let o = (0..outs.len()).find(|&o| near(self, out_at(o)));
                (cable.input.filter(|_| o.is_some()), o)
            }
        };
        if let (Some(old), true) = (cable.input, plug != cable.input && cable.out.is_some()) {
            self.bank.set(self.setter, ins[old].source, 0.0);
        }
        if let (Some(i), Some(o)) = (plug, source) {
            if plugged(self, i) != Some(o) {
                self.bank.set(self.setter, ins[i].source, o as f32 + 1.0);
            }
            if self.bank.value(ins[i].amount).abs() < 0.001 {
                self.bank.set(self.setter, ins[i].amount, 0.3); // a new cable should be heard
            }
            self.state.touched = Some(ins[i].source);
        }
    }

    fn jack(&self, cx: f32, cy: f32, ring: Color32) {
        self.painter.circle_filled(self.pos(cx, cy), self.s(10.0), ring);
        self.painter.circle_filled(self.pos(cx, cy), self.s(7.5), self.theme.card);
        self.painter.circle_filled(self.pos(cx, cy), self.s(5.0), self.theme.well);
    }

    fn cable(&self, a: Pos2, b: Pos2, c: Color32) {
        let sag = self.s(26.0) + ((b.x - a.x).abs() * 0.10).min(self.s(28.0));
        let curve = |dy: f32| -> Vec<Pos2> {
            (0..=32).map(|k| {
                let t = k as f32 / 32.0;
                let p = a + (b - a) * t;
                pos2(p.x, p.y + sag * 4.0 * t * (1.0 - t) * 0.8 + dy)
            }).collect()
        };
        self.painter.add(Shape::line(curve(self.s(3.0)), Stroke::new(self.s(5.0), Color32::from_black_alpha(60))));
        self.painter.add(Shape::line(curve(0.0), Stroke::new(self.s(4.0), c)));
        for p in [a, b] {
            self.painter.circle_filled(p, self.s(6.5), c);
            self.painter.circle_filled(p, self.s(2.5), self.theme.well);
        }
    }

    pub fn set(&self, i: usize, v: f32) {
        self.bank.set(self.setter, i, v);
    }
    pub fn value(&self, i: usize) -> f32 {
        self.bank.value(i)
    }

    pub fn fader(&mut self, i: usize, cx: f32, y: f32, w: f32, h: f32, accent: Color32) {
        let travel = h - 16.0;
        let hot = self.adjust(i, self.rect(cx - w * 0.5, y - 4.0, w, h + 26.0), travel);

        let v = self.bank.normalized(i);
        let (top, bottom) = (y + 8.0, y + 8.0 + travel);
        for t in 0..=10 {
            let ty = top + travel * t as f32 / 10.0;
            let len = if t % 5 == 0 { 5.0 } else { 3.0 };
            for side in [-1.0f32, 1.0] {
                let a = self.pos(cx + side * 8.0, ty);
                let b = self.pos(cx + side * (8.0 + len), ty);
                self.painter.line_segment([a, b], Stroke::new(self.s(1.0), mix(self.theme.card, self.theme.dim, 0.35)));
            }
        }
        self.fill(cx - 3.0, y + 4.0, 6.0, travel + 8.0, 3.0, self.theme.well);
        // lit part grows from the bottom, or from the centre for bipolar controls
        let zero = self.zero(i);
        let (ya, yb) = (bottom - travel * v.max(zero), bottom - travel * v.min(zero));
        self.fill(cx - 1.5, ya, 3.0, yb - ya, 1.5, accent);
        let cy = bottom - travel * v;
        self.fill(cx - 12.0, cy - 6.5, 24.0, 15.0, 3.0, Color32::from_black_alpha(110));
        let cap = mix(self.theme.cap, self.theme.text, if hot { 0.2 } else { 0.0 });
        self.fill(cx - 12.0, cy - 8.0, 24.0, 15.0, 3.0, cap);
        self.fill(cx - 12.0, cy - 8.0, 24.0, 6.0, 3.0, mix(cap, self.theme.text, 0.12));
        self.fill(cx - 9.0, cy - 1.5, 18.0, 2.0, 1.0, accent);
        let c = if hot { self.theme.text } else { self.theme.dim };
        self.text(cx, y + h + 12.0, Align2::CENTER_CENTER, 10.5, false, c, self.bank.defs[i].label);
    }

    /// Row of buttons, one per option
    pub fn selector(&mut self, i: usize, x: f32, y: f32, w: f32, h: f32, accent: Color32) {
        let Kind::Choice(names) = self.bank.defs[i].kind else { return };
        let step = w / names.len() as f32;
        self.fill(x, y, w, h, 4.0, self.theme.well);
        for (n, name) in names.iter().enumerate() {
            let on = self.bank.value(i) as usize == n;
            let bx = x + step * n as f32;
            if self.button((i, n), bx, y, step, h, i) {
                self.bank.set(self.setter, i, n as f32);
            }
            if on {
                self.fill(bx + 2.0, y + 2.0, step - 4.0, h - 4.0, 3.0, accent);
            }
            let c = if on { self.theme.on_accent } else { self.theme.dim };
            self.text(bx + step * 0.5, y + h * 0.5, Align2::CENTER_CENTER, 11.0, on, c, name);
        }
    }

    /// Five little waveforms for an LFO shape parameter
    pub fn shapes(&mut self, i: usize, x: f32, y: f32, accent: Color32) {
        const W: [&[(f32, f32)]; 5] = [
            &[(0.0, 0.0), (0.12, 0.7), (0.25, 1.0), (0.38, 0.7), (0.5, 0.0), (0.62, -0.7), (0.75, -1.0), (0.88, -0.7), (1.0, 0.0)],
            &[(0.0, -1.0), (0.9, 1.0), (0.9, -1.0)],
            &[(0.1, -1.0), (0.1, 1.0), (1.0, -1.0)],
            &[(0.0, -1.0), (0.0, 1.0), (0.5, 1.0), (0.5, -1.0), (1.0, -1.0), (1.0, 1.0)],
            &[(0.0, -0.2), (0.25, -0.2), (0.25, 0.9), (0.5, 0.9), (0.5, -1.0), (0.75, -1.0), (0.75, 0.3), (1.0, 0.3)],
        ];
        for (n, pts) in W.iter().enumerate() {
            let bx = x + 20.0 * n as f32;
            if self.button((i, n), bx, y, 20.0, 18.0, i) {
                self.bank.set(self.setter, i, n as f32);
            }
            let on = self.bank.value(i) as usize == n;
            let line = pts.iter().map(|&(px, py)| self.pos(bx + 4.0 + 12.0 * px, y + 9.0 - 5.0 * py)).collect();
            let c = if on { accent } else { mix(self.theme.card, self.theme.dim, 0.55) };
            self.painter.add(Shape::line(line, Stroke::new(self.s(if on { 2.0 } else { 1.3 }), c)));
        }
    }

    /// Minus / value / plus for whole-number parameters
    pub fn stepper(&mut self, i: usize, x: f32, y: f32, accent: Color32) {
        let v = self.bank.value(i);
        let label = self.bank.defs[i].label;
        self.text(x, y + 9.0, Align2::LEFT_CENTER, 10.5, false, self.theme.dim, label);
        for (n, dx, sign) in [(0usize, 34.0, "-"), (1, 78.0, "+")] {
            if self.button((i, n), x + dx, y, 18.0, 18.0, i) {
                let Kind::Int(min, max) = self.bank.defs[i].kind else { return };
                let to = v + if n == 0 { -1.0 } else { 1.0 };
                self.bank.set(self.setter, i, to.clamp(min as f32, max as f32));
            }
            self.fill(x + dx, y, 18.0, 18.0, 3.0, self.theme.well);
            self.text(x + dx + 9.0, y + 9.0, Align2::CENTER_CENTER, 13.0, true, accent, sign);
        }
        let shown = if matches!(self.bank.defs[i].kind, Kind::Int(m, _) if m < 0) { format!("{v:+}") } else { format!("{v}") };
        self.text(x + 65.0, y + 9.0, Align2::CENTER_CENTER, 12.0, true, self.theme.text, &shown);
    }

    pub fn button(&mut self, id: impl std::hash::Hash, x: f32, y: f32, w: f32, h: f32, param: usize) -> bool {
        let r = self.ui.interact(self.rect(x, y, w, h), Id::new(("button", id)), Sense::click());
        if r.hovered() {
            self.ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            if param < self.bank.defs.len() {
                self.state.touched = Some(param);
            }
        }
        r.clicked()
    }

    /// Name and value of the control under the pointer
    pub fn readout(&self, x: f32, y: f32) {
        if let Some(i) = self.state.touched {
            self.text(x, y - 9.0, Align2::RIGHT_CENTER, 11.0, false, self.theme.dim, self.bank.defs[i].name);
            self.text(x, y + 8.0, Align2::RIGHT_CENTER, 16.0, true, self.theme.text, &self.bank.text(i));
        }
    }

    /// Call last: its open menu covers whatever sits below.
    pub fn preset_bar(&mut self, x: f32, y: f32, w: f32) {
        const NONE: usize = usize::MAX;
        let n = self.presets.len();
        if self.state.preset.is_none() {
            self.state.preset = self.presets.iter().position(|p| self.bank.matches(p));
        }
        let current = self.state.preset;
        let accent = self.theme.accent;
        self.fill(x, y, w, 32.0, 5.0, self.theme.well);
        let mut pick = None;
        for (k, bx, dir) in [("prev", x, -1.0f32), ("next", x + w - 32.0, 1.0)] {
            if self.button(k, bx, y, 32.0, 32.0, NONE) {
                pick = Some(match (current, dir < 0.0) {
                    (Some(c), true) => (c + n - 1) % n,
                    (Some(c), false) => (c + 1) % n,
                    (None, _) => 0,
                });
            }
            let (cx, cy) = (bx + 16.0, y + 16.0);
            let tri = vec![self.pos(cx + 5.0 * dir, cy), self.pos(cx - 4.0 * dir, cy - 6.0), self.pos(cx - 4.0 * dir, cy + 6.0)];
            self.painter.add(Shape::convex_polygon(tri, accent, Stroke::NONE));
        }
        let label = match current {
            Some(c) if self.bank.matches(&self.presets[c]) => self.presets[c].name.to_string(),
            Some(c) => format!("{} (edited)", self.presets[c].name),
            None => "Saved with project".to_string(),
        };
        self.text(x + w * 0.5, y + 16.0, Align2::CENTER_CENTER, 14.0, true, self.theme.text, &label);
        let toggled = self.button("menu", x + 32.0, y, w - 64.0, 32.0, NONE);
        if self.state.menu {
            let (rows, mw) = (n.div_ceil(2), w + 80.0);
            let (mx, my, mh) = (x - 40.0, y + 38.0, rows as f32 * 28.0 + 12.0);
            let area = self.rect(mx, my, mw, mh);
            self.painter = self.ui.ctx().layer_painter(LayerId::new(Order::Foreground, Id::new("menu")));
            self.fill(mx - 1.0, my - 1.0, mw + 2.0, mh + 2.0, 7.0, mix(self.theme.card, accent, 0.5));
            self.fill(mx, my, mw, mh, 6.0, self.theme.well);
            // swallow clicks meant for the menu before testing rows on top of it
            self.ui.interact(area, Id::new("menu-back"), Sense::click_and_drag());
            for i in 0..n {
                let (cx, cy) = (mx + 6.0 + (i / rows) as f32 * (mw - 12.0) * 0.5, my + 6.0 + (i % rows) as f32 * 28.0);
                let r = self.ui.interact(self.rect(cx, cy, (mw - 12.0) * 0.5, 28.0), Id::new(("row", i)), Sense::click());
                if r.clicked() {
                    pick = Some(i);
                }
                if r.hovered() {
                    self.fill(cx, cy, (mw - 12.0) * 0.5, 28.0, 4.0, self.theme.card);
                }
                let c = if current == Some(i) { accent } else { self.theme.text };
                self.text(cx + 12.0, cy + 14.0, Align2::LEFT_CENTER, 13.0, false, c, self.presets[i].name);
            }
            let away = self.ui.input(|i| i.pointer.primary_clicked() && i.pointer.interact_pos().is_some_and(|p| !area.contains(p)));
            if away && !toggled || pick.is_some() {
                self.state.menu = false;
            }
        }
        if toggled {
            self.state.menu = !self.state.menu;
        }
        if let Some(i) = pick {
            self.bank.load(self.setter, &self.presets[i]);
            self.state.preset = Some(i);
        }
    }

    pub fn keyboard(&mut self, x: f32, y: f32, w: f32, h: f32, low: u8, octaves: u8) {
        const WHITE: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
        const BLACK: [(u8, f32); 5] = [(1, 1.0), (3, 2.0), (6, 4.0), (8, 5.0), (10, 6.0)];
        let step = w / (7 * octaves) as f32;
        let r = self.ui.interact(self.rect(x, y, w, h), Id::new("keys"), Sense::click_and_drag());
        let mut keys: Vec<(u8, Rect, bool)> = Vec::new();
        for o in 0..octaves {
            let ox = x + step * (7 * o) as f32;
            for (n, k) in BLACK.iter().map(|b| (b.1, b.0)) {
                keys.push((low + 12 * o + k, self.rect(ox + step * n - step * 0.3, y, step * 0.6, h * 0.6), true));
            }
        }
        for o in 0..octaves {
            for (n, k) in WHITE.iter().enumerate() {
                let kx = x + step * (7 * o as usize + n) as f32;
                keys.push((low + 12 * o + k, self.rect(kx + 0.5, y, step - 1.0, h), false));
            }
        }
        // black keys come first, so they win where they overlap a white one
        let down = r.is_pointer_button_down_on() || r.dragged();
        let pressed = r.interact_pointer_pos().filter(|_| down)
            .and_then(|p| keys.iter().find(|k| k.1.contains(p)).map(|k| k.0));
        for word in 0..2u8 {
            let bits = pressed.filter(|k| k / 64 == word).map_or(0, |k| 1u64 << (k % 64));
            self.link.keys[word as usize].store(bits, Ordering::Relaxed);
        }
        for (key, rect, black) in keys.iter().rev() {
            let base = if *black { self.theme.keys.1 } else { self.theme.keys.0 };
            let c = if pressed == Some(*key) { self.theme.accent } else { base };
            self.painter.rect_filled(*rect, self.s(2.0), c);
        }
    }
}
