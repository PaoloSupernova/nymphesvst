//! Every control on the panel. Ids are permanent, see `shared::bank`.
use shared::bank::{Kind, Kind::*};

/// Envelope times run 1 ms to 10 s
pub const TIME: (f32, f32) = (0.001, 10000.0);
pub const LFO: (f32, f32) = (0.02, 10000.0);
pub const CUT: (f32, f32) = (20.0, 900.0);
pub const ECHO: (f32, f32) = (0.02, 60.0);
const T: Kind = Exp(TIME.0, TIME.1, "s");
const HZ: Kind = Exp(LFO.0, LFO.1, "Hz");

/// Beats for each echo sync setting; 0 leaves the time to its knob
pub const BEATS: [f32; 7] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0];
const SYNCS: Kind = Choice(&["Free", "1/16", "1/8", "1/8 D", "1/4", "1/4 D", "1/2"]);
const SHAPES: Kind = Choice(&["Sine", "Ramp", "Saw", "Square", "Random"]);
const LOOPS: Kind = Choice(&["Once", "Loop"]);
const TRIG: Kind = Choice(&["Retrig", "Legato"]);
const KEYING: Kind = Choice(&["Duo", "Mono"]);
const FOLLOWS: Kind = Choice(&["C: low key", "C: high key", "C: fixed"]);
const SOURCES: Kind = Choice(&[
    "None", "Filter env", "Amp env", "LFO 1", "LFO 2", "Sample", "Osc A", "Osc B", "Osc C", "Noise",
    "Velocity", "Key", "Wheel",
]);

/// Patch bay outputs, in the order of the source list
pub mod source {
    pub const NONE: usize = 0;
    pub const ENV: usize = 1;
    pub const AMP: usize = 2;
    pub const LFO1: usize = 3;
    pub const LFO2: usize = 4;
    pub const SAMPLE: usize = 5;
    pub const OSCA: usize = 6;
    pub const OSCB: usize = 7;
    pub const OSCC: usize = 8;
    pub const NOISE: usize = 9;
    pub const VELOCITY: usize = 10;
    pub const KEY: usize = 11;
    pub const WHEEL: usize = 12;
    pub const COUNT: usize = 13;
}
/// Patch bay inputs, as offsets from `SRC00` and `AMT00`
pub mod input {
    pub const PITCHA: usize = 0;
    pub const PITCHB: usize = 1;
    pub const PITCHC: usize = 2;
    pub const WIDTH: usize = 3;
    pub const RINGS: usize = 4;
    pub const CUTOFF: usize = 5;
    pub const RESO: usize = 6;
    pub const MODE: usize = 7;
    pub const LEVEL: usize = 8;
    pub const LFORATE: usize = 9;
    pub const ECHOTIME: usize = 10;
    pub const ECHOMIX: usize = 11;
    pub const COUNT: usize = 12;
}

shared::param_table! {
    WAVEA "wavea" "Osc A Wave" "WAVE A" Pct, 0.5;
    WAVEB "waveb" "Osc B Wave" "WAVE B" Pct, 0.5;
    WAVEC "wavec" "Osc C Wave" "WAVE C" Pct, 0.0;
    WIDTH "width" "Pulse Width" "WIDTH" Pct, 0.0;
    TUNEB "tuneb" "Osc B Tune" "TUNE B" Int(-24, 24), 0.0;
    FINEB "fineb" "Osc B Fine" "FINE B" BiPct, 0.06;
    TUNEC "tunec" "Osc C Tune" "TUNE C" Int(-36, 36), -12.0;
    FINEC "finec" "Osc C Fine" "FINE C" BiPct, 0.0;
    GLIDE "glide" "Glide" "GLIDE" Pct, 0.0;
    LEVELA "levela" "Osc A Level" "A" Pct, 0.7;
    LEVELB "levelb" "Osc B Level" "B" Pct, 0.7;
    LEVELC "levelc" "Osc C Level" "C" Pct, 0.4;
    RINGAB "ringab" "Ring A x B" "A x B" Pct, 0.0;
    RINGBC "ringbc" "Ring B x C" "B x C" Pct, 0.0;
    RINGCA "ringca" "Ring C x A" "C x A" Pct, 0.0;
    NOISE "noise" "Noise Level" "NOISE" Pct, 0.0;
    CUTOFF "cutoff" "Filter Cutoff" "CUTOFF" Exp(CUT.0, CUT.1, "Hz"), 0.5;
    RESO "reso" "Filter Resonance" "RESO" Pct, 0.25;
    MODE "mode" "Filter Mode" "LP-BP-HP" Pct, 0.0;
    ENVCUT "envcut" "Env to Cutoff" "ENV" BiPct, 0.3;
    TRACK "track" "Filter Key Track" "TRACK" Pct, 0.4;
    DRIVE "drive" "Mixer Drive" "DRIVE" Pct, 0.25;
    ATTACK "attack" "Filter Attack" "ATT" T, 0.2;
    DECAY "decay" "Filter Decay" "DEC" T, 0.65;
    SUSTAIN "sustain" "Filter Sustain" "SUS" Pct, 0.3;
    RELEASE "release" "Filter Release" "REL" T, 0.65;
    LOOPF "loopf" "Filter Env Mode" "MODE" LOOPS, 0.0;
    AMPATT "ampatt" "Amp Attack" "ATT" T, 0.2;
    AMPDEC "ampdec" "Amp Decay" "DEC" T, 0.65;
    AMPSUS "ampsus" "Amp Sustain" "SUS" Pct, 0.8;
    AMPREL "amprel" "Amp Release" "REL" T, 0.6;
    LOOPA "loopa" "Amp Env Mode" "MODE" LOOPS, 0.0;
    RATE1 "rate1" "LFO 1 Rate" "RATE" HZ, 0.45;
    SHAPE1 "shape1" "LFO 1 Shape" "SHAPE" SHAPES, 0.0;
    RATE2 "rate2" "LFO 2 Rate" "RATE" HZ, 0.3;
    SHAPE2 "shape2" "LFO 2 Shape" "SHAPE" SHAPES, 0.0;
    SAMPLE "sample" "Sample Rate" "RATE" HZ, 0.6;
    VELAMP "velamp" "Velocity to Amp" "VEL AMP" Pct, 0.3;
    AGE "age" "Age" "AGE" Pct, 0.35;
    VOLUME "volume" "Volume" "VOLUME" Pct, 0.7;
    ECHOTIME "echotime" "Echo Time" "TIME" Exp(ECHO.0, ECHO.1, "s"), 0.7;
    REPEATS "repeats" "Echo Repeats" "REPEATS" Pct, 0.45;
    ECHOTONE "echotone" "Echo Tone" "TONE" Exp(600.0, 20.0, "Hz"), 0.55;
    WEAR "wear" "Echo Wear" "WEAR" Pct, 0.35;
    ECHOMIX "echomix" "Echo Mix" "MIX" Pct, 0.35;
    SYNC "sync" "Echo Sync" "SYNC" SYNCS, 0.0;
    KEYMODE "keying" "Key Mode" "KEYS" KEYING, 0.0;
    FOLLOW "follow" "Osc C Follows" "C" FOLLOWS, 0.0;
    TRIGGER "trigger" "Trigger Mode" "TRIGGER" TRIG, 0.0;
    OCTAVE "octave" "Octave" "OCT" Int(-2, 2), 0.0;
    BEND "bend" "Bend Range" "BEND" Int(0, 12), 2.0;
    SRC00 "src_pitcha" "Patch Pitch A Source" "SOURCE" SOURCES, 0.0;
    SRC01 "src_pitchb" "Patch Pitch B Source" "SOURCE" SOURCES, 0.0;
    SRC02 "src_pitchc" "Patch Pitch C Source" "SOURCE" SOURCES, 0.0;
    SRC03 "src_width" "Patch Width Source" "SOURCE" SOURCES, 0.0;
    SRC04 "src_rings" "Patch Rings Source" "SOURCE" SOURCES, 0.0;
    SRC05 "src_cutoff" "Patch Cutoff Source" "SOURCE" SOURCES, 0.0;
    SRC06 "src_reso" "Patch Reso Source" "SOURCE" SOURCES, 0.0;
    SRC07 "src_mode" "Patch Mode Source" "SOURCE" SOURCES, 0.0;
    SRC08 "src_level" "Patch Level Source" "SOURCE" SOURCES, 0.0;
    SRC09 "src_lforate" "Patch LFO 1 rate Source" "SOURCE" SOURCES, 0.0;
    SRC10 "src_echotime" "Patch Echo time Source" "SOURCE" SOURCES, 0.0;
    SRC11 "src_echomix" "Patch Echo mix Source" "SOURCE" SOURCES, 0.0;
    AMT00 "amt_pitcha" "Patch Pitch A Amount" "" BiPct, 0.0;
    AMT01 "amt_pitchb" "Patch Pitch B Amount" "" BiPct, 0.0;
    AMT02 "amt_pitchc" "Patch Pitch C Amount" "" BiPct, 0.0;
    AMT03 "amt_width" "Patch Width Amount" "" BiPct, 0.0;
    AMT04 "amt_rings" "Patch Rings Amount" "" BiPct, 0.0;
    AMT05 "amt_cutoff" "Patch Cutoff Amount" "" BiPct, 0.0;
    AMT06 "amt_reso" "Patch Reso Amount" "" BiPct, 0.0;
    AMT07 "amt_mode" "Patch Mode Amount" "" BiPct, 0.0;
    AMT08 "amt_level" "Patch Level Amount" "" BiPct, 0.0;
    AMT09 "amt_lforate" "Patch LFO 1 rate Amount" "" BiPct, 0.0;
    AMT10 "amt_echotime" "Patch Echo time Amount" "" BiPct, 0.0;
    AMT11 "amt_echomix" "Patch Echo mix Amount" "" BiPct, 0.0;
}
