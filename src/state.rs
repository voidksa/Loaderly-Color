use serde::{Deserialize, Serialize};
use std::path::PathBuf;
pub const START: [&str; 8] = [
    "#7054EF", "#397BFA", "#14B8AC", "#72CF78", "#FFCB48", "#FF8555", "#FF525E", "#E664B1",
];
#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub dark: bool,
    pub auto: bool,
    pub mute: bool,
    pub background: bool,
    pub volume: u8,
    pub hotkey: String,
    pub recent: Vec<String>,
}

fn path() -> std::io::Result<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "LOCALAPPDATA"))?;
    Ok(PathBuf::from(root).join("Loaderly/Color/native.json"))
}

impl Default for Config {
    fn default() -> Self {
        Self {
            dark: false,
            auto: false,
            mute: false,
            background: true,
            volume: 80,
            hotkey: "Ctrl+Shift+C".into(),
            recent: vec![],
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let mut config: Self = path()
            .and_then(std::fs::read)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        config.normalize();
        config
    }

    fn normalize(&mut self) {
        self.volume = self.volume.min(100);
        self.recent
            .retain(|value| crate::color::parse_hex(value).is_some());
        self.recent.truncate(START.len());
    }

    pub fn remember(&mut self, hex: &str) {
        self.recent.retain(|entry| entry != hex);
        self.recent.insert(0, hex.into());
        self.recent.truncate(START.len());
    }

    pub fn save(&self) -> std::io::Result<()> {
        let file = path()?;
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let temp = file.with_extension("tmp");
        std::fs::write(&temp, serde_json::to_vec(self)?)?;
        std::fs::rename(temp, file)
    }

    pub fn palette(&self) -> &[String] {
        static DEFAULTS: std::sync::OnceLock<[String; 8]> = std::sync::OnceLock::new();
        if self.recent.is_empty() {
            DEFAULTS.get_or_init(|| START.map(String::from))
        } else {
            &self.recent
        }
    }
}

#[test]
fn history_is_valid_bounded_and_most_recent_first() {
    let mut config = Config {
        volume: 150,
        recent: vec!["#XYZ123".into(), "bad".into()],
        ..Default::default()
    };
    config.normalize();
    assert_eq!(config.volume, 100);
    assert!(config.recent.is_empty());
    for n in 0..10 {
        config.remember(&format!("#{n:06X}"));
    }
    config.remember("#000005");
    assert_eq!(config.recent.len(), 8);
    assert_eq!(config.recent[0], "#000005");
    assert_eq!(config.recent[1], "#000009");
    assert_eq!(config.recent.iter().filter(|v| *v == "#000005").count(), 1);
}
