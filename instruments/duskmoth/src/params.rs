//! Every control on the panel. Ids are permanent, see `shared::bank`.
use shared::bank::{Def, Kind, Kind::*};
use shared::dsp::Reverb;

macro_rules! table {
    ($($k:ident $id:literal $name:literal $label:literal $kind:expr, $def:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(usize)]
        enum Index { $($k),*, COUNT }
        $(pub const $k: usize = Index::$k as usize;)*
        pub const COUNT: usize = Index::COUNT as usize;
        pub static PARAMS: [Def; COUNT] =
            [$(Def { id: $id, name: $name, label: $label, kind: $kind, default: $def }),*];
    };
}

/// Envelope times run 1 ms to 12 s
pub const TIME: (f32, f32) = (0.001, 12000.0);
/// LFOs reach audio rate at the top
pub const LFO: (f32, f32) = (0.03, 10000.0);
pub const CUT: (f32, f32) = (20.0, 900.0);
pub const HPF: (f32, f32) = (10.0, 300.0);
const T: Kind = Exp(TIME.0, TIME.1, "s");
const L: Kind = Exp(LFO.0, LFO.1, "Hz");

const SHAPES: Kind = Choice(&["Sine", "Ramp", "Saw", "Square", "Random"]);
const MODES: Kind = Choice(&["Poly", "Trio", "Duo", "Uni 6", "Uni 4", "Mono"]);
const CHORDS: Kind =
    Choice(&["Single", "5th", "Min", "Maj", "Min7", "Maj7", "Sus4", "Min9"]);
const ONOFF: Kind = Choice(&["Retrig", "Legato"]);

table! {
    WAVE "wave" "Osc Wave" "WAVE" Pct, 0.5;
    WIDTH "width" "Osc Pulse Width" "WIDTH" Pct, 0.0;
    OSC "osc" "Osc Level" "LEVEL" Pct, 0.8;
    SUB "sub" "Sub Level" "SUB" Pct, 0.3;
    NOISE "noise" "Noise Level" "NOISE" Pct, 0.0;
    DETUNE "detune" "Detune" "DETUNE" Pct, 0.15;
    GLIDE "glide" "Glide" "GLIDE" Pct, 0.0;
    OCTAVE "octave" "Octave" "OCT" Int(-2, 2), 0.0;
    CUTOFF "cutoff" "Filter Cutoff" "CUTOFF" Exp(CUT.0, CUT.1, "Hz"), 0.55;
    RESO "reso" "Filter Resonance" "RESO" Pct, 0.15;
    ENVAMT "envamt" "Filter Env Amount" "ENV" BiPct, 0.3;
    TRACK "track" "Filter Key Track" "TRACK" Pct, 0.4;
    HIPASS "hipass" "High Pass" "HI-PASS" Exp(HPF.0, HPF.1, "Hz"), 0.0;
    DRIVE "drive" "Mixer Drive" "DRIVE" Pct, 0.2;
    A1 "a1" "Mod Env Attack" "ATT" T, 0.05;
    D1 "d1" "Mod Env Decay" "DEC" T, 0.65;
    S1 "s1" "Mod Env Sustain" "SUS" Pct, 0.4;
    R1 "r1" "Mod Env Release" "REL" T, 0.65;
    ENVPITCH "envpitch" "Mod Env to Pitch" "PITCH" BiPct, 0.0;
    A2 "a2" "Amp Attack" "ATT" T, 0.05;
    D2 "d2" "Amp Decay" "DEC" T, 0.65;
    S2 "s2" "Amp Sustain" "SUS" Pct, 0.8;
    R2 "r2" "Amp Release" "REL" T, 0.65;
    L1RATE "l1rate" "Voice LFO Rate" "RATE" L, 0.55;
    L1FADE "l1fade" "Voice LFO Fade In" "FADE" Pct, 0.0;
    L1KEY "l1key" "Voice LFO Key Track" "TRACK" Pct, 0.0;
    L1PITCH "l1pitch" "Voice LFO to Pitch" "PITCH" Pct, 0.0;
    L1CUT "l1cut" "Voice LFO to Cutoff" "CUTOFF" Pct, 0.0;
    L1WAVE "l1wave" "Voice LFO Shape" "SHAPE" SHAPES, 0.0;
    L2RATE "l2rate" "Global LFO Rate" "RATE" L, 0.35;
    L2WIDTH "l2width" "Global LFO to Width" "WIDTH" Pct, 0.0;
    L2CUT "l2cut" "Global LFO to Cutoff" "CUTOFF" Pct, 0.0;
    L2AMP "l2amp" "Global LFO to Amp" "AMP" Pct, 0.0;
    L2WAVE "l2wave" "Global LFO Shape" "SHAPE" SHAPES, 0.0;
    SIZE "size" "Reverb Size" "SIZE" Pct, 0.6;
    DECAY "decay" "Reverb Decay" "DECAY" Exp(Reverb::DECAY.0, Reverb::DECAY.1, "s"), 0.5;
    TONE "tone" "Reverb Tone" "TONE" Exp(800.0, 20.0, "Hz"), 0.6;
    MIX "mix" "Reverb Mix" "MIX" Pct, 0.25;
    VELAMP "velamp" "Velocity to Amp" "VEL AMP" Pct, 0.4;
    VELCUT "velcut" "Velocity to Cutoff" "VEL CUT" Pct, 0.2;
    WHEEL "wheel" "Wheel to Vibrato" "WHEEL" Pct, 0.3;
    TOUCH "touch" "Aftertouch to Cutoff" "TOUCH" Pct, 0.3;
    AGE "age" "Age" "AGE" Pct, 0.3;
    SPREAD "spread" "Stereo Spread" "SPREAD" Pct, 0.5;
    VOLUME "volume" "Volume" "VOLUME" Pct, 0.7;
    MODE "mode" "Play Mode" "MODE" MODES, 0.0;
    CHORD "chord" "Chord" "CHORD" CHORDS, 0.0;
    LEGATO "legato" "Legato" "LEGATO" ONOFF, 0.0;
    BEND "bend" "Bend Range" "BEND" Int(0, 12), 2.0;
}
