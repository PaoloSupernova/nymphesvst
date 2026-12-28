# Supernova Synths

Seven Rust synth plugins (VST3 and CLAP) for Ableton Live, FL Studio and other hosts, with a launcher
that installs them and keeps them up to date.

![The launcher](docs/launcher.png)

The synths are inspired by compact analogue hardware. Their names, panels, code and presets are original.
They are not affiliated with or endorsed by any hardware maker, and contain no hardware firmware,
samples or artwork.

## Duskmoth

![Duskmoth panel](docs/duskmoth.png)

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

## Mirepool

![Mirepool panel](docs/mirepool.png)

A two-note synth for drones and slow, washed-out sounds. Hold one key and both oscillators play it;
hold two and each takes one. Drone mode sounds without a key and follows the last one played.

Twin 12 dB filters run in series, as a band, in parallel, or split left and right. Three rise, hold
and fall envelopes can loop. The reverb has pre-delay and an ensemble-style swirl.

Drag from an output (top) to an input (bottom) to patch a cable, then set its amount below. Pull a
cable off its input, or double-click the input, to unplug it. One output can feed many inputs.
Cables are read once per sample, so oscillators, noise and the reverb can modulate too.

## Lugworm

![Lugworm panel](docs/lugworm.png)

A bass synth: one oscillator, square subs one and two octaves down, and an 18 dB three-pole filter
that whistles at full resonance. Grit clips lopsidedly for even harmonics, with its own tone and
blend. Latch holds the last note. A ten by ten patch bay does the rest.

## Pipistrelle

![Pipistrelle panel](docs/pipistrelle.png)

A two-note synth with three oscillators and a ring modulator for each pair of them. Two keys split
oscillators A and B; C follows either key, or stays fixed. The 12 dB filter sweeps from low-pass
through band-pass to high-pass, and both envelopes can loop. The tape echo syncs to the host, and
Wear makes it duller, coarser and less steady. Twelve by twelve patch bay.

## Moonjelly

![Moonjelly panel](docs/moonjelly.png)

Three analogue-style oscillators with sync and FM, three wavetable oscillators and noise share one
filter. Mono stacks all six on a note, Trio gives each of three notes a pair, and Six gives each note
one oscillator. Set the order to Next to rotate through them. There are eight wavetables, five
envelopes that can loop and five LFOs.

The grid has four layers. On Play, the pads are a keyboard in the chosen scale: slide a pressed pad
to bend or open the sound. On Notes, Lane A and Lane B, each pad is one of 64 steps. Click to cycle
play, accent (dot), slide (bar) and rest; drag to set the value. The lanes move any two targets per
step. Set the sequencer to Running and hold a key or chord, or switch on Hold note.

## Toktokkie

![Toktokkie panel](docs/toktokkie.png)

A two-voice drum synth. Tune moves the pitch and the filter together, Timbre opens the filter and
spreads the second oscillator, and Morph runs from sine through square, twin and FM to metal. Drone
holds a voice open, so its pattern bends the pitch instead of striking.

Each voice has a pattern of 2 to 16 steps with its own length and clock division, so the two drift
apart and meet again. Hits are spread evenly; click a step to move the first one there. Patterns lock
to the host's song position. Keys below middle C play voice 1, the rest play voice 2.

## Install

Download the launcher from the [latest release](https://github.com/PaoloSupernova/nymphesvst/releases/latest):

- **Windows:** run `Supernova-Synths-Setup.exe`. It isn't signed, so Windows may say it protected
  your PC: choose More info, then Run anyway.
- **macOS:** unzip `Supernova-Synths-macOS.zip` and move the app to Applications. It isn't notarised,
  so allow the first launch under System Settings > Privacy & Security.

Install the synths you want, then rescan plugins in the host. Updates keep your projects' settings,
because each parameter is stored under a permanent id.

The launcher puts plugins in `C:\Program Files\Common Files\VST3` or `~/Library/Audio/Plug-Ins/VST3`.
To install by hand, unzip a synth from the release into that folder.

## The launcher

`apps/launcher` is a small native program. On opening, it reads `catalog.json` from the latest GitHub
release and compares versions. Each download is checked against its SHA-256 in that list, unpacked
beside the old copy, and swapped in; if the swap fails, the old copy goes back. A plugin that is in
use is left alone. New synths appear in the list without a launcher update.

On Windows, plugins belong in a folder that needs administrator rights. The launcher starts a second
copy of itself for that step, so there is one permission prompt per batch, and that copy checks the
downloads again.

## Panel

Drag a fader or knob, hold Shift for fine moves, double-click for the default, or use the mouse wheel. Drag
the bottom right corner to resize. Save your own sounds with the host's preset or project save.

## Build

    cargo test --workspace --features supernova-synths/local-catalog
    cargo xtask bundle -p lugworm --release
    cargo run -p supernova-synths

Plugins go to `target/bundled`. GitHub Actions builds Windows and macOS on each push to `main`, and
installs the result on a clean Windows machine.

## Publish an update

1. Raise `version` in the `Cargo.toml` of each synth you changed, or of `apps/launcher`. The launcher
   offers an update only when that number goes up. A change in `shared/` affects all the synths.
2. Raise the version in the top `Cargo.toml`, which names the release, and push to `main`.
3. On GitHub, open Actions, choose publish, then Run workflow. The release appears if the checks pass.

## Add an instrument

`shared/` holds the DSP blocks, parameter table, panel widgets and plugin wrapper.
Copy `instruments/lugworm` to a new folder, then:

1. Rename the package, and give it a new `NAME`, `CLAP_ID` and 16-byte `VST3_ID` in `lib.rs`.
2. Describe its controls in `params.rs`, its sound in `engine.rs` and its layout in `face.rs`.
3. Add it to `bundler.toml`, to `SYNTHS` in `.github/workflows/build.yml` and to
   `packaging/synths.toml`, with a picture of its panel in `docs/`.

After release, never change an instrument's ids or its parameters' ids: saved projects refer to them.

## Licence

GPL-3.0-or-later, which the VST3 bindings used here require of distributed builds. The Chakra Petch
font is under the SIL Open Font License (`shared/fonts/OFL.txt`).
