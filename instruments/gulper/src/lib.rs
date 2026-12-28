//! Gulper: an original two-oscillator mono synth with modulators, a 32-step sequencer and effects.
use shared::nih_plug::prelude::*;
use shared::plugin::{Instrument, Synth};

pub mod engine;
mod face;
pub mod params;
pub mod presets;

pub struct Gulper(pub engine::Engine);
pub type GulperPlugin = Synth<Gulper>;

impl Instrument for Gulper {
    const NAME: &'static str = "Gulper";
    const CLAP_ID: &'static str = "io.github.paolosupernova.gulper";
    const VST3_ID: [u8; 16] = *b"PSnvGulperSynth1";
    const DESCRIPTION: &'static str = "Monophonic virtual analogue synth with a step sequencer and effects";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const PARAMS: &'static [shared::bank::Def] = &params::PARAMS;
    const PRESETS: &'static [shared::bank::Preset] = presets::PRESETS;
    const PANEL_SIZE: (u32, u32) = (1180, 820);
    const THEME: shared::panel::Theme = face::THEME;

    fn new(sr: f32) -> Self {
        Self(engine::Engine::new(sr))
    }
    fn params_mut(&mut self) -> &mut [f32] {
        &mut self.0.p
    }
    fn note_on(&mut self, key: u8, velocity: f32) {
        self.0.note_on(key, velocity)
    }
    fn note_off(&mut self, key: u8) {
        self.0.note_off(key)
    }
    fn bend(&mut self, v: f32) {
        self.0.bend(v)
    }
    fn pressure(&mut self, v: f32) {
        self.0.pressure(v)
    }
    fn control(&mut self, cc: u8, v: f32) {
        self.0.control(cc, v)
    }
    fn tempo(&mut self, bpm: f32) {
        self.0.bpm = bpm;
    }
    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.0.render(left, right)
    }
    fn lamps(&self, out: &mut [f32; 8]) {
        *out = self.0.lamps();
    }
    fn draw(panel: &mut shared::panel::Panel) {
        face::draw(panel)
    }
}

nih_export_clap!(GulperPlugin);
nih_export_vst3!(GulperPlugin);
