use nih_plug_egui::egui;
use std::sync::Mutex;

const FRAME_SIZE: usize = 1024;

// One cycle of the waveform, stored as amplitudes from -1 to 1.
type Waveform = [f32; FRAME_SIZE];

struct WaveformEditor {
    frames: [Waveform; 2],
    selected: usize,
    blend: f32,
    previous_point: Option<(usize, f32)>,
}

impl WaveformEditor {
    fn draw(&mut self, response: &egui::Response) {
        let primary_down = response.ctx.input(|input| input.pointer.primary_down());
        let drawing = response.is_pointer_button_down_on() && primary_down;
        if drawing || response.clicked() || response.drag_stopped_by(egui::PointerButton::Primary) {
            if let Some(pointer) = response.interact_pointer_pos() {
                let rect = response.rect;
                // Scale the mouse coordinates to 0 through 1 and clamp them to the canvas.
                let x = ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                let y = ((pointer.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
                // X picks the sample index. Flip Y so the top is +1 and the bottom is -1.
                let index = (x * (FRAME_SIZE - 1) as f32).round() as usize;
                let amplitude = 1.0 - 2.0 * y;
                let previous = self.previous_point.unwrap_or((index, amplitude));
                draw_segment(
                    &mut self.frames[self.selected],
                    previous,
                    (index, amplitude),
                );
                self.previous_point = Some((index, amplitude));
            }
        }
        if !drawing {
            // Forget the last point so the next stroke starts on its own.
            self.previous_point = None;
        }
    }
}

fn draw_segment(frame: &mut Waveform, start: (usize, f32), end: (usize, f32)) {
    let (start_index, start_amplitude) = start;
    let (end_index, end_amplitude) = end;
    if start_index == end_index {
        frame[end_index] = end_amplitude;
        return;
    }

    // A fast drag can skip sample positions. Fill the gap with a straight line.
    let first = start_index.min(end_index);
    let last = start_index.max(end_index);
    let distance = end_index as f32 - start_index as f32;
    for (offset, sample) in frame[first..=last].iter_mut().enumerate() {
        let fraction = ((first + offset) as f32 - start_index as f32) / distance;
        *sample = start_amplitude + (end_amplitude - start_amplitude) * fraction;
    }
}

impl WaveformEditor {
    fn show_blend(&mut self, ui: &mut egui::Ui, playback_waveform: &Mutex<Waveform>) {
        ui.add(egui::Slider::new(&mut self.blend, 0.0..=1.0).text("Blend A → B"));
        // Mix matching samples from both waveforms for the preview.
        // A blend of 0 shows waveform A, and a blend of 1 shows waveform B.
        let preview = std::array::from_fn(|index| {
            let a = self.frames[0][index];
            let b = self.frames[1][index];
            a + (b - a) * self.blend
        });
        // The oscillator plays the same waveform shown in the preview.
        *playback_waveform.lock().unwrap() = preview;
    }
}
