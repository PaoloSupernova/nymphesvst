# Duskmoth and Gulper

Rust synth plugins (VST3 and CLAP) for Ableton Live, FL Studio and other hosts.

![Duskmoth panel](docs/duskmoth.png)

Both are inspired by compact analogue hardware. Their names, panels, code and presets are original.
They are not affiliated with or endorsed by any hardware maker, and contain no hardware firmware,
samples or artwork.

## Duskmoth

A six-voice polysynth.

Signal path, per voice: morphing oscillator (triangle, saw, pulse) + sub + noise, drive, 6 dB
high-pass, 24 dB ladder low-pass, amp. Each voice has its own LFO, which reaches audio rate, and two
envelopes. A global LFO and a stereo reverb are shared.

## Gulper

![Gulper panel](docs/gulper.png)

A deep mono synth. Two oscillators with FM feed a 24 dB ladder low-pass, then four stereo effects:
grit, motion, echo and reverb. Three modulators each pick a shape, a free or tempo-synced rate and
one of 13 targets.

The 32-step sequencer follows the host tempo. Set it to On and hold a key: the pattern starts from
step 1 and transposes to that key. Drag a lane to set the pitch, and click the pad below it to cycle
through play, accent (dot), slide (ramp) and rest (blank).

## Install

| | Copy `Duskmoth.vst3` and `Gulper.vst3` to |
|---|---|
| Windows | `C:\Program Files\Common Files\VST3` |
| macOS | `~/Library/Audio/Plug-Ins/VST3` |

Rescan plugins in the host. The macOS build is not notarised, so clear the quarantine flag once:

    xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/Duskmoth.vst3
    xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/Gulper.vst3

To update, close the host and replace the plugin's file. Projects keep their settings, because each
parameter is stored under a permanent id.

## Panel

Drag a fader or knob, hold Shift for fine moves, double-click for the default, or use the mouse wheel. Drag
the bottom right corner to resize. Save your own sounds with the host's preset or project save.

## Build

    cargo test
    cargo xtask bundle -p duskmoth -p gulper --release

Results go to `target/bundled`. GitHub Actions builds Windows and macOS on each push to `main`;
pushing a tag such as `v0.2.0` publishes a release.

## Add an instrument

`shared/` holds the DSP blocks, parameter table, panel widgets and plugin wrapper.
Copy `instruments/duskmoth` to a new folder, then:

1. Rename the package, and give it a new `NAME`, `CLAP_ID` and 16-byte `VST3_ID` in `lib.rs`.
2. Describe its controls in `params.rs`, its sound in `engine.rs` and its layout in `face.rs`.
3. Add it to `bundler.toml` and to the bundle step in `.github/workflows/build.yml`.

After release, never change an instrument's ids or its parameters' ids: saved projects refer to them.

## Licence

GPL-3.0-or-later, which the VST3 bindings used here require of distributed builds. The Chakra Petch
font is under the SIL Open Font License (`shared/fonts/OFL.txt`).
