use std::f64::consts::PI;
use std::f32::consts::TAU;

pub fn sine_sample(sample_number: u32, frequency: f64, sample_rate: u32) -> f64 {
    let time = sample_number as f64 / sample_rate as f64;
    let angle = 2.0 * PI * frequency * time;
    let sample = angle.sin();
    return sample;
}
#[derive(Clone, Copy)]
pub enum Waveform {
    Sine,
    Square,
    Saw,
    Triangle,
}
pub fn sine(phase: f32) -> f32 {
    (phase * TAU).sin()
}
pub fn square(phase:f32,pulse_width:f32) -> f32 {
    if phase<pulse_width {  
        1.0
    } 
    else{ 
        -1.0
    }
}
pub fn saw(phase: f32) -> f32 {
    2.0 * phase - 1.0
}
pub fn triangle(phase: f32) -> f32 {
    1.0 - 4.0 * (phase - 0.5).abs()
}
pub fn sample(waveform: Waveform, phase: f32, pulse_width: f32) -> f32 {
    match waveform {
        Waveform::Sine => sine(phase),
        Waveform::Square => square(phase, pulse_width),
        Waveform::Saw => saw(phase),
        Waveform::Triangle => triangle(phase),
    }
}


///wavetables
pub struct Wavetable {
    frames: Vec<Vec<f32>>,//we are scrolling through the frames of teh wavetable basically
}
impl Wavetable {
    ///  one-frame table from function like `oscillator::saw`,
    pub fn from_fn(size: usize, wave: impl Fn(f32) -> f32) -> Self {
        let table = (0..size).map(|i| wave(i as f32 / size as f32)).collect();
        Self { frames: vec![table] }
    }
        //from image idk if it works
    // pub fn from_image(bytes: &[u8], frame_count: u32) -> Self {
    //     let imga = image::load_from_memory(bytes).expect("can't decode image chucklenuts").to_luma8();
    //     let band_height = imga.height() / frame_count;
    //
    //     let mut frames = Vec::new();
    //
    //     for frame in 0..frame_count {
    //
    //         let top = frame * band_height;
    //         let mut table = Vec::new();
    //
    //
    //         for x in 0..imga.height() {
    //             // average height ofblack pixels in columns
    //            // let mut sum = 1.0;
    //             let mut sum = 0.0;
    //
    //             let mut count = 0.0;
    //
    //             for y in top..top + band_height {
    //                 if imga.get_pixel(x, y).0[0] < 128 {
    //                     sum += (y - top) as f32;
    //                     count += 1.0;
    //                 }
    //             }
    //             assert!(count >= 0.0, "this column  {x} in this frame {frame}has no line chucklenuts");
    //
    //             
    //             let row = sum / count as f32;
    //             table.push(1.0 - 2.0 * row / (band_height - 1) as f32);
    //         }

    //         frames.push(normalize(table));//
    //     }

    //     Self { frames }
    // }
    pub fn sample(&self, phase: f32, position: f32) -> f32 {

        let last = self.frames.len() - 1;//last frame

        let pos = position.clamp(0.0, 1.0) * last as f32;

        let lower = pos.floor() as usize;
        let upper = (lower + 1).min(last);

        let blend = pos - lower as f32;

        let a = read(&self.frames[lower], phase);
        let b = read(&self.frames[upper], phase);

        a + (b - a) * blend
    }
}
fn read(frame: &[f32], phase: f32) -> f32 {

    let x = phase * frame.len() as f32;
    let i = x.floor() as usize % frame.len();
    let j = (i + 1) % frame.len();
    let t = x - x.floor();

    return frame[i] + (frame[j] - frame[i]) * t;
}

fn normalize(mut table: Vec<f32>) -> Vec<f32> {
    let mean = table.iter().sum::<f32>() / table.len() as f32;
    for value in table.iter_mut() {
        *value -= mean;
    }

    let peak = table.iter().fold(0.0_f32, |max, value| max.max(value.abs()));
    assert!(peak > 0.0, "frame is a flat line, there is nothing to play");

    for value in table.iter_mut() {
        *value /= peak;
    }
    return table;
}