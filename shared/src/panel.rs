//! Panel toolkit: faders, selectors, preset bar and keyboard, drawn in design units and scaled.
use crate::bank::{Bank, Kind, Preset};
use crate::plugin::{Instrument, Link};
use nih_plug::prelude::ParamSetter;
use nih_plug_egui::egui::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub struct Theme {
    pub bg: Color32,
    pub card: Color32,
    pub well: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
}

#[derive(Default)]
pub struct UiState {
    menu: bool,
    preset: Option<usize>,
    touched: Option<usize>,
    dragging: bool,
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
            let theme = Theme {
                bg: Color32::from_rgb(20, 18, 31),
                card: Color32::from_rgb(29, 27, 46),
                well: Color32::from_rgb(13, 12, 21),
                text: Color32::from_rgb(222, 215, 236),
                dim: Color32::from_rgb(147, 139, 172),
                accent: Color32::from_rgb(242, 182, 98),
            };
            let mut p = Panel {
                ui, painter, bank, link, theme, setter, state, presets: I::PRESETS, scale, origin,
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

    pub fn fader(&mut self, i: usize, cx: f32, y: f32, w: f32, h: f32, accent: Color32) {
        let hit = self.rect(cx - w * 0.5, y - 4.0, w, h + 26.0);
        let r = self.ui.interact(hit, Id::new(("fader", i)), Sense::click_and_drag());
        let now = self.bank.normalized(i);
        let travel = h - 16.0;
        if r.drag_started() {
            self.bank.begin(self.setter, i);
        }
        if r.dragged() {
            let fine = if self.ui.input(|i| i.modifiers.shift) { 0.15 } else { 1.0 };
            let d = -r.drag_delta().y / self.s(travel) * fine;
            if d != 0.0 {
                self.bank.set_normalized(self.setter, i, (now + d).clamp(0.0, 1.0));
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
                self.bank.begin(self.setter, i);
                let v = (now + wheel.signum() * 0.02).clamp(0.0, 1.0);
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
        let zero = if matches!(self.bank.defs[i].kind, Kind::BiPct) { 0.5 } else { 0.0 };
        let (ya, yb) = (bottom - travel * v.max(zero), bottom - travel * v.min(zero));
        self.fill(cx - 1.5, ya, 3.0, yb - ya, 1.5, accent);
        let cy = bottom - travel * v;
        self.fill(cx - 12.0, cy - 6.5, 24.0, 15.0, 3.0, Color32::from_black_alpha(110));
        let cap = mix(Color32::from_rgb(66, 61, 92), self.theme.text, if hot { 0.2 } else { 0.0 });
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
            let c = if on { self.theme.well } else { self.theme.dim };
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

    fn button(&mut self, id: impl std::hash::Hash, x: f32, y: f32, w: f32, h: f32, param: usize) -> bool {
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
            let base = if *black { self.theme.well } else { Color32::from_rgb(198, 190, 214) };
            let c = if pressed == Some(*key) { self.theme.accent } else { base };
            self.painter.rect_filled(*rect, self.s(2.0), c);
        }
    }
}
