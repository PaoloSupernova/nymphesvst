//! Mirepool: an original two-note drone synth with twin filters, a patch bay and a deep reverb.
use shared::nih_plug::prelude::*;
use shared::plugin::{Instrument, Synth};

pub mod engine;
mod face;
pub mod params;
pub mod presets;

pub struct Mirepool(pub engine::Engine);
pub type MirepoolPlugin = Synth<Mirepool>;

impl Instrument for Mirepool {
    const NAME: &'static str = "Mirepool";
    const CLAP_ID: &'static str = "io.github.paolosupernova.mirepool";
    const VST3_ID: [u8; 16] = *b"PSnvMirepoolSyn1";
    const DESCRIPTION: &'static str = "Duophonic drone and ambient synth with twin filters, a patch bay and reverb";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const PARAMS: &'static [shared::bank::Def] = &params::PARAMS;
    const PRESETS: &'static [shared::bank::Preset] = presets::PRESETS;
    const PANEL_SIZE: (u32, u32) = (1160, 800);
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

nih_export_clap!(MirepoolPlugin);
nih_export_vst3!(MirepoolPlugin);
