//! One soundtrack per application, independent of fast travel or restarting a round.
use super::*;
const DEFAULT_VOLUME: u8 = 8;
const LIMIT: u8 = 30;

#[derive(Clone, Copy)]
struct Mix {
    volume: u8,
    muted: bool,
    gain: f32,
}
impl Default for Mix {
    fn default() -> Self {
        Self {
            volume: DEFAULT_VOLUME,
            muted: false,
            gain: 0.,
        }
    }
}
impl Mix {
    fn adjust(&mut self, delta: i8) {
        if delta == 0 {
            self.muted = !self.muted;
        } else {
            let value = if self.muted { 0 } else { self.volume };
            let level = value.saturating_add_signed(delta).min(LIMIT);
            self.muted = level == 0;
            if !self.muted {
                self.volume = level;
            }
        }
    }
    fn step(&mut self, dt: f32, paused: bool, map: bool) {
        if paused || self.muted {
            self.gain = 0.;
            return;
        }
        let target = self.volume as f32 * if map { 0.005 } else { 0.01 };
        let ramp = dt.clamp(0., 0.1) * 0.115;
        self.gain += (target - self.gain).clamp(-ramp, ramp);
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct Output {
    sink: rodio::Sink,
    _stream: rodio::OutputStream,
}
#[cfg(all(not(target_arch = "wasm32"), not(local_track)))]
const TRACK: &[u8] = &[];
#[cfg(all(not(target_arch = "wasm32"), local_track))]
const TRACK: &[u8] = include_bytes!("../web/zhuoyue.mp3");
#[cfg(not(target_arch = "wasm32"))]
impl Output {
    fn open() -> Option<Self> {
        if !cfg!(local_track) {
            return None;
        }
        let (stream, handle) = rodio::OutputStream::try_default().ok()?;
        let sink = rodio::Sink::try_new(&handle).ok()?;
        sink.pause();
        sink.set_volume(0.);
        sink.append(rodio::Decoder::new_looped(std::io::Cursor::new(TRACK)).ok()?);
        Some(Self {
            sink,
            _stream: stream,
        })
    }
    fn play(&self, gain: f32) -> bool {
        self.sink.set_volume(gain);
        if gain > 0. {
            self.sink.play()
        } else {
            self.sink.pause()
        }
        !self.sink.empty()
    }
}

#[cfg(target_arch = "wasm32")]
struct Output;
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_music(gain: f32, enabled: i32) -> i32;
}
#[cfg(target_arch = "wasm32")]
impl Output {
    fn open() -> Option<Self> {
        Some(Self)
    }
    fn play(&self, gain: f32) -> bool {
        // The browser adapter owns the audio element and activation gesture.
        unsafe { nanhu_music(gain, 1) != 0 }
    }
}

pub struct Music {
    mix: Mix,
    output: Option<Output>,
    available: bool,
}
impl Music {
    pub fn new(scripted: bool) -> Self {
        let output = if scripted || !cfg!(local_track) {
            None
        } else {
            Output::open()
        };
        Self {
            available: output.is_some(),
            mix: Mix::default(),
            output,
        }
    }
    pub fn status(&self) -> String {
        if !self.available {
            "音乐暂不可用".into()
        } else if self.mix.muted {
            "已静音".into()
        } else {
            format!("{}%", self.mix.volume)
        }
    }
    pub fn update(&mut self, g: &mut Game, paused: bool) {
        if !cfg!(local_track) {
            return;
        }
        let old = self.mix.gain;
        let key = if is_key_pressed(KeyCode::P) {
            Some(0)
        } else if is_key_pressed(KeyCode::LeftBracket) {
            Some(-2)
        } else if is_key_pressed(KeyCode::RightBracket) {
            Some(2)
        } else {
            None
        };
        if let Some(delta) = key {
            self.mix.adjust(delta);
        }
        self.mix.step(get_frame_time(), paused, g.map);
        if let Some(output) = &self.output
            && (self.mix.gain != old || key.is_some() || cfg!(target_arch = "wasm32"))
        {
            self.available = output.play(self.mix.gain);
        }
        if key.is_some() && !paused {
            g.say(format!("卓越之歌    /    {}", self.status()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(local_track))]
    #[test]
    fn public_build_does_not_open_an_audio_device() {
        assert!(Music::new(false).output.is_none());
    }

    #[test]
    fn soft_start_map_duck_pause_and_mute_survive_resume() {
        let mut mix = Mix::default();
        mix.step(0.016, false, false);
        assert!(mix.gain > 0. && mix.gain < 0.003);
        for _ in 0..90 {
            mix.step(0.016, false, false);
        }
        assert!((mix.gain - 0.08).abs() < 0.0001);
        for _ in 0..90 {
            mix.step(0.016, false, true);
        }
        assert!((mix.gain - 0.04).abs() < 0.0001);
        mix.adjust(2);
        mix.step(0.016, true, false);
        assert_eq!(mix.gain, 0.);
        mix.adjust(0);
        mix.step(0.016, false, false);
        assert_eq!(mix.gain, 0.);
        mix.adjust(0);
        assert_eq!(mix.volume, 10);
        for _ in 0..40 {
            mix.adjust(2);
        }
        assert_eq!(mix.volume, LIMIT);
        for _ in 0..40 {
            mix.adjust(-2);
        }
        assert!(mix.muted);
        mix.adjust(2);
        assert_eq!(mix.volume, 2);
    }

    #[cfg(all(not(target_arch = "wasm32"), local_track))]
    #[test]
    #[ignore = "requires an audio output device and briefly plays the soundtrack"]
    fn output_plays_pauses_and_resumes() {
        use std::{thread::sleep, time::Duration};
        let audio = Output::open().expect("no audio output");
        let wait = || sleep(Duration::from_millis(450));
        assert!(audio.play(0.08));
        wait();
        let playing = audio.sink.get_pos();
        assert!(playing > Duration::ZERO);
        audio.play(0.);
        wait();
        let at = audio.sink.get_pos();
        wait();
        assert_eq!(audio.sink.get_pos(), at);
        audio.play(0.08);
        wait();
        assert!(audio.sink.get_pos() > at);
    }
    #[cfg(all(not(target_arch = "wasm32"), local_track))]
    #[test]
    fn bundled_song_decodes_and_repeats_after_the_end() {
        use rodio::Source;
        let mut song = rodio::Decoder::new_looped(std::io::Cursor::new(TRACK)).unwrap();
        let rate = usize::from(song.channels()) * song.sample_rate() as usize;
        assert_eq!(rate, 88200);
        let first: Vec<i16> = song.by_ref().take(rate * 2).collect();
        assert!(first.iter().any(|x| x.unsigned_abs() > 100));
        let sample = song.skip(rate * 150).take(rate * 7).collect::<Vec<_>>();
        assert_eq!(sample.len(), rate * 7);
        assert!(
            sample
                .as_chunks::<2>()
                .0
                .iter()
                .enumerate()
                .any(|(i, _)| sample.get(i * 2..i * 2 + first.len()) == Some(&first[..]))
        );
    }
}
