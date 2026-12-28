use crate::params::*;
use shared::bank::Preset;

macro_rules! preset {
    ($name:literal $($k:ident $v:expr),*) => { Preset { name: $name, values: &[$(($k, $v)),*], runs: &[] } };
}
pub static PRESETS: &[Preset] = &[
    preset!("First Light"),
    preset!("Lamp Glass Pad" WAVE 0.42, SUB 0.35, DETUNE 0.45, MODE 2.0, CUTOFF 0.42, RESO 0.1, ENVAMT 0.22, A1 0.74, D1 0.8, S1 0.5, R1 0.8, A2 0.72, S2 0.9, R2 0.82, L2RATE 0.22, L2CUT 0.1, SIZE 0.85, DECAY 0.7, MIX 0.5, AGE 0.45, SPREAD 0.8),
    preset!("Paper Wings" WAVE 0.8, WIDTH 0.25, SUB 0.1, L2WIDTH 0.45, L2RATE 0.3, CUTOFF 0.6, RESO 0.12, ENVAMT 0.18, A2 0.55, A1 0.5, R2 0.74, HIPASS 0.45, MIX 0.4, DECAY 0.6, SPREAD 0.8, VOLUME 0.93),
    preset!("Cellar Bass" MODE 5.0, OCTAVE -1.0, WAVE 0.55, SUB 0.75, DRIVE 0.55, CUTOFF 0.3, RESO 0.28, ENVAMT 0.42, A1 0.0, D1 0.55, S1 0.1, A2 0.0, D2 0.7, S2 0.7, R2 0.4, LEGATO 1.0, GLIDE 0.18, MIX 0.0, SPREAD 0.0, VOLUME 0.83),
    preset!("Rust Bass" MODE 4.0, OCTAVE -1.0, WAVE 0.5, SUB 0.5, DETUNE 0.55, DRIVE 0.8, CUTOFF 0.4, RESO 0.35, ENVAMT 0.3, A1 0.0, D1 0.6, S1 0.2, A2 0.0, R2 0.45, MIX 0.06, VOLUME 0.83),
    preset!("Glasshouse Keys" WAVE 0.15, SUB 0.2, CUTOFF 0.48, RESO 0.18, ENVAMT 0.32, A1 0.0, D1 0.68, S1 0.0, A2 0.0, D2 0.82, S2 0.0, R2 0.66, VELCUT 0.5, VELAMP 0.7, MIX 0.35, VOLUME 0.95),
    preset!("Porch Pluck" WAVE 0.6, SUB 0.15, CUTOFF 0.3, RESO 0.4, ENVAMT 0.55, A1 0.0, D1 0.55, S1 0.0, R1 0.55, A2 0.0, D2 0.7, S2 0.0, R2 0.6, HIPASS 0.3, MIX 0.4, DECAY 0.55, VOLUME 1.0),
    preset!("Six Abreast" MODE 3.0, WAVE 0.5, SUB 0.3, DETUNE 0.6, CUTOFF 0.75, RESO 0.1, ENVAMT 0.15, GLIDE 0.3, A2 0.05, R2 0.55, MIX 0.25, SPREAD 0.9, VOLUME 0.87),
    preset!("Kiln Lead" MODE 5.0, WAVE 0.7, WIDTH 0.3, SUB 0.2, DRIVE 0.6, CUTOFF 0.52, RESO 0.45, ENVAMT 0.25, D1 0.7, LEGATO 1.0, GLIDE 0.35, L1RATE 0.56, L1PITCH 0.1, L1FADE 0.35, MIX 0.3, VOLUME 1.0),
    preset!("Ninth Street" CHORD 7.0, WAVE 0.5, SUB 0.0, CUTOFF 0.42, RESO 0.2, ENVAMT 0.35, A1 0.0, D1 0.62, S1 0.15, A2 0.0, D2 0.75, S2 0.3, R2 0.6, MIX 0.35),
    preset!("Fifth Column" CHORD 1.0, MODE 2.0, WAVE 0.65, DETUNE 0.35, CUTOFF 0.5, A2 0.4, R2 0.7, L2CUT 0.2, L2RATE 0.4, MIX 0.35, VOLUME 0.88),
    preset!("Tremor Reed" WAVE 0.9, WIDTH 0.6, SUB 0.0, NOISE 0.05, CUTOFF 0.58, HIPASS 0.4, L2AMP 0.6, L2RATE 0.57, A2 0.4, MIX 0.3, VOLUME 0.88),
    preset!("Filament Bell" WAVE 0.0, SUB 0.0, L1RATE 0.98, L1KEY 1.0, L1PITCH 0.45, CUTOFF 0.7, ENVAMT 0.2, S1 0.0, D1 0.75, A2 0.0, D2 0.85, S2 0.0, R2 0.8, MIX 0.5, DECAY 0.7, SIZE 0.8),
    preset!("Wind at the Sash" OSC 0.0, SUB 0.0, NOISE 0.8, CUTOFF 0.45, RESO 0.8, TRACK 1.0, ENVAMT 0.1, A2 0.75, R2 0.85, L1WAVE 4.0, L1RATE 0.45, L1CUT 0.12, SIZE 0.9, DECAY 0.8, MIX 0.6, VOLUME 1.0),
    preset!("Kick Drum Moth" MODE 5.0, OCTAVE -2.0, WAVE 0.0, SUB 0.0, ENVPITCH 0.85, A1 0.0, D1 0.42, S1 0.0, CUTOFF 0.6, A2 0.0, D2 0.62, S2 0.0, R2 0.6, DRIVE 0.7, AGE 0.0, MIX 0.0, VOLUME 1.0),
    preset!("Slow Eclipse" MODE 1.0, WAVE 0.5, SUB 0.5, DETUNE 0.5, CUTOFF 0.28, RESO 0.5, ENVAMT 0.45, A1 0.88, D1 0.88, S1 0.3, A2 0.7, R2 0.88, HIPASS 0.2, SIZE 1.0, DECAY 0.85, MIX 0.55, AGE 0.6, SPREAD 0.9),
];
