//! Duskmoth: an original six-voice polysynth in the one-oscillator, warm-ladder tradition.
use shared::nih_plug::prelude::*;
use shared::plugin::{Instrument, Synth};

pub mod engine;
mod face;
pub mod params;
pub mod presets;

pub struct Duskmoth(pub engine::Engine);
pub type DuskmothPlugin = Synth<Duskmoth>;

impl Instrument for Duskmoth {
    const NAME: &'static str = "Duskmoth";
    const CLAP_ID: &'static str = "io.github.paolosupernova.duskmoth";
    const VST3_ID: [u8; 16] = *b"PSnvDuskmothSyn1";
    const DESCRIPTION: &'static str = "Six-voice virtual analogue polysynth";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const PARAMS: &'static [shared::bank::Def] = &params::PARAMS;
    const PRESETS: &'static [shared::bank::Preset] = presets::PRESETS;
    const PANEL_SIZE: (u32, u32) = (1144, 704);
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
        for (i, o) in out.iter_mut().take(engine::VOICES).enumerate() {
            *o = self.0.level(i);
        }
    }
    fn draw(panel: &mut shared::panel::Panel) {
        face::draw(panel)
    }
}

nih_export_clap!(DuskmothPlugin);
nih_export_vst3!(DuskmothPlugin);
