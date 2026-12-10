# Running Rust VST Synth

Install Rust and Cargo, then clone the repository.

```sh
git clone https://github.com/Alanthewizard/rust_vst_synth.git
cd rust_vst_synth/rust_vst
```

## Play the VST3 on macOS

You’ll need the Xcode Command Line Tools and a DAW that supports VST3 instruments.
From the `rust_vst` directory, build the plugin and copy it to your user VST3 folder.

```sh
sh bundle-vst3.sh
mkdir -p "$HOME/Library/Audio/Plug-Ins/VST3"
ditto target/bundled/RustVstSynth.vst3 "$HOME/Library/Audio/Plug-Ins/VST3/RustVstSynth.vst3"
```

Open a DAW with VST3 support and rescan its plugins if needed. Add **Rust VST Synth**
to an instrument track and play or draw A4 (MIDI note 69). You should hear a 440 Hz
sine wave while the note is held. Open the editor, draw on Waveform A, or move
the Blend slider toward Waveform B to hear the sound change. Release the note
to return to silence.

The plugin lives in `src/lib.rs`. The DAW gives `process()` a block of audio
samples to fill. MIDI events change the pitch or volume, and the oscillator
remembers where it is in the waveform between blocks. A short volume fade at
the start and end of a note helps prevent clicks.

## Run the sine-wave WAV example

Run the WAV example from the same `rust_vst` directory.

```sh
cargo run
```

This creates `sine.wav` in the current directory: three seconds of a 440 Hz
sine wave at low volume. Open the file in an audio player to listen.

`src/oscillator.rs` generates one sample at a time. `src/main.rs` sets the
frequency and volume and writes the samples into a mono, 16-bit WAV file.
Change `frequency` in `main.rs` to try another pitch, such as 220 Hz.

The example itself uses only Rust's standard library. To run it without
downloading the plugin dependencies, use these commands
instead from the `rust_vst` directory:

```sh
rustc --edition=2024 src/main.rs -o /tmp/rust-vst-sine-example
/tmp/rust-vst-sine-example
```

## Understanding the example

Start with `main()` in `src/main.rs`. It loops through three seconds of samples,
asks `sine_sample()` for each value, lowers the volume, and adds it to a list.
Then `save_wav()` writes the list to a file. You can leave the WAV header details
until you understand the sound generation.

In `src/oscillator.rs`, the math is:

```text
time = sample number / samples per second
angle = 2 * pi * frequency * time
sample = sin(angle)
```

This example calculates each sample from its time and uses a fixed pitch.
There is no fade at the ends, so playback may click slightly when the tone
starts or stops.
