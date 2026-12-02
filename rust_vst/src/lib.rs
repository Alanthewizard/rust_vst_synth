use fundsp::prelude::{
    hammond_hz, multipass, reverb_stereo, sine, sine_hz, soft_saw_hz, square_hz,
};
use fundsp::prelude::AudioUnit;
use nih_plug::prelude::*;
use std::sync::Arc;

pub struct Synth {
    params: Arc<SynthParams>,

    audio_graph: Box<dyn AudioUnit>,
}

#[derive(Params)]//no params yet
struct SynthParams {}


impl Default for Synth {
    fn default() -> Self {
        let params = Arc::new(SynthParams {});
        let audio_graph = create_c_major();
        Self { params, audio_graph }
    }
}

impl Plugin for Synth {

    const NAME: &'static str = "My Synth";
    const VENDOR: &'static str = " alan and ross";
    const URL: &'static str = "url url url.url.url";
    const EMAIL: &'static str = "email email email ";

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

   //no input chanel /and stereo output
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
//required
    type SysExMessage = ();
    type BackgroundTask = ();




    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let sample_rate = buffer_config.sample_rate as f64;

        self.audio_graph.set_sample_rate(sample_rate);

        return true;
    }

    fn process(

        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for frame in buffer.iter_samples() {
            let (left, right) = self.audio_graph.get_stereo();
            for (channel, sample) in frame.into_iter().enumerate() {
                *sample = if channel & 1 == 0 { left } else { right };
            }
        }


        ProcessStatus::Normal
        
    }
}//write data but for daw



impl Vst3Plugin for Synth {

    const VST3_CLASS_ID: [u8; 16] = *b"ALANROSSDSPSYNTH";

    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_vst3!(Synth);





pub fn create_sine_440() -> Box<dyn AudioUnit> {
    let synth = sine_hz::<f32>(440.0);
    Box::new(synth)
}




/// C major chord created by summing waves! Sine by default, but try uncommenting
/// the other wave types.
pub fn create_c_major() -> Box<dyn AudioUnit> {
    let synth = sine_hz::<f32>(261.6) + sine_hz::<f32>(329.628) + sine_hz::<f32>(391.995);
    // let synth = square_hz::<f32>(261.6) + square_hz::<f32>(329.628) + square_hz::<f32>(391.995);
    // let synth = soft_saw_hz::<f32>(261.6) + soft_saw_hz::<f32>(329.628) + soft_saw_hz::<f32>(391.995);
    // let synth = hammond_hz::<f32>(261.6) + hammond_hz::<f32>(329.628) + hammond_hz::<f32>(391.995);

    Box::new(synth)
}

// /// Load and play a sample
// fn create_sample() -> Box<dyn AudioUnit> {
//     let wave =
//         Arc::new(Wave64::load("samples/closed_high_hat.wav").expect("Could not find sample file."));
//     let left = wave64(&wave, 0, None);
//     let right = wave64(&wave, 1, None);
//     let synth = left | right;

//     Box::new(synth)
// }

// /// Load and play a sample, but this time we add reverb
// fn create_sample_with_reverb() -> Box<dyn AudioUnit> {
//     let wave =
//         Arc::new(Wave64::load("samples/closed_high_hat.wav").expect("Could not find sample file."));
//     let left = wave64(&wave, 0, None);
//     let right = wave64(&wave, 1, None);
//     let synth = (left | right) >> (multipass() & (0.2 * reverb_stereo(10.0, 3.0)));

//     Box::new(synth)
// }

// // Simple FM synthesiser taken from the FunDSP docs
// fn create_simple_fm() -> Box<dyn AudioUnit> {
//     // Frequency
//     let f = 440.0;
//     // Modulation index
//     let m = 5.0;
//     let synth = (sine_hz(f) * f * m + f) >> sine();

//     Box::new(synth)
// }