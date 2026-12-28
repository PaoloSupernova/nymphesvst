use crate::params::*;
use shared::bank::Preset;

// Pattern gates: 0 rest, 1 play, 2 accent, 3 slide
macro_rules! preset {
    ($name:literal $($k:ident $v:expr),* $(; $n:expr, $g:expr)?) => {
        Preset {
            name: $name,
            values: &[$(($k, $v),)* $((SEQ, 1.0), (SEQLEN, $n.len() as f32))?],
            runs: &[$((NOTE00, &$n), (GATE00, &$g))?],
        }
    };
}
pub static PRESETS: &[Preset] = &[
    preset!("Open Wide"),
    preset!("Trench Bass" WAVE2 0.8, TUNE2 -12.0, OSCMIX 0.5, SUB 0.5, OCTAVE -1.0, CUTOFF 0.3, RESO 0.3, ENVAMT 0.45, S2 0.05, D2 0.55, DRIVE 0.6, GRITMIX 0.3, GRIT 0.35, REVMIX 0.0, LEGATO 1.0),
    preset!("Hull Creak" FM 0.55, TUNE2 7.0, WAVE1 0.0, WAVE2 0.0, OSCMIX 0.1, OCTAVE -1.0, CUTOFF 0.5, RESO 0.5, ENVAMT 0.3, GRITKIND 2.0, GRITMIX 0.4, GRIT 0.3, REVMIX 0.3, REVDECAY 0.6),
    preset!("Lantern Lure" WAVE1 0.3, WAVE2 0.3, TUNE2 12.0, OSCMIX 0.35, SUB 0.0, CUTOFF 0.55, ENVAMT 0.15, GLIDE 0.35, LEGATO 1.0, A1 0.35, R1 0.65, M1DEST 1.0, M1RATE 0.56, M1DEPTH 0.08, MOTMIX 0.4, ECHOMIX 0.4, REVMIX 0.35),
    preset!("Cold Current" WAVE1 0.7, WIDTH 0.2, M1DEST 4.0, M1RATE 0.3, M1DEPTH 0.6, M2DEST 7.0, M2SHAPE 5.0, M2RATE 0.35, M2DEPTH 0.3, A1 0.7, R1 0.75, S1 1.0, MOTKIND 2.0, MOTDEPTH 0.7, MOTMIX 0.7, REVMIX 0.5, REVSIZE 0.9, REVDECAY 0.75),
    preset!("Snapping Jaw" CUTOFF 0.25, RESO 0.55, ENVAMT 0.7, D2 0.45, S2 0.0, D1 0.6, S1 0.0, SUB 0.4, DRIVE 0.6, GRITKIND 1.0, GRITMIX 0.35, REVMIX 0.1),
    preset!("Rust Bucket" WAVE1 1.0, WAVE2 1.0, TUNE2 -5.0, GRITKIND 3.0, GRIT 0.5, GRITMIX 0.8, OCTAVE -1.0, CUTOFF 0.55, M1DEST 10.0, M1SHAPE 4.0, M1SYNC 6.0, M1DEPTH 0.4, REVMIX 0.1),
    preset!("Pressure Drop" A1 0.0, D1 0.62, S1 0.0, WAVE1 0.0, OSCMIX 0.0, SUB 0.0, OCTAVE -2.0, ENVPITCH 0.8, D2 0.42, S2 0.0, CUTOFF 0.6, ENVAMT 0.0, GRITMIX 0.5, GRIT 0.4, REVMIX 0.0, AGE 0.0),
    preset!("Bilge Pump" OCTAVE -1.0, CUTOFF 0.24, RESO 0.72, ENVAMT 0.5, D2 0.5, S2 0.0, SUB 0.0, OSCMIX 0.0, DRIVE 0.6, GRITMIX 0.3, SEQGATE 0.45, ECHOMIX 0.15, REVMIX 0.08;
        [0.0, 0.0, 12.0, 0.0, 3.0, 0.0, 10.0, 12.0, 0.0, -2.0, 0.0, 15.0, 0.0, 7.0, 5.0, 3.0],
        [2.0, 1.0, 1.0, 0.0, 1.0, 3.0, 1.0, 2.0, 1.0, 1.0, 0.0, 2.0, 3.0, 1.0, 1.0, 3.0]),
    preset!("Sonar Net" WAVE1 0.2, WAVE2 0.1, TUNE2 12.0, FM 0.25, SUB 0.0, CUTOFF 0.45, ENVAMT 0.3, D2 0.55, S2 0.0, D1 0.66, S1 0.0, R1 0.6, ECHOMIX 0.55, ECHOFB 0.55, REVMIX 0.4, REVDECAY 0.65;
        [0.0, 7.0, 14.0, 12.0, 3.0, 10.0, 17.0, 7.0, 5.0, 12.0, 19.0, 0.0],
        [2.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 2.0, 0.0, 1.0, 1.0, 0.0]),
    preset!("Engine Room" OCTAVE -1.0, WAVE1 0.9, WAVE2 0.5, SUB 0.4, CUTOFF 0.33, RESO 0.4, ENVAMT 0.35, S2 0.0, D2 0.5, M1DEST 7.0, M1SYNC 2.0, M1SHAPE 1.0, M1DEPTH 0.35, GRITMIX 0.4, GRIT 0.45, REVMIX 0.12, SEQGATE 0.6;
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 12.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 12.0, 0.0, 0.0, 0.0, 3.0, 0.0, 5.0, 3.0, -2.0],
        [2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 3.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 3.0, 2.0, 1.0, 2.0, 3.0]),
    preset!("Drifting Snow" WAVE1 0.1, WAVE2 0.35, TUNE2 7.0, SUB 0.0, CUTOFF 0.5, S1 0.3, D1 0.7, A1 0.3, R1 0.75, SEQRATE 1.0, SEQGATE 0.8, SWING 0.2, M1DEST 5.0, M1SHAPE 5.0, M1RATE 0.4, M1DEPTH 0.4, MOTMIX 0.5, ECHOMIX 0.45, ECHOTIME 8.0, ECHOFB 0.6, REVMIX 0.55, REVSIZE 1.0, REVDECAY 0.8;
        [0.0, 5.0, 7.0, 12.0, 14.0, 7.0, 5.0, 2.0, -5.0, 0.0],
        [1.0, 1.0, 0.0, 1.0, 3.0, 0.0, 1.0, 1.0, 1.0, 0.0]),
    preset!("Clockwork Crab" WAVE1 0.0, WAVE2 0.0, TUNE2 19.0, OSCMIX 0.2, FM 0.4, SUB 0.0, CUTOFF 0.7, ENVAMT 0.1, D1 0.45, S1 0.0, D2 0.4, S2 0.0, M1DEST 6.0, M1SHAPE 4.0, M1SYNC 8.0, M1DEPTH 0.35, SEQRATE 3.0, SWING 0.3, ECHOMIX 0.3, ECHOTIME 3.0, REVMIX 0.2;
        [0.0, 12.0, 0.0, 7.0, 0.0, 12.0, 10.0, 0.0, 0.0, 12.0, 0.0, 15.0, 0.0, 7.0],
        [2.0, 1.0, 0.0, 1.0, 1.0, 0.0, 2.0, 1.0, 1.0, 0.0, 1.0, 2.0, 0.0, 1.0]),
    preset!("Siren Test" WAVE1 0.5, FILTFM 0.5, TUNE2 12.0, RESO 0.6, CUTOFF 0.5, M1DEST 2.0, M1RATE 0.2, M1DEPTH 0.5, MOTKIND 1.0, MOTRATE 0.2, MOTDEPTH 0.8, MOTMIX 0.6, GRITMIX 0.3, ECHOMIX 0.3, REVMIX 0.35),
];
