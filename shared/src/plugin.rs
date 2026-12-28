//! Generic plugin wrapper: turns any `Instrument` into a VST3 and CLAP plugin.
use crate::bank::{Bank, Def, Preset};
use crate::panel::{self, Panel, Theme, UiState};
use nih_plug::prelude::*;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub trait Instrument: Send + 'static {
    const NAME: &'static str;
    /// Fixed for the life of the instrument: hosts find the plugin in old projects by these.
    const CLAP_ID: &'static str;
    const VST3_ID: [u8; 16];
    const DESCRIPTION: &'static str;
    const VERSION: &'static str;
    const PARAMS: &'static [Def];
    const PRESETS: &'static [Preset];
    const PANEL_SIZE: (u32, u32);
    const THEME: Theme;

    fn new(sample_rate: f32) -> Self;
    /// Current parameter values, in table order
    fn params_mut(&mut self) -> &mut [f32];
    fn note_on(&mut self, key: u8, velocity: f32);
    fn note_off(&mut self, key: u8);
    /// -1..1
    fn bend(&mut self, v: f32);
    fn pressure(&mut self, v: f32);
    /// Controller number, 0..1
    fn control(&mut self, cc: u8, v: f32);
    /// Finger movement on the panel's pads, -1..1 each way
    fn pad(&mut self, _x: f32, _y: f32) {}
    /// Host tempo in beats per minute, sent before each block
    fn tempo(&mut self, _bpm: f32) {}
    /// Whether the host is playing and its song position in beats, sent before each block
    fn transport(&mut self, _playing: bool, _beat: f64) {}
    fn render(&mut self, left: &mut [f32], right: &mut [f32]);
    /// Per-voice level for the panel's lamps
    fn lamps(&self, out: &mut [f32; 8]);
    fn draw(panel: &mut Panel);
}

/// Lock-free traffic between the panel and the audio thread
#[derive(Default)]
pub struct Link {
    pub lamps: [AtomicF32; 8],
    /// Bitset of keys held on the panel's keyboard
    pub keys: [AtomicU64; 2],
    /// How far a finger has slid across a pad, -1..1 each way
    pub pad: [AtomicF32; 2],
}

pub struct Synth<I: Instrument> {
    params: Arc<Bank>,
    link: Arc<Link>,
    engine: I,
    ui_keys: [u64; 2],
}

impl<I: Instrument> Default for Synth<I> {
    fn default() -> Self {
        Self {
            params: Arc::new(Bank::new(I::PARAMS, I::PANEL_SIZE)),
            link: Arc::default(),
            engine: I::new(44100.0),
            ui_keys: [0; 2],
        }
    }
}

impl<I: Instrument> Synth<I> {
    fn load_params(&mut self) {
        for (i, p) in self.engine.params_mut().iter_mut().enumerate() {
            *p = self.params.value(i);
        }
    }
    fn event(&mut self, e: NoteEvent<()>) {
        match e {
            NoteEvent::NoteOn { note, velocity, .. } => self.engine.note_on(note, velocity),
            NoteEvent::NoteOff { note, .. } => self.engine.note_off(note),
            NoteEvent::MidiPitchBend { value, .. } => self.engine.bend(value * 2.0 - 1.0),
            NoteEvent::MidiChannelPressure { pressure, .. } => self.engine.pressure(pressure),
            NoteEvent::MidiCC { cc, value, .. } => self.engine.control(cc, value),
            _ => {}
        }
    }
    fn panel_keys(&mut self) {
        for w in 0..2 {
            // closing the panel lets go of whatever it was holding
            let open = self.params.editor.is_open();
            let now = if open { self.link.keys[w].load(Ordering::Relaxed) } else { 0 };
            let mut changed = now ^ self.ui_keys[w];
            while changed != 0 {
                let bit = changed.trailing_zeros();
                changed &= changed - 1;
                let key = (w as u32 * 64 + bit) as u8;
                if now >> bit & 1 == 1 {
                    self.engine.note_on(key, 0.8)
                } else {
                    self.engine.note_off(key)
                }
            }
            self.ui_keys[w] = now;
        }
        let [x, y] = [0, 1].map(|i| self.link.pad[i].load(Ordering::Relaxed));
        self.engine.pad(x, y);
    }
}

impl<I: Instrument> Plugin for Synth<I> {
    const NAME: &'static str = I::NAME;
    const VENDOR: &'static str = "PaoloSupernova";
    const URL: &'static str = "https://github.com/PaoloSupernova/nymphesvst";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = I::VERSION;
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }
    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let (bank, link) = (self.params.clone(), self.link.clone());
        nih_plug_egui::create_egui_editor(
            self.params.editor.clone(),
            UiState::default(),
            |ctx, _| panel::install_fonts(ctx),
            move |ctx, setter, state| panel::show::<I>(ctx, setter, state, &bank, &link),
        )
    }
    fn initialize(
        &mut self,
        _: &AudioIOLayout,
        config: &BufferConfig,
        _: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine = I::new(config.sample_rate);
        self.ui_keys = [0; 2];
        self.load_params();
        true
    }
    fn reset(&mut self) {
        self.engine.control(120, 1.0);
    }
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        ctx: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.load_params();
        if let Some(bpm) = ctx.transport().tempo {
            self.engine.tempo(bpm as f32);
        }
        let t = ctx.transport();
        self.engine.transport(t.playing, t.pos_beats().unwrap_or(0.0));
        self.panel_keys();
        let n = buffer.samples();
        let [left, right] = buffer.as_slice() else {
            return ProcessStatus::Error("stereo output expected");
        };
        let mut at = 0;
        while let Some(e) = ctx.next_event() {
            let t = (e.timing() as usize).clamp(at, n);
            self.engine.render(&mut left[at..t], &mut right[at..t]);
            at = t;
            self.event(e);
        }
        self.engine.render(&mut left[at..n], &mut right[at..n]);
        let mut lamps = [0.0; 8];
        self.engine.lamps(&mut lamps);
        for (a, v) in self.link.lamps.iter().zip(lamps) {
            a.store(v, Ordering::Relaxed);
        }
        // the reverb tail and panel keyboard need process calls to keep coming
        ProcessStatus::KeepAlive
    }
}

impl<I: Instrument> ClapPlugin for Synth<I> {
    const CLAP_ID: &'static str = I::CLAP_ID;
    const CLAP_DESCRIPTION: Option<&'static str> = Some(I::DESCRIPTION);
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo];
}
impl<I: Instrument> Vst3Plugin for Synth<I> {
    const VST3_CLASS_ID: [u8; 16] = I::VST3_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth, Vst3SubCategory::Stereo];
}
