//! Every control on the panel. Ids are permanent, see `shared::bank`.
use shared::bank::{Kind, Kind::*};

/// Envelope times run 0.5 ms to 5 s
pub const TIME: (f32, f32) = (0.0005, 10000.0);
pub const LFO: (f32, f32) = (0.03, 10000.0);
pub const CUT: (f32, f32) = (18.0, 1000.0);
pub const TONE: (f32, f32) = (300.0, 60.0);
const T: Kind = Exp(TIME.0, TIME.1, "s");

const SHAPES: Kind = Choice(&["Triangle", "Ramp", "Saw", "Square", "Random"]);
const START: Kind = Choice(&["Free", "Restart"]);
const TRIG: Kind = Choice(&["Retrig", "Legato"]);
const HOLDS: Kind = Choice(&["Gate", "Latch"]);
const SOURCES: Kind = Choice(&[
    "None", "Env", "Amp env", "LFO", "Random", "Osc", "Sub", "Noise", "Velocity", "Key", "Wheel",
]);

/// Patch bay outputs, in the order of the source list
pub mod source {
    pub const NONE: usize = 0;
    pub const ENV: usize = 1;
    pub const AMP: usize = 2;
    pub const LFO: usize = 3;
    pub const RANDOM: usize = 4;
    pub const OSC: usize = 5;
    pub const SUB: usize = 6;
    pub const NOISE: usize = 7;
    pub const VELOCITY: usize = 8;
    pub const KEY: usize = 9;
    pub const WHEEL: usize = 10;
    pub const COUNT: usize = 11;
}
/// Patch bay inputs, as offsets from `SRC00` and `AMT00`
pub mod input {
    pub const PITCH: usize = 0;
    pub const WAVE: usize = 1;
    pub const WIDTH: usize = 2;
    pub const SUBS: usize = 3;
    pub const CUTOFF: usize = 4;
    pub const RESO: usize = 5;
    pub const GRIT: usize = 6;
    pub const LEVEL: usize = 7;
    pub const LFORATE: usize = 8;
    pub const DECAY: usize = 9;
    pub const COUNT: usize = 10;
}

shared::param_table! {
    WAVE "wave" "Osc Wave" "WAVE" Pct, 0.0;
    WIDTH "width" "Pulse Width" "WIDTH" Pct, 0.0;
    TUNE "tune" "Osc Tune" "TUNE" Int(-12, 12), 0.0;
    LEVEL "level" "Osc Level" "LEVEL" Pct, 0.75;
    SUB1 "sub1" "Sub 1 Level" "SUB -1" Pct, 0.5;
    SUB2 "sub2" "Sub 2 Level" "SUB -2" Pct, 0.0;
    NOISE "noise" "Noise Level" "NOISE" Pct, 0.0;
    GLIDE "glide" "Glide" "GLIDE" Pct, 0.0;
    CUTOFF "cutoff" "Filter Cutoff" "CUTOFF" Exp(CUT.0, CUT.1, "Hz"), 0.38;
    RESO "reso" "Filter Resonance" "RESO" Pct, 0.3;
    ENVCUT "envcut" "Env to Cutoff" "ENV" BiPct, 0.45;
    LFOCUT "lfocut" "LFO to Cutoff" "LFO" BiPct, 0.0;
    TRACK "track" "Filter Key Track" "TRACK" Pct, 0.4;
    DRIVE "drive" "Filter Drive" "DRIVE" Pct, 0.3;
    ATTACK "attack" "Env Attack" "ATT" T, 0.05;
    DECAY "decay" "Env Decay" "DEC" T, 0.66;
    SUSTAIN "sustain" "Env Sustain" "SUS" Pct, 0.1;
    RELEASE "release" "Env Release" "REL" T, 0.6;
    AMPATT "ampatt" "Amp Attack" "ATT" T, 0.12;
    AMPREL "amprel" "Amp Release" "REL" T, 0.55;
    LFORATE "lforate" "LFO Rate" "RATE" Exp(LFO.0, LFO.1, "Hz"), 0.5;
    LFOSHAPE "lfoshape" "LFO Shape" "SHAPE" SHAPES, 0.0;
    LFOSTART "lfostart" "LFO Start" "START" START, 0.0;
    GRIT "grit" "Grit Amount" "GRIT" Pct, 0.2;
    GRITTONE "tone" "Grit Tone" "TONE" Exp(TONE.0, TONE.1, "Hz"), 0.75;
    BLEND "blend" "Grit Blend" "BLEND" Pct, 0.5;
    VELAMP "velamp" "Velocity to Amp" "VEL AMP" Pct, 0.4;
    VELCUT "velcut" "Velocity to Cutoff" "VEL CUT" Pct, 0.25;
    AGE "age" "Age" "AGE" Pct, 0.25;
    VOLUME "volume" "Volume" "VOLUME" Pct, 0.7;
    TRIGGER "trigger" "Trigger Mode" "TRIGGER" TRIG, 1.0;
    HOLDING "holding" "Key Hold" "HOLD" HOLDS, 0.0;
    OCTAVE "octave" "Octave" "OCT" Int(-2, 2), 0.0;
    BEND "bend" "Bend Range" "BEND" Int(0, 12), 2.0;
    SRC00 "src_pitch" "Patch Pitch Source" "SOURCE" SOURCES, 0.0;
    SRC01 "src_wave" "Patch Wave Source" "SOURCE" SOURCES, 0.0;
    SRC02 "src_width" "Patch Width Source" "SOURCE" SOURCES, 0.0;
    SRC03 "src_subs" "Patch Subs Source" "SOURCE" SOURCES, 0.0;
    SRC04 "src_cutoff" "Patch Cutoff Source" "SOURCE" SOURCES, 0.0;
    SRC05 "src_reso" "Patch Reso Source" "SOURCE" SOURCES, 0.0;
    SRC06 "src_grit" "Patch Grit Source" "SOURCE" SOURCES, 0.0;
    SRC07 "src_level" "Patch Level Source" "SOURCE" SOURCES, 0.0;
    SRC08 "src_lforate" "Patch LFO rate Source" "SOURCE" SOURCES, 0.0;
    SRC09 "src_decay" "Patch Env decay Source" "SOURCE" SOURCES, 0.0;
    AMT00 "amt_pitch" "Patch Pitch Amount" "" BiPct, 0.0;
    AMT01 "amt_wave" "Patch Wave Amount" "" BiPct, 0.0;
    AMT02 "amt_width" "Patch Width Amount" "" BiPct, 0.0;
    AMT03 "amt_subs" "Patch Subs Amount" "" BiPct, 0.0;
    AMT04 "amt_cutoff" "Patch Cutoff Amount" "" BiPct, 0.0;
    AMT05 "amt_reso" "Patch Reso Amount" "" BiPct, 0.0;
    AMT06 "amt_grit" "Patch Grit Amount" "" BiPct, 0.0;
    AMT07 "amt_level" "Patch Level Amount" "" BiPct, 0.0;
    AMT08 "amt_lforate" "Patch LFO rate Amount" "" BiPct, 0.0;
    AMT09 "amt_decay" "Patch Env decay Amount" "" BiPct, 0.0;
}
