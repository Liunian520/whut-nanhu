use super::*;
use std::fmt::Write;

const WARMUP: usize = 90;
const SAMPLES: usize = 360;
const MODES: [&str; 3] = ["walk", "drive", "bird"];

pub struct Benchmark {
    report: String,
    intervals: Vec<f64>,
    cpu: Vec<f64>,
    light: Vec<f64>,
}

impl Benchmark {
    pub fn new() -> Self {
        Self {
            report: String::new(),
            intervals: Vec::with_capacity(SAMPLES),
            cpu: Vec::with_capacity(SAMPLES),
            light: Vec::with_capacity(SAMPLES),
        }
    }

    pub fn starts_scene(frame: usize) -> bool {
        frame.is_multiple_of(WARMUP + SAMPLES)
    }

    pub fn pose(frame: usize) -> Option<Game> {
        Some(match frame.checked_div(WARMUP + SAMPLES)? {
            0 => Game::default(),
            1 => Game {
                driving: true,
                p: pt(-19., 663.),
                pitch: 0.067,
                yaw: 0.042,
                ..Game::default()
            },
            2 => Game {
                bird: true,
                zoom: 14.,
                pitch: 0.95,
                p: pt(0., 223.),
                ..Game::default()
            },
            _ => return None,
        })
    }

    pub fn record(&mut self, frame: usize, interval: f64, cpu: f64, light: f64) {
        let index = frame % (WARMUP + SAMPLES);
        if index < WARMUP {
            return;
        }
        self.intervals.push(interval * 1000.);
        self.cpu.push(cpu * 1000.);
        self.light.push(light * 1000.);
        if self.intervals.len() == SAMPLES {
            let (med, p95) = summarize(&mut self.intervals);
            let (cm, cp) = summarize(&mut self.cpu);
            let (lm, lp) = summarize(&mut self.light);
            let line = format!(
                "NANHU_BENCH {} n={SAMPLES} {}x{} dpi={:.2} frame_ms={med:.3}/{p95:.3} prep_ms={cm:.3}/{cp:.3} light_ms={lm:.3}/{lp:.3}",
                MODES[frame / (WARMUP + SAMPLES)],
                (screen_width() * screen_dpi_scale()).round() as u32,
                (screen_height() * screen_dpi_scale()).round() as u32,
                screen_dpi_scale(),
            );
            macroquad::logging::info!("{}", line);
            writeln!(self.report, "{line}").unwrap();
            self.intervals.clear();
            self.cpu.clear();
            self.light.clear();
        }
    }

    pub fn finish(self) {
        #[cfg(not(target_arch = "wasm32"))]
        std::fs::write("nanhu-frame-benchmark.txt", self.report).expect("write benchmark report");
    }
}

fn summarize(samples: &mut [f64]) -> (f64, f64) {
    samples.sort_unstable_by(f64::total_cmp);
    let n = samples.len();
    (
        (samples[(n - 1) / 2] + samples[n / 2]) * 0.5,
        samples[(n * 95).div_ceil(100) - 1],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_median_and_nearest_rank_p95() {
        let mut samples = (1..=20).rev().map(f64::from).collect::<Vec<_>>();
        assert_eq!(summarize(&mut samples), (10.5, 19.));
    }
}
