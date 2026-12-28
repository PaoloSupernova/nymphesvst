//! Table-driven parameters: an instrument describes its controls as a static array.
//!
//! `id` is what projects and presets are stored under. Never rename or reuse one after release;
//! new parameters can be added anywhere and old projects load them at their default.
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub enum Kind {
    /// 0..1 shown as a percentage
    Pct,
    /// -1..1 shown as a percentage
    BiPct,
    /// 0..1 mapped to `a * b^v` in the given unit ("Hz" or "s")
    Exp(f32, f32, &'static str),
    /// Whole numbers, inclusive
    Int(i32, i32),
    Choice(&'static [&'static str]),
}

pub struct Def {
    pub id: &'static str,
    /// Name shown in the host's automation list
    pub name: &'static str,
    /// Short caption printed on the panel
    pub label: &'static str,
    pub kind: Kind,
    pub default: f32,
}

pub struct Preset {
    pub name: &'static str,
    /// (parameter index, plain value); anything left out takes its default
    pub values: &'static [(usize, f32)],
    /// Values for consecutive parameters from an index on, handy for step patterns
    pub runs: &'static [(usize, &'static [f32])],
}

pub enum Slot {
    F(FloatParam),
    I(IntParam),
}

pub struct Bank {
    pub defs: &'static [Def],
    /// Hosts hold pointers into this, so it must never be resized.
    slots: Box<[Slot]>,
    pub editor: Arc<EguiState>,
}

fn show_exp(x: f32, unit: &str) -> String {
    match unit {
        "Hz" if x >= 1000.0 => format!("{:.2} kHz", x / 1000.0),
        "s" if x < 1.0 => format!("{:.0} ms", x * 1000.0),
        _ if x < 10.0 => format!("{x:.2} {unit}"),
        _ => format!("{x:.0} {unit}"),
    }
}
fn number(s: &str) -> Option<f32> {
    let s = s.trim();
    let end = s.find(|c: char| !(c.is_ascii_digit() || "+-.".contains(c))).unwrap_or(s.len());
    s[..end].parse().ok()
}

impl Bank {
    pub fn new(defs: &'static [Def], size: (u32, u32)) -> Self {
        let slots = defs
            .iter()
            .map(|d| match d.kind {
                Kind::Pct | Kind::BiPct => {
                    let min = if matches!(d.kind, Kind::BiPct) { -1.0 } else { 0.0 };
                    Slot::F(
                        FloatParam::new(d.name, d.default, FloatRange::Linear { min, max: 1.0 })
                            .with_value_to_string(Arc::new(|v| format!("{:.1} %", v * 100.0)))
                            .with_string_to_value(Arc::new(|s| number(s).map(|x| x / 100.0))),
                    )
                }
                Kind::Exp(a, b, unit) => Slot::F(
                    FloatParam::new(d.name, d.default, FloatRange::Linear { min: 0.0, max: 1.0 })
                        .with_value_to_string(Arc::new(move |v| show_exp(a * b.powf(v), unit)))
                        .with_string_to_value(Arc::new(move |s| {
                            let l = s.to_ascii_lowercase();
                            let m = if l.contains('k') {
                                1000.0
                            } else if l.contains("ms") {
                                0.001
                            } else {
                                1.0
                            };
                            let x = number(s)? * m;
                            (x > 0.0).then(|| ((x / a).ln() / b.ln()).clamp(0.0, 1.0))
                        })),
                ),
                Kind::Int(min, max) => Slot::I(IntParam::new(
                    d.name,
                    d.default as i32,
                    IntRange::Linear { min, max },
                )),
                Kind::Choice(names) => Slot::I(
                    IntParam::new(
                        d.name,
                        d.default as i32,
                        IntRange::Linear { min: 0, max: names.len() as i32 - 1 },
                    )
                    .with_value_to_string(Arc::new(move |v| {
                        names[(v.max(0) as usize).min(names.len() - 1)].to_string()
                    }))
                    .with_string_to_value(Arc::new(move |s| {
                        names.iter().position(|n| n.eq_ignore_ascii_case(s.trim())).map(|i| i as i32)
                    })),
                ),
            })
            .collect();
        Self { defs, slots, editor: EguiState::from_size(size.0, size.1) }
    }

    pub fn value(&self, i: usize) -> f32 {
        match &self.slots[i] {
            Slot::F(p) => p.value(),
            Slot::I(p) => p.value() as f32,
        }
    }
    pub fn normalized(&self, i: usize) -> f32 {
        match &self.slots[i] {
            Slot::F(p) => p.unmodulated_normalized_value(),
            Slot::I(p) => p.unmodulated_normalized_value(),
        }
    }
    pub fn text(&self, i: usize) -> String {
        match &self.slots[i] {
            Slot::F(p) => p.to_string(),
            Slot::I(p) => p.to_string(),
        }
    }
    pub fn begin(&self, s: &ParamSetter, i: usize) {
        match &self.slots[i] {
            Slot::F(p) => s.begin_set_parameter(p),
            Slot::I(p) => s.begin_set_parameter(p),
        }
    }
    pub fn end(&self, s: &ParamSetter, i: usize) {
        match &self.slots[i] {
            Slot::F(p) => s.end_set_parameter(p),
            Slot::I(p) => s.end_set_parameter(p),
        }
    }
    pub fn set_normalized(&self, s: &ParamSetter, i: usize, v: f32) {
        match &self.slots[i] {
            Slot::F(p) => s.set_parameter_normalized(p, v),
            Slot::I(p) => s.set_parameter_normalized(p, v),
        }
    }
    /// A complete gesture to a plain value
    pub fn set(&self, s: &ParamSetter, i: usize, v: f32) {
        self.begin(s, i);
        match &self.slots[i] {
            Slot::F(p) => s.set_parameter(p, v),
            Slot::I(p) => s.set_parameter(p, v.round() as i32),
        }
        self.end(s, i);
    }
    pub fn load(&self, s: &ParamSetter, preset: &Preset) {
        for i in 0..self.defs.len() {
            let v = preset_value(self.defs, preset, i);
            if (self.value(i) - v).abs() > 1e-6 {
                self.set(s, i, v);
            }
        }
    }
    pub fn matches(&self, preset: &Preset) -> bool {
        (0..self.defs.len()).all(|i| (self.value(i) - preset_value(self.defs, preset, i)).abs() < 1e-3)
    }
}

pub fn preset_value(defs: &[Def], preset: &Preset, i: usize) -> f32 {
    let run = || preset.runs.iter().find_map(|(at, vals)| vals.get(i.checked_sub(*at)?).copied());
    preset.values.iter().find(|v| v.0 == i).map(|v| v.1).or_else(run).unwrap_or(defs[i].default)
}

// SAFETY: the pointers target `slots`, which is boxed, never resized, and lives as long as the
// `Arc<Bank>` handed to the host wrapper.
unsafe impl Params for Bank {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        self.defs
            .iter()
            .zip(self.slots.iter())
            .map(|(d, s)| {
                let ptr = match s {
                    Slot::F(p) => p.as_ptr(),
                    Slot::I(p) => p.as_ptr(),
                };
                (d.id.to_string(), ptr, String::new())
            })
            .collect()
    }
    fn serialize_fields(&self) -> BTreeMap<String, String> {
        let (w, h) = self.editor.size();
        BTreeMap::from([("panel-size".to_string(), format!("{w}x{h}"))])
    }
    fn deserialize_fields(&self, fields: &BTreeMap<String, String>) {
        let size = fields.get("panel-size").and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))
        });
        if let Some((w @ 200..=8000, h @ 100..=8000)) = size {
            use nih_plug::params::persist::PersistentField;
            if let Some(state) = Arc::into_inner(EguiState::from_size(w, h)) {
                self.editor.set(state);
            }
        }
    }
}

/// Declares an instrument's controls: an index constant for each, plus `PARAMS` and `COUNT`.
/// Rows read: CONSTANT "id" "Host name" "PANEL LABEL" Kind, default;
#[macro_export]
macro_rules! param_table {
    ($($k:ident $id:literal $name:literal $label:literal $kind:expr, $def:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(usize)]
        enum Index { $($k),*, COUNT }
        $(pub const $k: usize = Index::$k as usize;)*
        pub const COUNT: usize = Index::COUNT as usize;
        pub static PARAMS: [$crate::bank::Def; COUNT] = [$($crate::bank::Def {
            id: $id, name: $name, label: $label, kind: $kind, default: $def,
        }),*];
    };
}
