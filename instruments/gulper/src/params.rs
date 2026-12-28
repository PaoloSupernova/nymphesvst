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
pub const LFO: (f32, f32) = (0.03, 10000.0);
pub const CUT: (f32, f32) = (20.0, 900.0);
pub const TONE: (f32, f32) = (400.0, 40.0);
const T: Kind = Exp(TIME.0, TIME.1, "s");
const L: Kind = Exp(LFO.0, LFO.1, "Hz");

const SHAPES: Kind = Choice(&["Sine", "Triangle", "Saw", "Square", "Random", "Drift", "Decay"]);
const SYNCS: Kind = Choice(&["Free", "4 bars", "2 bars", "1 bar", "1/2", "1/4", "1/8", "1/8 T", "1/16"]);
/// Beats per modulator cycle for each sync option after Free
pub const SYNC_BEATS: [f32; 9] = [0.0, 16.0, 8.0, 4.0, 2.0, 1.0, 0.5, 1.0 / 3.0, 0.25];
const DESTS: Kind = Choice(&[
    "Off", "Pitch", "Osc 2 pitch", "Shapes", "Width", "Osc mix", "FM", "Cutoff", "Resonance",
    "Level", "Grit", "Motion", "Echo", "Reverb",
]);
/// Positions in the target list
pub mod dest {
    pub const PITCH: usize = 1;
    pub const PITCH2: usize = 2;
    pub const SHAPE: usize = 3;
    pub const WIDTH: usize = 4;
    pub const MIX: usize = 5;
    pub const FM: usize = 6;
    pub const CUTOFF: usize = 7;
    pub const RESO: usize = 8;
    pub const LEVEL: usize = 9;
    pub const GRIT: usize = 10;
    pub const MOTION: usize = 11;
    pub const ECHO: usize = 12;
    pub const REVERB: usize = 13;
    pub const COUNT: usize = 14;
}
const GRITS: Kind = Choice(&["Warm", "Clip", "Fold", "Crush"]);
const MOTIONS: Kind = Choice(&["Chorus", "Flanger", "Ensemble"]);
const TIMES: Kind = Choice(&["1/32", "1/16 T", "1/16", "1/16 D", "1/8 T", "1/8", "1/8 D", "1/4", "1/4 D", "1/2"]);
pub const TIME_BEATS: [f32; 10] = [0.125, 1.0 / 6.0, 0.25, 0.375, 1.0 / 3.0, 0.5, 0.75, 1.0, 1.5, 2.0];
const RATES: Kind = Choice(&["1/4", "1/8", "1/8 T", "1/16", "1/16 T", "1/32"]);
pub const RATE_BEATS: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
const GATES: Kind = Choice(&["Rest", "Play", "Accent", "Slide"]);
const ONOFF: Kind = Choice(&["Off", "On"]);
const KEYING: Kind = Choice(&["Retrig", "Legato"]);
pub const STEPS: usize = 32;

table! {
    WAVE1 "wave1" "Osc 1 Wave" "WAVE 1" Pct, 0.5;
    WAVE2 "wave2" "Osc 2 Wave" "WAVE 2" Pct, 0.5;
    WIDTH "width" "Pulse Width" "WIDTH" Pct, 0.0;
    TUNE2 "tune2" "Osc 2 Tune" "TUNE 2" Int(-24, 24), 0.0;
    FINE2 "fine2" "Osc 2 Fine" "FINE 2" BiPct, 0.08;
    OSCMIX "oscmix" "Osc Mix" "1 < > 2" Pct, 0.4;
    FM "fm" "Osc 2 to Osc 1 FM" "FM" Pct, 0.0;
    SUB "sub" "Sub Level" "SUB" Pct, 0.2;
    NOISE "noise" "Noise Level" "NOISE" Pct, 0.0;
    GLIDE "glide" "Glide" "GLIDE" Pct, 0.0;
    CUTOFF "cutoff" "Filter Cutoff" "CUTOFF" Exp(CUT.0, CUT.1, "Hz"), 0.45;
    RESO "reso" "Filter Resonance" "RESO" Pct, 0.25;
    ENVAMT "envamt" "Filter Env Amount" "ENV" BiPct, 0.4;
    TRACK "track" "Filter Key Track" "TRACK" Pct, 0.4;
    DRIVE "drive" "Mixer Drive" "DRIVE" Pct, 0.3;
    FILTFM "filtfm" "Osc 2 to Filter FM" "FILT FM" Pct, 0.0;
    A1 "a1" "Amp Attack" "ATT" T, 0.03;
    D1 "d1" "Amp Decay" "DEC" T, 0.65;
    S1 "s1" "Amp Sustain" "SUS" Pct, 0.8;
    R1 "r1" "Amp Release" "REL" T, 0.5;
    A2 "a2" "Mod Env Attack" "ATT" T, 0.0;
    D2 "d2" "Mod Env Decay" "DEC" T, 0.6;
    S2 "s2" "Mod Env Sustain" "SUS" Pct, 0.2;
    R2 "r2" "Mod Env Release" "REL" T, 0.5;
    ENVPITCH "envpitch" "Mod Env to Pitch" "PITCH" BiPct, 0.0;
    VELAMP "velamp" "Velocity to Amp" "VEL AMP" Pct, 0.4;
    VELCUT "velcut" "Velocity to Cutoff" "VEL CUT" Pct, 0.4;
    WHEEL "wheel" "Wheel to Cutoff" "WHEEL" Pct, 0.3;
    AGE "age" "Age" "AGE" Pct, 0.25;
    VOLUME "volume" "Volume" "VOLUME" Pct, 0.7;
    OCTAVE "octave" "Octave" "OCT" Int(-2, 2), 0.0;
    BEND "bend" "Bend Range" "BEND" Int(0, 12), 2.0;
    LEGATO "legato" "Legato" "LEGATO" KEYING, 0.0;
    M1SHAPE "m1shape" "Mod 1 Shape" "SHAPE" SHAPES, 0.0;
    M1SYNC "m1sync" "Mod 1 Sync" "SYNC" SYNCS, 0.0;
    M1DEST "m1dest" "Mod 1 Target" "TARGET" DESTS, 0.0;
    M1RATE "m1rate" "Mod 1 Rate" "RATE" L, 0.45;
    M1DEPTH "m1depth" "Mod 1 Depth" "DEPTH" BiPct, 0.0;
    M2SHAPE "m2shape" "Mod 2 Shape" "SHAPE" SHAPES, 0.0;
    M2SYNC "m2sync" "Mod 2 Sync" "SYNC" SYNCS, 0.0;
    M2DEST "m2dest" "Mod 2 Target" "TARGET" DESTS, 0.0;
    M2RATE "m2rate" "Mod 2 Rate" "RATE" L, 0.45;
    M2DEPTH "m2depth" "Mod 2 Depth" "DEPTH" BiPct, 0.0;
    M3SHAPE "m3shape" "Mod 3 Shape" "SHAPE" SHAPES, 0.0;
    M3SYNC "m3sync" "Mod 3 Sync" "SYNC" SYNCS, 0.0;
    M3DEST "m3dest" "Mod 3 Target" "TARGET" DESTS, 0.0;
    M3RATE "m3rate" "Mod 3 Rate" "RATE" L, 0.45;
    M3DEPTH "m3depth" "Mod 3 Depth" "DEPTH" BiPct, 0.0;
    GRITKIND "gritkind" "Grit Type" "TYPE" GRITS, 0.0;
    GRIT "grit" "Grit Amount" "AMOUNT" Pct, 0.3;
    GRITMIX "gritmix" "Grit Mix" "MIX" Pct, 0.0;
    MOTKIND "motkind" "Motion Type" "TYPE" MOTIONS, 0.0;
    MOTRATE "motrate" "Motion Rate" "RATE" Exp(0.05, 160.0, "Hz"), 0.45;
    MOTDEPTH "motdepth" "Motion Depth" "DEPTH" Pct, 0.5;
    MOTMIX "motmix" "Motion Mix" "MIX" Pct, 0.0;
    ECHOTIME "echotime" "Echo Time" "TIME" TIMES, 6.0;
    ECHOFB "echofb" "Echo Feedback" "REPEATS" Pct, 0.4;
    ECHOTONE "echotone" "Echo Tone" "TONE" Exp(TONE.0, TONE.1, "Hz"), 0.6;
    ECHOMIX "echomix" "Echo Mix" "MIX" Pct, 0.0;
    REVSIZE "revsize" "Reverb Size" "SIZE" Pct, 0.6;
    REVDECAY "revdecay" "Reverb Decay" "DECAY" Exp(Reverb::DECAY.0, Reverb::DECAY.1, "s"), 0.45;
    REVMIX "revmix" "Reverb Mix" "MIX" Pct, 0.15;
    SEQ "seq" "Sequencer" "RUN" ONOFF, 0.0;
    SEQRATE "seqrate" "Sequencer Rate" "RATE" RATES, 3.0;
    SEQLEN "seqlen" "Sequencer Length" "LEN" Int(1, 32), 16.0;
    SEQGATE "seqgate" "Sequencer Gate" "GATE" Pct, 0.5;
    SWING "swing" "Sequencer Swing" "SWING" Pct, 0.0;
    NOTE00 "n01" "Step 1 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE01 "n02" "Step 2 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE02 "n03" "Step 3 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE03 "n04" "Step 4 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE04 "n05" "Step 5 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE05 "n06" "Step 6 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE06 "n07" "Step 7 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE07 "n08" "Step 8 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE08 "n09" "Step 9 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE09 "n10" "Step 10 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE10 "n11" "Step 11 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE11 "n12" "Step 12 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE12 "n13" "Step 13 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE13 "n14" "Step 14 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE14 "n15" "Step 15 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE15 "n16" "Step 16 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE16 "n17" "Step 17 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE17 "n18" "Step 18 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE18 "n19" "Step 19 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE19 "n20" "Step 20 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE20 "n21" "Step 21 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE21 "n22" "Step 22 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE22 "n23" "Step 23 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE23 "n24" "Step 24 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE24 "n25" "Step 25 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE25 "n26" "Step 26 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE26 "n27" "Step 27 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE27 "n28" "Step 28 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE28 "n29" "Step 29 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE29 "n30" "Step 30 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE30 "n31" "Step 31 Note" "NOTE" Int(-24, 24), 0.0;
    NOTE31 "n32" "Step 32 Note" "NOTE" Int(-24, 24), 0.0;
    GATE00 "g01" "Step 1 Gate" "STEP" GATES, 1.0;
    GATE01 "g02" "Step 2 Gate" "STEP" GATES, 1.0;
    GATE02 "g03" "Step 3 Gate" "STEP" GATES, 1.0;
    GATE03 "g04" "Step 4 Gate" "STEP" GATES, 1.0;
    GATE04 "g05" "Step 5 Gate" "STEP" GATES, 1.0;
    GATE05 "g06" "Step 6 Gate" "STEP" GATES, 1.0;
    GATE06 "g07" "Step 7 Gate" "STEP" GATES, 1.0;
    GATE07 "g08" "Step 8 Gate" "STEP" GATES, 1.0;
    GATE08 "g09" "Step 9 Gate" "STEP" GATES, 1.0;
    GATE09 "g10" "Step 10 Gate" "STEP" GATES, 1.0;
    GATE10 "g11" "Step 11 Gate" "STEP" GATES, 1.0;
    GATE11 "g12" "Step 12 Gate" "STEP" GATES, 1.0;
    GATE12 "g13" "Step 13 Gate" "STEP" GATES, 1.0;
    GATE13 "g14" "Step 14 Gate" "STEP" GATES, 1.0;
    GATE14 "g15" "Step 15 Gate" "STEP" GATES, 1.0;
    GATE15 "g16" "Step 16 Gate" "STEP" GATES, 1.0;
    GATE16 "g17" "Step 17 Gate" "STEP" GATES, 1.0;
    GATE17 "g18" "Step 18 Gate" "STEP" GATES, 1.0;
    GATE18 "g19" "Step 19 Gate" "STEP" GATES, 1.0;
    GATE19 "g20" "Step 20 Gate" "STEP" GATES, 1.0;
    GATE20 "g21" "Step 21 Gate" "STEP" GATES, 1.0;
    GATE21 "g22" "Step 22 Gate" "STEP" GATES, 1.0;
    GATE22 "g23" "Step 23 Gate" "STEP" GATES, 1.0;
    GATE23 "g24" "Step 24 Gate" "STEP" GATES, 1.0;
    GATE24 "g25" "Step 25 Gate" "STEP" GATES, 1.0;
    GATE25 "g26" "Step 26 Gate" "STEP" GATES, 1.0;
    GATE26 "g27" "Step 27 Gate" "STEP" GATES, 1.0;
    GATE27 "g28" "Step 28 Gate" "STEP" GATES, 1.0;
    GATE28 "g29" "Step 29 Gate" "STEP" GATES, 1.0;
    GATE29 "g30" "Step 30 Gate" "STEP" GATES, 1.0;
    GATE30 "g31" "Step 31 Gate" "STEP" GATES, 1.0;
    GATE31 "g32" "Step 32 Gate" "STEP" GATES, 1.0;
}
