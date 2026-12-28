//! Every control on the panel. Ids are permanent, see `shared::bank`.
use shared::bank::{Kind, Kind::*};
use shared::dsp::Reverb;

/// Envelope times run 1 ms to 20 s
pub const TIME: (f32, f32) = (0.001, 20000.0);
pub const LFO: (f32, f32) = (0.02, 10000.0);
pub const CUT: (f32, f32) = (20.0, 900.0);
const T: Kind = Exp(TIME.0, TIME.1, "s");

const ROUTES: Kind = Choice(&["24 dB low", "Band", "Parallel", "Split L/R"]);
const LOOPS: Kind = Choice(&["Gate", "Loop"]);
const KEYING: Kind = Choice(&["Duo", "Mono", "Drone"]);
const TRIG: Kind = Choice(&["Retrig", "Legato"]);
const SOURCES: Kind = Choice(&[
    "None", "Env 1", "Env 2", "Env 3", "LFO", "Random", "Osc A", "Osc B", "Noise", "Velocity", "Key",
    "Wheel", "Reverb",
]);

/// Patch bay outputs, in the order of the source list
pub mod source {
    pub const NONE: usize = 0;
    pub const ENV1: usize = 1;
    pub const ENV2: usize = 2;
    pub const ENV3: usize = 3;
    pub const LFO: usize = 4;
    pub const RANDOM: usize = 5;
    pub const OSCA: usize = 6;
    pub const OSCB: usize = 7;
    pub const NOISE: usize = 8;
    pub const VELOCITY: usize = 9;
    pub const KEY: usize = 10;
    pub const WHEEL: usize = 11;
    pub const REVERB: usize = 12;
    pub const COUNT: usize = 13;
}
/// Patch bay inputs, as offsets from `SRC00` and `AMT00`
pub mod input {
    pub const PITCHA: usize = 0;
    pub const PITCHB: usize = 1;
    pub const WAVEA: usize = 2;
    pub const WAVEB: usize = 3;
    pub const WIDTH: usize = 4;
    pub const CUT1: usize = 5;
    pub const CUT2: usize = 6;
    pub const RESO: usize = 7;
    pub const LEVEL: usize = 8;
    pub const LFORATE: usize = 9;
    pub const REVERB: usize = 10;
    pub const PAN: usize = 11;
    pub const COUNT: usize = 12;
}

shared::param_table! {
    WAVEA "wavea" "Osc A Wave" "WAVE A" Pct, 0.5;
    WAVEB "waveb" "Osc B Wave" "WAVE B" Pct, 0.5;
    WIDTH "width" "Pulse Width" "WIDTH" Pct, 0.0;
    TUNEB "tuneb" "Osc B Tune" "TUNE B" Int(-24, 24), 0.0;
    FINEB "fineb" "Osc B Fine" "FINE B" BiPct, 0.07;
    LEVELA "levela" "Osc A Level" "LEVEL A" Pct, 0.7;
    LEVELB "levelb" "Osc B Level" "LEVEL B" Pct, 0.7;
    NOISE "noise" "Noise Level" "NOISE" Pct, 0.0;
    GLIDE "glide" "Glide" "GLIDE" Pct, 0.0;
    ROUTE "route" "Filter Routing" "ROUTE" ROUTES, 0.0;
    CUT1 "cut1" "Filter 1 Cutoff" "CUT 1" Exp(CUT.0, CUT.1, "Hz"), 0.42;
    RESO1 "reso1" "Filter 1 Resonance" "RESO 1" Pct, 0.2;
    CUT2 "cut2" "Filter 2 Cutoff" "CUT 2" Exp(CUT.0, CUT.1, "Hz"), 0.48;
    RESO2 "reso2" "Filter 2 Resonance" "RESO 2" Pct, 0.2;
    TRACK "track" "Filter Key Track" "TRACK" Pct, 0.4;
    DRIVE "drive" "Mixer Drive" "DRIVE" Pct, 0.25;
    RISE1 "rise1" "Env 1 Rise" "RISE" T, 0.35;
    HOLD1 "hold1" "Env 1 Hold" "HOLD" Pct, 0.9;
    FALL1 "fall1" "Env 1 Fall" "FALL" T, 0.7;
    LOOP1 "loop1" "Env 1 Mode" "MODE" LOOPS, 0.0;
    RISE2 "rise2" "Env 2 Rise" "RISE" T, 0.3;
    HOLD2 "hold2" "Env 2 Hold" "HOLD" Pct, 0.3;
    FALL2 "fall2" "Env 2 Fall" "FALL" T, 0.7;
    LOOP2 "loop2" "Env 2 Mode" "MODE" LOOPS, 0.0;
    RISE3 "rise3" "Env 3 Rise" "RISE" T, 0.7;
    HOLD3 "hold3" "Env 3 Hold" "HOLD" Pct, 0.0;
    FALL3 "fall3" "Env 3 Fall" "FALL" T, 0.75;
    LOOP3 "loop3" "Env 3 Mode" "MODE" LOOPS, 1.0;
    LFORATE "lforate" "LFO Rate" "RATE" Exp(LFO.0, LFO.1, "Hz"), 0.35;
    LFOSKEW "lfoskew" "LFO Skew" "SKEW" BiPct, 0.0;
    KEYS "keying" "Key Mode" "KEYS" KEYING, 0.0;
    TRIGGER "trigger" "Trigger Mode" "TRIGGER" TRIG, 0.0;
    OCTAVE "octave" "Octave" "OCT" Int(-2, 2), 0.0;
    BEND "bend" "Bend Range" "BEND" Int(0, 12), 2.0;
    VELAMP "velamp" "Velocity to Amp" "VEL AMP" Pct, 0.3;
    AGE "age" "Age" "AGE" Pct, 0.35;
    VOLUME "volume" "Volume" "VOLUME" Pct, 0.7;
    PRE "pre" "Reverb Pre-delay" "PRE" Exp(0.001, 250.0, "s"), 0.4;
    SIZE "size" "Reverb Size" "SIZE" Pct, 0.75;
    DECAY "decay" "Reverb Decay" "DECAY" Exp(Reverb::DECAY.0, Reverb::DECAY.1, "s"), 0.6;
    TONE "tone" "Reverb Tone" "TONE" Exp(800.0, 20.0, "Hz"), 0.5;
    SWIRL "swirl" "Reverb Swirl" "SWIRL" Pct, 0.4;
    MIX "mix" "Reverb Mix" "MIX" Pct, 0.4;
    SRC00 "src_pitcha" "Patch Pitch A Source" "SOURCE" SOURCES, 0.0;
    SRC01 "src_pitchb" "Patch Pitch B Source" "SOURCE" SOURCES, 0.0;
    SRC02 "src_wavea" "Patch Wave A Source" "SOURCE" SOURCES, 0.0;
    SRC03 "src_waveb" "Patch Wave B Source" "SOURCE" SOURCES, 0.0;
    SRC04 "src_width" "Patch Width Source" "SOURCE" SOURCES, 0.0;
    SRC05 "src_cut1" "Patch Cutoff 1 Source" "SOURCE" SOURCES, 2.0;
    SRC06 "src_cut2" "Patch Cutoff 2 Source" "SOURCE" SOURCES, 2.0;
    SRC07 "src_reso" "Patch Reso Source" "SOURCE" SOURCES, 0.0;
    SRC08 "src_level" "Patch Level Source" "SOURCE" SOURCES, 0.0;
    SRC09 "src_lforate" "Patch LFO rate Source" "SOURCE" SOURCES, 0.0;
    SRC10 "src_reverb" "Patch Reverb Source" "SOURCE" SOURCES, 0.0;
    SRC11 "src_pan" "Patch Pan Source" "SOURCE" SOURCES, 0.0;
    AMT00 "amt_pitcha" "Patch Pitch A Amount" "" BiPct, 0.0;
    AMT01 "amt_pitchb" "Patch Pitch B Amount" "" BiPct, 0.0;
    AMT02 "amt_wavea" "Patch Wave A Amount" "" BiPct, 0.0;
    AMT03 "amt_waveb" "Patch Wave B Amount" "" BiPct, 0.0;
    AMT04 "amt_width" "Patch Width Amount" "" BiPct, 0.0;
    AMT05 "amt_cut1" "Patch Cutoff 1 Amount" "" BiPct, 0.4;
    AMT06 "amt_cut2" "Patch Cutoff 2 Amount" "" BiPct, 0.4;
    AMT07 "amt_reso" "Patch Reso Amount" "" BiPct, 0.0;
    AMT08 "amt_level" "Patch Level Amount" "" BiPct, 0.0;
    AMT09 "amt_lforate" "Patch LFO rate Amount" "" BiPct, 0.0;
    AMT10 "amt_reverb" "Patch Reverb Amount" "" BiPct, 0.0;
    AMT11 "amt_pan" "Patch Pan Amount" "" BiPct, 0.0;
}
