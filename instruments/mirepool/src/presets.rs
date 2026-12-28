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
    preset!("Still Water"),
    preset!("Low Fog" KEYS 2.0, OCTAVE -1.0, TUNEB 7.0, FINEB 0.05, CUT1 0.4, CUT2 0.42, RESO1 0.35, RESO2 0.3, RISE1 0.8, HOLD1 1.0, FALL1 0.8, RISE3 0.88, FALL3 0.9, DECAY 0.85, SIZE 0.95, MIX 0.6, VOLUME 0.62;
        CUT1 < ENV3 0.3, CUT2 < LFO 0.12),
    preset!("Two Herons" ROUTE 3.0, WAVEA 0.35, WAVEB 0.7, WIDTH 0.3, RISE1 0.6, FALL1 0.8, CUT1 0.5, CUT2 0.5, LFORATE 0.25, MIX 0.5, DECAY 0.7;
        CUT1 < LFO 0.15, CUT2 < LFO -0.15, WIDTH < LFO 0.4),
    preset!("Reed Organ" WAVEA 0.9, WAVEB 0.9, WIDTH 0.45, TUNEB 12.0, LEVELB 0.4, RISE1 0.3, HOLD1 1.0, FALL1 0.5, CUT1 0.6, CUT2 0.65, MIX 0.35, LFORATE 0.57;
        CUT1 < NONE 0.0, CUT2 < NONE 0.0, LEVEL < LFO 0.12),
    preset!("Stone Skipping" RISE1 0.0, HOLD1 0.0, FALL1 0.66, RISE2 0.0, HOLD2 0.0, FALL2 0.58, WAVEA 0.2, WAVEB 0.1, TUNEB 12.0, LEVELB 0.4, CUT1 0.35, CUT2 0.45, VELAMP 0.6, PRE 0.8, MIX 0.5, DECAY 0.65, VOLUME 0.8;
        CUT1 < ENV2 0.5, CUT2 < VELOCITY 0.3),
    preset!("Peat Bass" KEYS 1.0, OCTAVE -1.0, TUNEB -12.0, RISE1 0.05, FALL1 0.6, HOLD1 0.8, RISE2 0.0, HOLD2 0.1, FALL2 0.6, CUT1 0.28, CUT2 0.3, RESO1 0.4, DRIVE 0.7, GLIDE 0.15, TRIGGER 1.0, MIX 0.1, DECAY 0.4;
        CUT1 < ENV2 0.45, CUT2 < ENV2 0.4),
    preset!("Rusted Bell" WAVEA 0.0, WAVEB 0.0, TUNEB 8.0, FINEB 0.4, LEVELB 0.0, RISE1 0.0, HOLD1 0.0, FALL1 0.8, RISE2 0.0, HOLD2 0.0, FALL2 0.72, CUT1 0.75, CUT2 0.75, MIX 0.55, DECAY 0.72, SIZE 0.9;
        PITCHA < OSCB 0.75, CUT1 < NONE 0.0, CUT2 < ENV2 0.2),
    preset!("Fireflies" RISE1 0.2, HOLD1 0.0, FALL1 0.68, LOOP1 1.0, WAVEA 0.1, WAVEB 0.3, TUNEB 7.0, CUT1 0.5, CUT2 0.55, RESO1 0.5, LFORATE 0.42, PRE 0.85, MIX 0.6, DECAY 0.75, VOLUME 0.85;
        CUT1 < RANDOM 0.3, PAN < RANDOM 0.8, CUT2 < ENV1 0.2),
    preset!("Narrow Channel" ROUTE 1.0, CUT1 0.62, CUT2 0.4, RESO1 0.45, RESO2 0.45, RISE1 0.55, FALL1 0.75, WAVEB 0.8, LFORATE 0.2, MIX 0.45, VOLUME 0.7;
        CUT1 < LFO 0.2, CUT2 < LFO 0.2),
    preset!("Wind in Sedge" LEVELA 0.0, LEVELB 0.0, NOISE 1.0, RESO1 0.92, RESO2 0.85, TRACK 1.0, CUT1 0.55, CUT2 0.57, RISE1 0.72, FALL1 0.82, RISE3 0.8, FALL3 0.85, MIX 0.6, DECAY 0.75, VOLUME 0.7;
        CUT1 < ENV3 0.06, CUT2 < LFO 0.05, PAN < LFO 0.5),
    preset!("Feedback Bog" KEYS 2.0, OCTAVE -1.0, WAVEA 0.6, TUNEB -5.0, CUT1 0.35, CUT2 0.45, RESO1 0.6, RISE1 0.75, HOLD1 1.0, DRIVE 0.6, SIZE 0.6, DECAY 0.8, MIX 0.5;
        PITCHB < REVERB 0.3, CUT1 < REVERB 0.6, CUT2 < ENV3 0.3),
    preset!("Heather Strings" ROUTE 2.0, WAVEA 0.5, WAVEB 0.5, FINEB 0.12, CUT1 0.45, CUT2 0.62, RISE1 0.62, HOLD1 1.0, FALL1 0.72, RISE2 0.65, SWIRL 0.8, MIX 0.45, LFORATE 0.52, VOLUME 0.58;
        CUT1 < ENV2 0.25, CUT2 < ENV2 0.15, PITCHB < LFO 0.07),
    preset!("Croak" RISE1 0.0, HOLD1 0.6, FALL1 0.5, OCTAVE -1.0, WAVEA 1.0, WAVEB 1.0, WIDTH 0.6, RESO1 0.75, RESO2 0.6, CUT1 0.38, CUT2 0.5, LFORATE 0.72, LFOSKEW -0.8, MIX 0.25, DRIVE 0.6;
        CUT1 < LFO 0.3, LFORATE < ENV2 0.3, CUT2 < ENV2 0.2),
    preset!("Deep Time" KEYS 2.0, OCTAVE -2.0, ROUTE 3.0, TUNEB 12.0, FINEB 0.03, WAVEA 0.7, WAVEB 0.45, CUT1 0.38, CUT2 0.42, RESO1 0.4, RESO2 0.4, RISE1 0.85, HOLD1 1.0, RISE3 0.92, FALL3 0.94, RISE2 0.85, FALL2 0.88, LOOP2 1.0, SIZE 1.0, DECAY 0.92, MIX 0.65, SWIRL 0.6;
        CUT1 < ENV3 0.35, CUT2 < ENV2 0.35, WIDTH < LFO 0.4, PITCHB < RANDOM 0.05),
];
