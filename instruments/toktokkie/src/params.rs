//! Every control on the panel. Ids are permanent, see `shared::bank`.
use shared::bank::{Kind, Kind::*};

pub const TUNE: (f32, f32) = (25.0, 160.0);
/// Time to fall 60 dB
pub const DECAY: (f32, f32) = (0.02, 400.0);
pub const LFO: (f32, f32) = (0.03, 20000.0);

const ATTACKS: Kind = Choice(&["Snap", "Soft"]);
const CLICKS: Kind = Choice(&["No click", "Click", "Crack"]);
const CUTS: Kind = Choice(&["Full", "100 Hz", "300 Hz"]);
const DRONES: Kind = Choice(&["Drum", "Drone"]);
const DIVS: Kind = Choice(&["x1", "/2", "/3", "/4"]);
const BEATS: Kind = Choice(&["Free", "4 bars", "2 bars", "1 bar", "1/2", "1/4", "1/8", "1/16", "Pattern 1", "Pattern 2"]);
/// The last two follow the length of a pattern
pub const SYNC_BEATS: [f32; 8] = [0.0, 16.0, 8.0, 4.0, 2.0, 1.0, 0.5, 0.25];
const RUNS: Kind = Choice(&["Stopped", "With host", "Always"]);
const RATES: Kind = Choice(&["1/4", "1/8", "1/16", "1/16 T", "1/32"]);
pub const RATE_BEATS: [f64; 5] = [1.0, 0.5, 0.25, 1.0 / 6.0, 0.125];
const KEYMODES: Kind = Choice(&["Keys fixed", "Keys tuned"]);
const SOURCES: Kind = Choice(&[
    "None", "Amp 1", "Bend 1", "Voice 1", "Amp 2", "Bend 2", "Voice 2", "Triangle", "Square", "Random", "Wheel",
]);
/// Patch bay outputs, in the order of the source list. Voice 2's three follow voice 1's.
pub mod source {
    pub const AMP: usize = 1;
    pub const BEND: usize = 2;
    pub const VOICE: usize = 3;
    pub const TRIANGLE: usize = 7;
    pub const SQUARE: usize = 8;
    pub const RANDOM: usize = 9;
    pub const WHEEL: usize = 10;
    pub const AMP_A: usize = AMP;
    pub const BEND_A: usize = BEND;
    pub const BEND_B: usize = BEND + 3;
    pub const COUNT: usize = 11;
}
/// Patch bay inputs. Voice 2's six follow voice 1's.
pub mod input {
    pub const TUNE: usize = 0;
    pub const TIMBRE: usize = 1;
    pub const MORPH: usize = 2;
    pub const DECAY: usize = 3;
    pub const LEVEL: usize = 4;
    pub const TRIG: usize = 5;
    pub const LFORATE: usize = 12;
    pub const ROOM: usize = 13;
    pub const COUNT: usize = 14;
}
/// Voice 2's controls sit this far after voice 1's
pub const VOICE: usize = BTUNE - ATUNE;

shared::param_table! {
    ATUNE "atune" "Voice 1 Tune" "TUNE" Exp(TUNE.0, TUNE.1, "Hz"), 0.24;
    ATIMBRE "atimbre" "Voice 1 Timbre" "TIMBRE" Pct, 0.35;
    AMORPH "amorph" "Voice 1 Morph" "MORPH" Pct, 0.0;
    ANOISE "anoise" "Voice 1 Noise" "NOISE" Pct, 0.0;
    ABEND "abend" "Voice 1 Bend" "BEND" BiPct, 0.55;
    ADECAY "adecay" "Voice 1 Decay" "DECAY" Exp(DECAY.0, DECAY.1, "s"), 0.52;
    ADRIVE "adrive" "Voice 1 Drive" "DRIVE" Pct, 0.25;
    AVEL "avel" "Voice 1 Velocity" "VELOCITY" Pct, 0.6;
    APAN "apan" "Voice 1 Pan" "PAN" BiPct, 0.0;
    ALEVEL "alevel" "Voice 1 Level" "LEVEL" Pct, 0.75;
    AATTACK "aattack" "Voice 1 Attack" "ATTACK" ATTACKS, 0.0;
    ACLICK "aclick" "Voice 1 Click" "CLICK" CLICKS, 1.0;
    ALOW "alow" "Voice 1 Low Cut" "LOW CUT" CUTS, 0.0;
    ADRONE "adrone" "Voice 1 Drone" "DRONE" DRONES, 0.0;
    ALEN "alen" "Voice 1 Pattern Length" "LEN" Int(2, 16), 8.0;
    AHITS "ahits" "Voice 1 Pattern Hits" "HITS" Int(0, 16), 2.0;
    ASHIFT "ashift" "Voice 1 Pattern Shift" "SHIFT" Int(0, 15), 0.0;
    ADIV "adiv" "Voice 1 Clock Division" "DIV" DIVS, 0.0;
    BTUNE "btune" "Voice 2 Tune" "TUNE" Exp(TUNE.0, TUNE.1, "Hz"), 0.62;
    BTIMBRE "btimbre" "Voice 2 Timbre" "TIMBRE" Pct, 0.6;
    BMORPH "bmorph" "Voice 2 Morph" "MORPH" Pct, 0.5;
    BNOISE "bnoise" "Voice 2 Noise" "NOISE" Pct, 0.55;
    BBEND "bbend" "Voice 2 Bend" "BEND" BiPct, 0.2;
    BDECAY "bdecay" "Voice 2 Decay" "DECAY" Exp(DECAY.0, DECAY.1, "s"), 0.42;
    BDRIVE "bdrive" "Voice 2 Drive" "DRIVE" Pct, 0.25;
    BVEL "bvel" "Voice 2 Velocity" "VELOCITY" Pct, 0.6;
    BPAN "bpan" "Voice 2 Pan" "PAN" BiPct, 0.0;
    BLEVEL "blevel" "Voice 2 Level" "LEVEL" Pct, 0.75;
    BATTACK "battack" "Voice 2 Attack" "ATTACK" ATTACKS, 0.0;
    BCLICK "bclick" "Voice 2 Click" "CLICK" CLICKS, 0.0;
    BLOW "blow" "Voice 2 Low Cut" "LOW CUT" CUTS, 1.0;
    BDRONE "bdrone" "Voice 2 Drone" "DRONE" DRONES, 0.0;
    BLEN "blen" "Voice 2 Pattern Length" "LEN" Int(2, 16), 5.0;
    BHITS "bhits" "Voice 2 Pattern Hits" "HITS" Int(0, 16), 2.0;
    BSHIFT "bshift" "Voice 2 Pattern Shift" "SHIFT" Int(0, 15), 2.0;
    BDIV "bdiv" "Voice 2 Clock Division" "DIV" DIVS, 0.0;
    LFORATE "lforate" "LFO Rate" "RATE" Exp(LFO.0, LFO.1, "Hz"), 0.4;
    LFOSYNC "lfosync" "LFO Sync" "SYNC" BEATS, 0.0;
    RUN "run" "Sequencer" "RUN" RUNS, 1.0;
    RATE "rate" "Clock Rate" "RATE" RATES, 2.0;
    SWING "swing" "Swing" "SWING" Pct, 0.0;
    KEYS "keys" "Key Tuning" "KEYS" KEYMODES, 0.0;
    GLUE "glue" "Glue" "GLUE" Pct, 0.25;
    ROOM "room" "Room" "ROOM" Pct, 0.12;
    VOLUME "volume" "Volume" "VOLUME" Pct, 0.75;
    SRC00 "src_tune1" "Patch Tune 1 Source" "SOURCE" SOURCES, 0.0;
    SRC01 "src_timbre1" "Patch Timbre 1 Source" "SOURCE" SOURCES, 0.0;
    SRC02 "src_morph1" "Patch Morph 1 Source" "SOURCE" SOURCES, 0.0;
    SRC03 "src_decay1" "Patch Decay 1 Source" "SOURCE" SOURCES, 0.0;
    SRC04 "src_level1" "Patch Level 1 Source" "SOURCE" SOURCES, 0.0;
    SRC05 "src_trig1" "Patch Trig 1 Source" "SOURCE" SOURCES, 0.0;
    SRC06 "src_tune2" "Patch Tune 2 Source" "SOURCE" SOURCES, 0.0;
    SRC07 "src_timbre2" "Patch Timbre 2 Source" "SOURCE" SOURCES, 0.0;
    SRC08 "src_morph2" "Patch Morph 2 Source" "SOURCE" SOURCES, 0.0;
    SRC09 "src_decay2" "Patch Decay 2 Source" "SOURCE" SOURCES, 0.0;
    SRC10 "src_level2" "Patch Level 2 Source" "SOURCE" SOURCES, 0.0;
    SRC11 "src_trig2" "Patch Trig 2 Source" "SOURCE" SOURCES, 0.0;
    SRC12 "src_lforate" "Patch LFO rate Source" "SOURCE" SOURCES, 0.0;
    SRC13 "src_room" "Patch Room Source" "SOURCE" SOURCES, 0.0;
    AMT00 "amt_tune1" "Patch Tune 1 Amount" "" BiPct, 0.0;
    AMT01 "amt_timbre1" "Patch Timbre 1 Amount" "" BiPct, 0.0;
    AMT02 "amt_morph1" "Patch Morph 1 Amount" "" BiPct, 0.0;
    AMT03 "amt_decay1" "Patch Decay 1 Amount" "" BiPct, 0.0;
    AMT04 "amt_level1" "Patch Level 1 Amount" "" BiPct, 0.0;
    AMT05 "amt_trig1" "Patch Trig 1 Amount" "" BiPct, 0.0;
    AMT06 "amt_tune2" "Patch Tune 2 Amount" "" BiPct, 0.0;
    AMT07 "amt_timbre2" "Patch Timbre 2 Amount" "" BiPct, 0.0;
    AMT08 "amt_morph2" "Patch Morph 2 Amount" "" BiPct, 0.0;
    AMT09 "amt_decay2" "Patch Decay 2 Amount" "" BiPct, 0.0;
    AMT10 "amt_level2" "Patch Level 2 Amount" "" BiPct, 0.0;
    AMT11 "amt_trig2" "Patch Trig 2 Amount" "" BiPct, 0.0;
    AMT12 "amt_lforate" "Patch LFO rate Amount" "" BiPct, 0.0;
    AMT13 "amt_room" "Patch Room Amount" "" BiPct, 0.0;
}
