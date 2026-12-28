use crate::params::*;
use shared::bank::Preset;

/// Cables read `INPUT < SOURCE amount`
macro_rules! preset {
    ($name:literal $($k:ident $v:expr),* $(; $($i:ident < $s:ident $a:expr),*)?) => {
        Preset {
            name: $name,
            values: &[$(($k, $v),)* $($((SRC00 + input::$i, source::$s as f32), (AMT00 + input::$i, $a)),*)?],
            runs: &[],
        }
    };
}
pub static PRESETS: &[Preset] = &[
    preset!("Low Tide"),
    preset!("Wet Sand" WAVE 1.0, WIDTH 0.3, SUB1 0.7, CUTOFF 0.33, RESO 0.55, ENVCUT 0.5, DECAY 0.6, SUSTAIN 0.0, GRIT 0.35),
    preset!("Undertow" LEVEL 0.35, SUB1 0.6, SUB2 0.7, CUTOFF 0.3, RESO 0.1, ENVCUT 0.15, GRIT 0.15, AMPREL 0.62, GLIDE 0.3, VOLUME 0.75),
    preset!("Harbour Growl" WAVE 0.4, CUTOFF 0.36, RESO 0.6, DRIVE 0.7, GRIT 0.55, BLEND 0.75, LFOCUT 0.35, LFORATE 0.58, ENVCUT 0.2, VOLUME 0.62),
    preset!("Acid Mud" WAVE 0.0, SUB1 0.0, CUTOFF 0.3, RESO 0.86, ENVCUT 0.52, DECAY 0.6, SUSTAIN 0.0, GLIDE 0.25, GRIT 0.45, BLEND 0.7, VELCUT 0.6, VOLUME 0.75),
    preset!("Pebble Pluck" WAVE 0.8, WIDTH 0.5, SUB1 0.3, CUTOFF 0.25, ENVCUT 0.6, DECAY 0.52, SUSTAIN 0.0, RELEASE 0.52, AMPREL 0.58, TRIGGER 0.0, VOLUME 0.8),
    preset!("Rubber Boot" WAVE 1.0, SUB1 0.4, CUTOFF 0.24, RESO 0.7, ENVCUT 0.45, ATTACK 0.35, DECAY 0.55, SUSTAIN 0.0, TRACK 0.7, VOLUME 0.85),
    preset!("Slow Dredger" WAVE 0.5, SUB2 0.6, LFOCUT 0.4, LFORATE 0.3, CUTOFF 0.42, RESO 0.45, GRIT 0.4, SUSTAIN 0.7, HOLDING 1.0, VOLUME 0.6;
        WIDTH < LFO 0.6),
    preset!("Rope Wobble" WAVE 0.2, CUTOFF 0.38, RESO 0.5, ENVCUT 0.0, LFOCUT 0.6, LFORATE 0.63, LFOSTART 1.0, GRIT 0.35, SUB1 0.7, VOLUME 0.62;
        LFORATE < WHEEL 0.4),
    preset!("Broken Winch" WAVE 0.6, CUTOFF 0.45, RESO 0.4, GRIT 0.7, BLEND 0.8, TRIGGER 0.0, SUSTAIN 0.2, VOLUME 0.6;
        PITCH < OSC 0.45, CUTOFF < SUB 0.3, GRIT < ENV 0.3),
    preset!("Kick and Tail" WAVE 0.0, LEVEL 0.0, SUB1 0.9, CUTOFF 0.5, ENVCUT 0.2, DECAY 0.45, SUSTAIN 0.0, AMPATT 0.0, AMPREL 0.72, TRIGGER 0.0, GRIT 0.3, VOLUME 0.75;
        PITCH < ENV 0.9),
    preset!("Sandstorm" LEVEL 0.3, NOISE 0.8, CUTOFF 0.48, RESO 0.7, LFOSHAPE 4.0, LFORATE 0.68, LFOCUT 0.4, GRIT 0.4, SUSTAIN 0.6, VOLUME 0.62),
    preset!("Whistling Post" LEVEL 0.0, SUB1 0.12, CUTOFF 0.55, RESO 1.0, TRACK 1.0, ENVCUT 0.0, VELCUT 0.0, GRIT 0.0, BLEND 0.0, AMPATT 0.45, GLIDE 0.35, VOLUME 0.7;
        CUTOFF < LFO 0.02),
    preset!("Machine Lugger" WAVE 1.0, WIDTH 0.7, SUB1 0.6, CUTOFF 0.35, RESO 0.65, DRIVE 0.6, GRIT 0.6, BLEND 0.7, LFOSHAPE 3.0, LFORATE 0.66, LFOSTART 1.0, SUSTAIN 0.4, VOLUME 0.62;
        LEVEL < LFO -0.7, CUTOFF < RANDOM 0.25, DECAY < VELOCITY -0.3),
];
