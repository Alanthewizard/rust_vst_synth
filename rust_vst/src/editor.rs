use crate::oscillator;
use nih_plug::prelude::Editor;
use nih_plug_egui::{EguiState, create_egui_editor, egui};
use std::sync::{Arc, Mutex};

pub(super) const FRAME_SIZE: usize = 1024;
const FRAME_COLORS: [egui::Color32; 2] = [
    egui::Color32::from_rgb(112, 223, 211),
    egui::Color32::from_rgb(249, 183, 115),
];

// One cycle of the waveform, stored as amplitudes from -1 to 1.
pub(super) type Waveform = [f32; FRAME_SIZE];

struct WaveformEditor {
    frames: [Waveform; 2],
    selected: usize,
    blend: f32,
    previous_point: Option<(usize, f32)>,
}

pub(super) fn create_editor(
    state: Arc<EguiState>,
    playback_waveform: Arc<Mutex<Waveform>>,
) -> Option<Box<dyn Editor>> {
    let editor = WaveformEditor {
        frames: [default_frame(0), default_frame(1)],
        selected: 0,
        blend: 0.0,
        previous_point: None,
    };
    create_egui_editor(
        state,
        editor,
        |ctx, _| ctx.set_visuals(egui::Visuals::dark()),
        move |ctx, _, editor| editor.show(ctx, &playback_waveform),
    )
}

impl WaveformEditor {
    fn show(&mut self, ctx: &egui::Context, playback_waveform: &Mutex<Waveform>) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Wavetable Editor");
            ui.label("Drag left or right to draw one cycle of a waveform.");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.selected, 0, "Waveform A");
                ui.selectable_value(&mut self.selected, 1, "Waveform B");
                if ui.button("Reset waveform").clicked() {
                    self.frames[self.selected] = default_frame(self.selected);
                }
            });

            let (response, painter) = ui.allocate_painter(
                egui::vec2(ui.available_width(), 185.0),
                egui::Sense::click_and_drag(),
            );
            let response = response.on_hover_cursor(egui::CursorIcon::Crosshair);
            self.draw(&response);
            draw_waveform(
                &painter,
                response.rect,
                &self.frames[self.selected],
                FRAME_COLORS[self.selected],
            );

            ui.add_space(8.0);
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
            let (response, painter) =
                ui.allocate_painter(egui::vec2(ui.available_width(), 85.0), egui::Sense::hover());
            draw_waveform(&painter, response.rect, &preview, egui::Color32::LIGHT_BLUE);
        });
    }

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

pub(super) fn default_frame(index: usize) -> Waveform {
    std::array::from_fn(|sample| {
        let phase = sample as f32 / FRAME_SIZE as f32;
        if index == 0 {
            oscillator::sine(phase)
        } else {
            oscillator::triangle(phase)
        }
    })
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

fn draw_waveform(
    painter: &egui::Painter,
    rect: egui::Rect,
    frame: &Waveform,
    color: egui::Color32,
) {
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(18, 24, 32));
    let grid = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(45, 58, 71));
    painter.hline(rect.x_range(), rect.center().y, grid);
    for step in 1..4 {
        let x = rect.left() + rect.width() * step as f32 / 4.0;
        painter.vline(x, rect.y_range(), grid);
    }

    let points: Vec<_> = frame
        .iter()
        .enumerate()
        .map(|(index, amplitude)| {
            let x = rect.left() + rect.width() * index as f32 / (FRAME_SIZE - 1) as f32;
            let y = rect.center().y - *amplitude * (rect.height() / 2.0 - 2.0);
            egui::pos2(x, y)
        })
        .collect();
    painter.add(egui::Shape::line(points, egui::Stroke::new(1.8_f32, color)));
}
