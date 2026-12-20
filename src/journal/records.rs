//! Only medals and personal bests are persistent. Value 0 means no time yet.
use super::*;
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_record(i: u32) -> u32;
    fn nanhu_store(badges: u32, lap: u32, trial: u32);
}
#[cfg(not(target_arch = "wasm32"))]
fn path() -> Option<std::path::PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|s| std::path::PathBuf::from(s).join(".local/share"))
        })?;
    Some(root.join("Nanhu").join("records-v1.txt"))
}
#[cfg(not(target_arch = "wasm32"))]
fn write(row: [u32; 3]) -> std::io::Result<()> {
    if let Some(file) = path() {
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        let [b, l, t] = row;
        std::fs::write(&temp, format!("{b} {l} {t}\n"))?;
        std::fs::rename(temp, file)?;
    }
    Ok(())
}
impl Game {
    fn records_row(&self) -> [u32; 3] {
        let ticks = |t: Option<f32>| t.map_or(0, |t| (t * 100.).round() as u32);
        [
            self.journal.records.badges as u32,
            ticks(self.journal.records.lap),
            ticks(self.best_trial),
        ]
    }
    fn restore_records(&mut self, [badges, lap, trial]: [u32; 3]) {
        let seconds = |ticks: u32| {
            (1..=8_640_000)
                .contains(&ticks)
                .then_some(ticks as f32 / 100.)
        };
        self.best_trial = seconds(trial);
        self.journal.records = Records {
            badges: if badges <= 63 { badges as u8 } else { 0 },
            lap: seconds(lap),
        };
    }
    pub fn load_records(&mut self) -> [u32; 3] {
        #[cfg(target_arch = "wasm32")]
        let row = unsafe { [nanhu_record(0), nanhu_record(1), nanhu_record(2)] };
        #[cfg(not(target_arch = "wasm32"))]
        let row = path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|data| {
                data.split_whitespace()
                    .map(str::parse::<u32>)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()
            })
            .and_then(|values| values.try_into().ok())
            .unwrap_or_default();
        self.restore_records(row);
        self.records_row()
    }
    pub fn save_records(&self, saved: &mut [u32; 3]) {
        let row = self.records_row();
        if row == *saved {
            return;
        }
        *saved = row;
        #[cfg(target_arch = "wasm32")]
        unsafe {
            nanhu_store(row[0], row[1], row[2]);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Err(e) = write(row) {
            eprintln!("无法保存校园记录 {e}");
        }
    }
}
#[test]
fn only_medals_and_valid_personal_bests_survive_resets() {
    let mut g = Game::default();
    g.restore_records([3, 6123, 9750]);
    g.reset_round(true);
    g.reset_round(false);
    assert_eq!(g.records_row(), [3, 6123, 9750]);
    assert_eq!(g.progress(Run), (0, 16));
    assert_eq!(g.progress(Photos), (0, 3));
    g.restore_records([255, u32::MAX, 0]);
    assert_eq!(g.records_row(), [0; 3]);
}
