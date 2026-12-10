mod editor;
mod oscillator;

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use oscillator::Wavetable;
use std::sync::{Arc, Mutex};

const VOLUME: f32 = 0.15;
const FADE_MS: f32 = 5.0;
const VOICES: usize = 8;

#[derive(Params)]
struct SynthParams {
    #[persist = "editor-state"]
    editor_state: Arc<EguiState>,
}
struct Voice{
    active_note: Option<ActiveNote>,
    phase:f32,
    frequency:f32,
    gain: Smoother<f32>,
    age: u32,
}

impl Voice{
    fn new()->Self{
        Self{
            active_note: None,
            phase: 0.0,
            frequency: 0.0,
            gain: Smoother::new(SmoothingStyle::Linear(FADE_MS)),
            age: 0,
        }
    }
    fn next_sample(&mut self, sample_rate: f32, wavetable: &Wavetable) -> f32 {
        
        let wave = wavetable.sample(self.phase, 0.0);
        let sample = wave * self.gain.next();
        self.phase += self.frequency / sample_rate;
        self.phase = self.phase.fract();
        sample
    }
}


struct ActiveNote {
    channel: u8,
    pitch: u8,
    voice_id: Option<i32>,
}

struct RustVstSynth {
    params: Arc<SynthParams>,
    sample_rate: f32,
    voices: Vec<Voice>,
    note_counter: u64,
    wavetable: Wavetable,
    playback_waveform: Arc<Mutex<editor::Waveform>>,
}

impl Default for RustVstSynth {
    fn default() -> Self {
        let wavetable = Wavetable::from_fn(editor::FRAME_SIZE, oscillator::sine);
        Self {
            params: Arc::new(SynthParams {
                editor_state: EguiState::from_size(640, 450),
            }),
            sample_rate: 44_100.0,
            voices: (0..VOICES).map(|_| Voice::new()).collect(),
            note_counter: 0,
            wavetable,
            playback_waveform: Arc::new(Mutex::new(editor::default_frame(0))),
        }
    }
}

impl RustVstSynth {
    fn pick_voice(&self)->usize{//pick afree voice, release old
        self.voices.iter().enumerate().min_by_key(|(_,voice)|(voice.active_note.is_some(),voice.age)).map(|(index,_)|index).unwrap()
    }
    fn handle_note(&mut self, event: PluginNoteEvent<Self>) {
        match event {
            NoteEvent::NoteOn {
                channel,
                note,
                voice_id,
                velocity,
                ..
            } if velocity > 0.0 => {
                let voice_index = self.pick_voice();
                let voice = &mut self.voices[voice_index];
                voice.active_note = Some(ActiveNote {channel,pitch: note,voice_id,
                });
                voice.frequency = util::midi_note_to_freq(note);
                voice.gain.set_target(self.sample_rate, velocity * VOLUME);
                voice.age = self.note_counter as u32;
                self.note_counter += 1;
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
                for voice in &mut self.voices{
                    if let Some(active) = &voice.active_note
                    && active.channel == channel
                    && active.pitch == note
                    && (voice_id.is_none()
                        || active.voice_id.is_none()
                        || active.voice_id == voice_id)
                {
                    voice.active_note = None;
                    voice.gain.set_target(self.sample_rate, 0.0);
                }
                }
                
            }
            _ => (),
        }
    }

    fn next_sample(&mut self) -> f32 {
        let mut sample = 0.00;
        for voice in &mut self.voices {
            sample += voice.next_sample(self.sample_rate, &self.wavetable);
        }
        return sample;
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

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create_editor(
            self.params.editor_state.clone(),
            self.playback_waveform.clone(),
        )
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
         for voice in &mut self.voices {
            voice.phase = 0.0;
            voice.frequency = 0.0;
            voice.active_note = None;
            voice.gain.reset(0.0);
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Keep playing the last waveform if the GUI is updating it.
        if let Ok(waveform) = self.playback_waveform.try_lock() {
            self.wavetable.set_first_frame(waveform.as_slice());
        }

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

//cargo nih-plug bundle rust_vst --release
