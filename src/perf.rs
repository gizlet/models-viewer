use crate::text::{Align, Fonts};
use crate::ui::{self, rect};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const HISTORY: usize = 48;
const WIDTH: f32 = 222.0;
const HEIGHT: f32 = 104.0;
const GRAPH_HEIGHT: f32 = 27.0;
const GRAPH_MAX_MS: f32 = 50.0;
const GRAPH_MARK_MS: f32 = 1000.0 / 30.0;

pub struct Sample {
    pub frame: Duration,
    pub cpu: Duration,
    pub present: Duration,
    pub wait: Duration,
    pub stage_triangles: usize,
    pub shadow_triangles: usize,
}

#[derive(Default)]
pub struct Hud {
    pub visible: bool,
    samples: VecDeque<Sample>,
    next_refresh: Option<Instant>,
    rows: [String; 3],
}

fn milliseconds(duration: Duration) -> f32 {
    duration.as_secs_f32() * 1000.0
}

impl Hud {
    pub fn reset(&mut self) {
        self.samples.clear();
        self.next_refresh = None;
        self.rows = Default::default();
    }

    pub fn record(&mut self, sample: Sample, target_fps: i32, now: Instant) {
        if self.samples.len() == HISTORY {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
        if self.next_refresh.is_some_and(|next| now < next) {
            return;
        }
        self.next_refresh = Some(now + Duration::from_millis(250));

        let count = self.samples.len() as f32;
        let mut total = Duration::ZERO;
        let mut worst = Duration::ZERO;
        let mut cpu = Duration::ZERO;
        let mut present = Duration::ZERO;
        let mut wait = Duration::ZERO;
        let mut peak_triangles = 0;
        let mut peak_shadow = 0;
        for sample in &self.samples {
            total += sample.frame;
            worst = worst.max(sample.frame);
            cpu += sample.cpu;
            present += sample.present;
            wait += sample.wait;
            peak_triangles = peak_triangles.max(sample.stage_triangles);
            peak_shadow = peak_shadow.max(sample.shadow_triangles);
        }
        let fps = count / total.as_secs_f32().max(f32::EPSILON);
        self.rows = [
            format!("{fps:.1} / {target_fps} FPS    Max {:.1} ms", milliseconds(worst)),
            format!(
                "CPU {:.1}   Present {:.1}   Wait {:.1} ms",
                milliseconds(cpu) / count,
                milliseconds(present) / count,
                milliseconds(wait) / count,
            ),
            format!("3D peak {peak_triangles}   Shadow {peak_shadow}"),
        ];
    }

    pub fn draw(&self, fonts: &mut Fonts, right: f32, bottom: f32, view_size: (i32, i32)) {
        let left = right - WIDTH;
        let top = bottom - HEIGHT;
        ui::panel(rect(left, top, WIDTH, HEIGHT), ui::alpha(ui::INK, 0.91));
        let graph_left = left + 10.0;
        let graph_width = WIDTH - 20.0;
        let graph_bottom = top + 93.0;
        fonts.text("PERF", graph_left, top + 7.0, 11.0, ui::SUN, Align::Left);
        let resolution = format!("{} x {}", view_size.0, view_size.1);
        fonts.text(&resolution, right - 10.0, top + 7.0, 11.0, ui::MUTED, Align::Right);
        let rows = if self.samples.is_empty() {
            ["-- / -- FPS    Max -- ms", "CPU --   Present --   Wait -- ms", "3D peak --   Shadow --"]
        } else {
            self.rows.each_ref().map(String::as_str)
        };
        for (index, row) in rows.into_iter().enumerate() {
            let color = if index == 0 { ui::TEXT } else { ui::MUTED };
            fonts.text(row, graph_left, top + 21.0 + index as f32 * 14.0, 11.0, color, Align::Left);
        }

        let spacing = graph_width / HISTORY as f32;
        let offset = HISTORY - self.samples.len();
        for (index, sample) in self.samples.iter().enumerate() {
            let frame_ms = milliseconds(sample.frame);
            let height = GRAPH_HEIGHT * (frame_ms / GRAPH_MAX_MS).clamp(0.0, 1.0);
            let color = if frame_ms > GRAPH_MARK_MS { ui::SUN } else { ui::rgb(0x73c2a1) };
            let bar_x = graph_left + (offset + index) as f32 * spacing;
            ui::fill(rect(bar_x, graph_bottom - height, spacing - 1.0, height), color);
        }
        let marker = graph_bottom - GRAPH_HEIGHT * GRAPH_MARK_MS / GRAPH_MAX_MS;
        ui::fill(rect(graph_left, marker, graph_width, 1.0), ui::alpha(ui::TEXT, 0.32));
    }
}
