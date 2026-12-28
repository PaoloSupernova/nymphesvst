//! `catalog.json`, written by `packaging/release.py` for each release.
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Deserialize)]
pub struct Catalog {
    pub schema: u32,
    pub tag: String,
    pub launcher: Launcher,
    pub synths: Vec<Synth>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Launcher {
    pub version: String,
    #[serde(flatten)]
    pub files: Files,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Synth {
    pub id: String,
    /// Also the plugin's file name
    pub name: String,
    pub kind: String,
    pub about: String,
    pub version: String,
    pub picture: File,
    #[serde(flatten)]
    pub files: Files,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Files {
    pub windows: Option<File>,
    pub macos: Option<File>,
    pub linux: Option<File>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct File {
    pub file: String,
    pub sha256: String,
    pub size: u64,
}

impl Files {
    pub fn here(&self) -> Option<&File> {
        if cfg!(windows) {
            self.windows.as_ref()
        } else if cfg!(target_os = "macos") {
            self.macos.as_ref()
        } else {
            self.linux.as_ref()
        }
    }
}

/// Names become file names and command arguments, so only plain ones are accepted.
pub fn plain(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && !s.starts_with('.')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        && !s.contains("..")
}

impl Catalog {
    pub fn parse(json: &[u8]) -> Result<Self, String> {
        let mut c: Catalog = serde_json::from_slice(json).map_err(|e| format!("The synth list is damaged ({e})."))?;
        if c.schema != 1 {
            return Err("The synth list needs a newer launcher. Download it from the releases page.".into());
        }
        let file = |f: &File| plain(&f.file) && f.sha256.len() == 64 && f.size <= 200_000_000;
        let files = |f: &Files| [&f.windows, &f.macos, &f.linux].into_iter().flatten().all(file);
        if !plain(&c.tag) || !files(&c.launcher.files) {
            return Err("The synth list is damaged.".into());
        }
        c.synths.retain(|s| plain(&s.id) && plain(&s.name) && !s.name.contains('.') && file(&s.picture) && files(&s.files));
        Ok(c)
    }
}

pub fn sha256(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// True when `new` is a later version than `old`, comparing number by number
pub fn newer(new: &str, old: &str) -> bool {
    let parts = |v: &str| -> Vec<u64> { v.split('.').map(|p| p.parse().unwrap_or(0)).collect() };
    parts(new) > parts(old)
}
