mod oscillator;

fn main() {
    let sample_rate: u32 = 44100;
    let seconds: u32 = 3;
    let frequency = 440.0;
    let volume = 0.15;
    let sample_count = sample_rate * seconds;
    let mut samples: Vec<i16> = Vec::new();

    for sample_number in 0..sample_count {
        let sample = oscillator::sine_sample(sample_number, frequency, sample_rate);
        let quiet_sample = sample * volume;
        let saved_sample = (quiet_sample * 32767.0) as i16;
        samples.push(saved_sample);
    }
    save_wav(samples, sample_rate);
    println!("Created sine.wav. Open it in an audio player to hear the sine wave!");
}

fn save_wav(samples: Vec<i16>, sample_rate: u32) {
    let mut bytes: Vec<u8> = Vec::new();
    let data_size = samples.len() as u32 * 2;
    let file_size = 36 + data_size;
    let bytes_per_second = sample_rate * 2;

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&file_size.to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&bytes_per_second.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());

    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write("sine.wav", &bytes).expect("Could not save sine.wav");
}

// /// This function determines the sample format, which depends on your system,
// /// then starts the synth, passing along the audio graph that will generate
// /// the sound to be played.
// fn run_output(audio_graph: Box<dyn AudioUnit>) {
//     let host = cpal::default_host();
//     let device = host
//         .default_output_device()
//         .expect("failed to find a default output device");
//     let config = device.default_output_config().unwrap();
//     match config.sample_format() {
//         SampleFormat::F32 => run_synth::<f32>(audio_graph, device, config.into()),
//         SampleFormat::I16 => run_synth::<i16>(audio_graph, device, config.into()),
//         SampleFormat::U16 => run_synth::<u16>(audio_graph, device, config.into()),

//         _ => panic!("Unsupported format"),
//     }
// }

// /// This function takes an audio graph as an input, along with some the audio
// /// device and config, and starts a thread that will play the audio. The thread
// /// will loop infinitely until the programme exits.
// fn run_synth<T: SizedSample + FromSample<f64>>(
//     mut audio_graph: Box<dyn AudioUnit>,
//     device: Device,
//     config: StreamConfig,
// ) {
//     std::thread::spawn(move || {
//         let sample_rate = config.sample_rate as f64;
//         audio_graph.set_sample_rate(sample_rate);

//         // This is a function that is used to get the next audio sample. It is
//         // written using the closure syntax, so looks a bit different from
//         // normal function definition.
//         let mut next_value = move || {
//             let (left, right) = audio_graph.get_stereo();
//             (left as f64, right as f64)
//         };
//         let channels = config.channels as usize;
//         let err_fn = |err| eprintln!("an error occurred on stream: {err}");
//         let stream = device
//             .build_output_stream(
//                 config,
//                 move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
//                     write_data(data, channels, &mut next_value)
//                 },
//                 err_fn,
//                 None,
//             )
//             .unwrap();

//         stream.play().unwrap();
//         loop {
//             std::thread::sleep(std::time::Duration::from_millis(1));
//         }
//     });
// }

// /// This function is passed to the output audio stream and is used to generate
// /// audio samples and send them to the audio device.
// fn write_data<T: SizedSample + FromSample<f64>>(
//     output: &mut [T],
//     channels: usize,
//     next_sample: &mut dyn FnMut() -> (f64, f64),
// ) {
//     for frame in output.chunks_mut(channels) {
//         let sample = next_sample();
//         let left: T = T::from_sample(sample.0);
//         let right: T = T::from_sample(sample.1);

//         for (channel, sample) in frame.iter_mut().enumerate() {
//             *sample = if channel & 1 == 0 { left } else { right };
//         }
//     }
// }

