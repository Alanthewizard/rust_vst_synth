use nih_plug::prelude::*;
use std::f32::consts::TAU;
use std::sync::Arc;

const VOLUME: f32 = 0.15;
const FADE_MS: f32 = 5.0;

#[derive(Params)]
struct SynthParams {}

struct ActiveNote {
    channel: u8,
    pitch: u8,
    voice_id: Option<i32>,
}

struct RustVstSynth {
    params: Arc<SynthParams>,
    sample_rate: f32,
    phase: f32,
    frequency: f32,
    active_note: Option<ActiveNote>,
    gain: Smoother<f32>,
}

impl Default for RustVstSynth {
    fn default() -> Self {
        Self {
            params: Arc::new(SynthParams {}),
            sample_rate: 44_100.0,
            phase: 0.0,
            frequency: 0.0,
            active_note: None,
            gain: Smoother::new(SmoothingStyle::Linear(FADE_MS)),
        }
    }
}

impl RustVstSynth {
    fn handle_note(&mut self, event: PluginNoteEvent<Self>) {
        match event {
            NoteEvent::NoteOn {
                channel,
                note,
                voice_id,
                velocity,
                ..
            } if velocity > 0.0 => {
                self.active_note = Some(ActiveNote {
                    channel,
                    pitch: note,
                    voice_id,
                });
                self.frequency = util::midi_note_to_freq(note);
                self.gain.set_target(self.sample_rate, VOLUME * velocity);
            }
            NoteEvent::NoteOff {
                channel,
                note,
                voice_id,
                ..
            }
            | NoteEvent::NoteOn {
                channel,
                note,
                voice_id,
                ..
            } => {
                if let Some(active) = &self.active_note
                    && active.channel == channel
                    && active.pitch == note
                    && (voice_id.is_none()
                        || active.voice_id.is_none()
                        || active.voice_id == voice_id)
                {
                    self.active_note = None;
                    self.gain.set_target(self.sample_rate, 0.0);
                }
            }
            _ => (),
        }
    }

    fn next_sample(&mut self) -> f32 {
        let sample = (self.phase * TAU).sin() * self.gain.next();
        self.phase += self.frequency / self.sample_rate;
        self.phase = self.phase.fract();
        sample
    }
}

impl Plugin for RustVstSynth {
    const NAME: &'static str = "Rust VST Synth";
    const VENDOR: &'static str = "Rust VST Synth";
    const URL: &'static str = "https://github.com/Alanthewizard/rust_vst_synth";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;

    type SysExMessage = ();
    type BackgroundTask = ();

  //ross
    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = config.sample_rate;
        true
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.frequency = 0.0;
        self.active_note = None;
        self.gain.reset(0.0);
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut next_event = context.next_event();
        for (index, channels) in buffer.iter_samples().enumerate() {
            while let Some(event) = next_event {
                if event.timing() > index as u32 {
                    break;
                }
                self.handle_note(event);
                next_event = context.next_event();
            }

            let sample = self.next_sample();
            for output in channels {
                *output = sample;
            }
        }
        ProcessStatus::KeepAlive
    }
}

impl Vst3Plugin for RustVstSynth {
    const VST3_CLASS_ID: [u8; 16] = *b"RustVstSynthSine";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_vst3!(RustVstSynth);
