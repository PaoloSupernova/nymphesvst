//! Puts plugins in the VST3 folder, takes them out, and works out what is there.
//!
//! On Windows that folder belongs to administrators. The launcher starts a second copy of itself with
//! `--apply`, so Windows shows one permission prompt per batch. That copy trusts nothing it is handed:
//! it checks each package's checksum again, from memory, and writes only inside the VST3 folder.
use crate::catalog::{plain, sha256};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Places {
    /// Plugins
    pub vst3: PathBuf,
    /// The launcher's own notes and downloads
    pub data: PathBuf,
}

impl Places {
    pub fn system() -> Self {
        #[cfg(feature = "local-catalog")]
        if let Some(dir) = std::env::var_os("SUPERNOVA_TEST_DIR").map(PathBuf::from) {
            return Self { vst3: dir.join("vst3"), data: dir.join("data") };
        }
        #[cfg(not(windows))]
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        #[cfg(windows)]
        return Self {
            vst3: windows::folder(&windows_sys::Win32::UI::Shell::FOLDERID_ProgramFilesCommon).join("VST3"),
            data: windows::folder(&windows_sys::Win32::UI::Shell::FOLDERID_LocalAppData).join("Supernova Synths"),
        };
        #[cfg(target_os = "macos")]
        return Self {
            vst3: home.join("Library/Audio/Plug-Ins/VST3"),
            data: home.join("Library/Application Support/Supernova Synths"),
        };
        #[cfg(not(any(windows, target_os = "macos")))]
        Self { vst3: home.join(".vst3"), data: home.join(".local/share/supernova-synths") }
    }
}

fn binary(bundle: &Path, name: &str) -> PathBuf {
    if cfg!(windows) {
        bundle.join("Contents/x86_64-win").join(format!("{name}.vst3"))
    } else if cfg!(target_os = "macos") {
        bundle.join("Contents/MacOS").join(name)
    } else {
        bundle.join("Contents/x86_64-linux").join(format!("{name}.so"))
    }
}

/// Checksum of the plugin binary now in the VST3 folder
pub fn installed_hash(vst3: &Path, name: &str) -> Option<String> {
    let bundle = vst3.join(format!("{name}.vst3"));
    let file = if bundle.is_file() { bundle } else { binary(&bundle, name) };
    fs::read(file).ok().map(|d| sha256(&d))
}

/// What this launcher installed: the version, and the binary's checksum to spot copies put there by hand
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Notes(pub BTreeMap<String, Note>);
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note {
    pub version: String,
    pub sha256: String,
}
impl Notes {
    pub fn load(data: &Path) -> Self {
        fs::read(data.join("installed.json")).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default()
    }
    pub fn save(&self, data: &Path) -> Result<(), String> {
        let text = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        fs::create_dir_all(data).and_then(|_| fs::write(data.join("installed.json"), text)).map_err(|e| e.to_string())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Missing,
    /// There, but not put there by this launcher, so its version is unknown
    ByHand,
    Version(String),
}
pub fn status(places: &Places, notes: &Notes, id: &str, name: &str) -> Status {
    match (installed_hash(&places.vst3, name), notes.0.get(id)) {
        (None, _) => Status::Missing,
        (Some(h), Some(n)) if n.sha256 == h => Status::Version(n.version.clone()),
        _ => Status::ByHand,
    }
}

fn busy(name: &str, e: std::io::Error) -> String {
    format!("Couldn't change {name}. Close your music software and try again. ({e})")
}
/// Windows can rename a plugin that a host has loaded, but not delete it, so ask before touching it.
fn free(bundle: &Path, name: &str) -> Result<(), String> {
    let file = if bundle.is_file() { bundle.to_path_buf() } else { binary(bundle, name) };
    if cfg!(windows) && file.exists() {
        fs::OpenOptions::new().write(true).open(file).map_err(|e| busy(name, e))?;
    }
    Ok(())
}
fn clear(p: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(p),
        Ok(_) => fs::remove_file(p),
        Err(_) => Ok(()),
    }
}

/// Unpacks beside the old copy, swaps the two, and puts the old one back if the swap fails.
pub fn install(vst3: &Path, name: &str, package: &[u8]) -> Result<(), String> {
    if !plain(name) {
        return Err("Unexpected plugin name.".into());
    }
    let (fresh, old, live) = (vst3.join(format!("{name}.new")), vst3.join(format!("{name}.old")), vst3.join(format!("{name}.vst3")));
    fs::create_dir_all(vst3).map_err(|e| format!("Couldn't open the VST3 folder ({e})."))?;
    // an old copy with no live one means an earlier swap was cut short
    if !live.exists() && old.exists() {
        let _ = fs::rename(&old, &live);
    }
    free(&live, name)?;
    clear(&fresh).and_then(|_| clear(&old)).map_err(|e| busy(name, e))?;
    let unpacked = unpack(package, name, &fresh).and_then(|_| {
        if binary(&fresh, name).is_file() { Ok(()) } else { Err(format!("The {name} package is incomplete.")) }
    });
    let swapped = unpacked.and_then(|_| {
        let had = live.exists();
        if had {
            fs::rename(&live, &old).map_err(|e| busy(name, e))?;
        }
        fs::rename(&fresh, &live).map_err(|e| {
            if had {
                let _ = fs::rename(&old, &live);
            }
            busy(name, e)
        })
    });
    let _ = clear(&fresh);
    if swapped.is_ok() {
        let _ = clear(&old);
    }
    swapped
}

/// Moves the plugin aside first, so one that is in use stays whole.
pub fn remove(vst3: &Path, name: &str) -> Result<(), String> {
    if !plain(name) {
        return Err("Unexpected plugin name.".into());
    }
    let (live, old) = (vst3.join(format!("{name}.vst3")), vst3.join(format!("{name}.old")));
    free(&live, name)?;
    clear(&old).and_then(|_| fs::rename(&live, &old)).map_err(|e| busy(name, e))?;
    clear(&old).map_err(|e| busy(name, e))
}

fn unpack(package: &[u8], name: &str, to: &Path) -> Result<(), String> {
    let bad = |e: &dyn std::fmt::Display| format!("Couldn't unpack {name} ({e}).");
    let mut zip = zip::ZipArchive::new(Cursor::new(package)).map_err(|e| bad(&e))?;
    let root = format!("{name}.vst3");
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| bad(&e))?;
        let Some(path) = entry.enclosed_name() else { return Err(bad(&"unsafe path")) };
        let Ok(inner) = path.strip_prefix(&root) else { continue };
        if !inner.components().all(|c| matches!(c, Component::Normal(_))) {
            return Err(bad(&"unsafe path"));
        }
        let target = to.join(inner);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|e| bad(&e))?;
            continue;
        }
        if entry.is_symlink() {
            return Err(bad(&"unexpected link"));
        }
        let mut data = Vec::new();
        entry.by_ref().take(300_000_000).read_to_end(&mut data).map_err(|e| bad(&e))?;
        total += data.len() as u64;
        if total >= 300_000_000 {
            return Err(bad(&"too large"));
        }
        fs::create_dir_all(target.parent().unwrap_or(to)).and_then(|_| fs::write(&target, data)).map_err(|e| bad(&e))?;
        #[cfg(unix)]
        if entry.unix_mode().is_some_and(|m| m & 0o111 != 0) {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).map_err(|e| bad(&e))?;
        }
    }
    Ok(())
}

pub enum Change {
    /// Name, package checksum, package
    Install(String, String, PathBuf),
    Remove(String),
}
impl Change {
    fn apply(&self, vst3: &Path) -> Result<(), String> {
        match self {
            Change::Install(name, hash, package) => {
                let data = fs::read(package).map_err(|e| format!("Couldn't read the {name} download ({e})."))?;
                if sha256(&data) != *hash {
                    return Err(format!("The {name} download changed on disk, so it was not installed."));
                }
                install(vst3, name, &data)
            }
            Change::Remove(name) => remove(vst3, name),
        }
    }
}

/// The administrator copy's whole job: `--apply install NAME HASH FILE remove NAME ...`
/// Its exit code has a bit set for each change that failed.
pub fn apply_args(vst3: &Path, args: &[String]) -> i32 {
    let mut rest = args.iter().cloned();
    let (mut n, mut failed) = (0, 0);
    while let Some(verb) = rest.next() {
        let change = match (verb.as_str(), rest.next()) {
            ("install", Some(name)) => match (rest.next(), rest.next()) {
                (Some(hash), Some(file)) => Change::Install(name, hash, file.into()),
                _ => return -1,
            },
            ("remove", Some(name)) => Change::Remove(name),
            _ => return -1,
        };
        if change.apply(vst3).is_err() {
            failed |= 1 << n;
        }
        n += 1;
    }
    failed
}

/// Applies changes directly where this user may write, otherwise through one permission prompt.
pub fn apply(places: &Places, changes: &[Change]) -> Vec<Result<(), String>> {
    #[cfg(windows)]
    if !writable(&places.vst3) {
        return changes.chunks(30).flat_map(windows::elevated).collect();
    }
    changes.iter().map(|c| c.apply(&places.vst3)).collect()
}

#[cfg(windows)]
fn writable(dir: &Path) -> bool {
    let probe = dir.join(".supernova-check");
    let ok = fs::create_dir_all(dir).and_then(|_| fs::write(&probe, b"")).is_ok();
    let _ = fs::remove_file(probe);
    ok
}

#[cfg(windows)]
pub mod windows {
    use super::Change;
    use std::ffi::{OsStr, OsString};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};
    use windows_sys::core::GUID;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows_sys::Win32::UI::Shell::{SHGetKnownFolderPath, ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};

    pub fn folder(id: &GUID) -> PathBuf {
        // SAFETY: on success the call hands over a NUL-terminated string, which is copied and then freed
        unsafe {
            let mut p = std::ptr::null_mut();
            let ok = SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p) == 0;
            let len = if ok { (0..).take_while(|&i| *p.add(i) != 0).count() } else { 0 };
            let path = if ok { OsString::from_wide(std::slice::from_raw_parts(p, len)) } else { OsString::new() };
            CoTaskMemFree(p as _);
            path.into()
        }
    }

    pub fn alert(text: &str) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};
        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
        // SAFETY: both strings end in NUL and outlive the call
        unsafe {
            MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide("Supernova Synths").as_ptr(), MB_ICONERROR);
        }
    }

    /// Runs a program as administrator, with Windows' own prompt. `wait` returns its exit code.
    pub fn run_as_admin(program: &Path, args: &str, wait: bool) -> Result<u32, String> {
        let wide = |s: &OsStr| -> Vec<u16> { s.encode_wide().chain([0]).collect() };
        let (verb, file, args) = (wide(OsStr::new("runas")), wide(program.as_os_str()), wide(OsStr::new(args)));
        // SAFETY: the structure is plain data, and its strings outlive the call
        unsafe {
            let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
            info.fMask = SEE_MASK_NOCLOSEPROCESS;
            info.lpVerb = verb.as_ptr();
            info.lpFile = file.as_ptr();
            info.lpParameters = args.as_ptr();
            if ShellExecuteExW(&mut info) == 0 {
                return Err("Windows needs your permission to change the VST3 folder.".into());
            }
            let mut code = 0;
            if wait && !info.hProcess.is_null() {
                WaitForSingleObject(info.hProcess, INFINITE);
                GetExitCodeProcess(info.hProcess, &mut code);
            }
            CloseHandle(info.hProcess);
            Ok(code)
        }
    }

    pub fn elevated(changes: &[Change]) -> Vec<Result<(), String>> {
        let mut args = String::from("--apply");
        for c in changes {
            // names and hashes are plain, and Windows paths cannot contain quotes
            args += &match c {
                Change::Install(name, hash, file) => format!(" install {name} {hash} \"{}\"", file.display()),
                Change::Remove(name) => format!(" remove {name}"),
            };
        }
        let run = std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| run_as_admin(&exe, &args, true));
        changes.iter().enumerate().map(|(i, c)| match &run {
            Ok(code) if code & (1 << i) == 0 => Ok(()),
            Ok(_) => {
                let (Change::Install(name, ..) | Change::Remove(name)) = c;
                Err(format!("Couldn't change {name}. Close your music software and try again."))
            }
            Err(e) => Err(e.clone()),
        }).collect()
    }
}
