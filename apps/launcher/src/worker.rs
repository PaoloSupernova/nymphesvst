//! Slow work, off the window's thread: checking, downloading, installing.
use crate::catalog::{newer, Catalog};
use crate::install::{self, Change, Note, Notes, Places, Status};
use crate::net::Net;
use std::collections::BTreeMap;
use std::fs;
use std::sync::mpsc::{Receiver, Sender};

#[derive(Debug)]
pub enum Job {
    Check,
    Install(Vec<String>),
    Remove(String),
    UpdateLauncher,
}

pub enum News {
    /// The synth list, and what is installed
    List(Catalog, BTreeMap<String, Status>),
    Picture(String, image::RgbaImage),
    /// Synth (or "" for the launcher), 0..1; above 1 means installing
    Progress(String, f32),
    /// The job ended: a message, and true if it is a problem
    Done(String, bool),
    /// The new launcher is starting
    Quit,
}

pub struct Worker {
    pub places: Places,
    pub net: Net,
    pub send: Box<dyn Fn(News) + Send>,
    pub catalog: Option<Catalog>,
}

pub fn run(places: Places, jobs: Receiver<Job>, send: Sender<News>, wake: impl Fn() + Send + 'static) {
    let send = Box::new(move |n| {
        let _ = send.send(n);
        wake();
    });
    let mut w = Worker { places, net: Net::default(), send, catalog: None };
    for job in jobs {
        w.job(job);
    }
}

impl Worker {
    pub fn job(&mut self, job: Job) {
        let result = match job {
            Job::Check => self.check(),
            Job::Install(ids) => self.install(&ids),
            Job::Remove(id) => self.remove(&id),
            Job::UpdateLauncher => self.update_launcher(),
        };
        self.list();
        match result {
            Ok(text) => (self.send)(News::Done(text, false)),
            Err(text) => (self.send)(News::Done(text, true)),
        }
    }

    fn list(&self) {
        if let Some(c) = &self.catalog {
            let notes = Notes::load(&self.places.data);
            let state = c.synths.iter().map(|s| (s.id.clone(), install::status(&self.places, &notes, &s.id, &s.name))).collect();
            (self.send)(News::List(c.clone(), state));
        }
    }

    fn check(&mut self) -> Result<String, String> {
        let kept = self.places.data.join("catalog.json");
        let fresh = self.net.catalog().and_then(|d| Catalog::parse(&d).map(|c| (c, d)));
        let result = match fresh {
            Ok((c, data)) => {
                let _ = fs::create_dir_all(&self.places.data).and_then(|_| fs::write(&kept, data));
                self.catalog = Some(c);
                Ok(String::new())
            }
            Err(e) => {
                // offline: show the last list, so installed synths can still be removed
                if self.catalog.is_none() {
                    self.catalog = fs::read(&kept).ok().and_then(|d| Catalog::parse(&d).ok());
                }
                Err(e)
            }
        };
        self.list();
        self.pictures();
        result
    }

    /// Panel pictures, kept on disk under their checksum
    fn pictures(&self) {
        let Some(c) = &self.catalog else { return };
        let dir = self.places.data.join("pictures");
        let _ = fs::create_dir_all(&dir);
        for s in &c.synths {
            let path = dir.join(format!("{}.png", s.picture.sha256));
            let kept = fs::read(&path).ok().filter(|d| crate::catalog::sha256(d) == s.picture.sha256);
            let data = kept.or_else(|| {
                let d = self.net.file(c, &s.picture, |_| {}).ok()?;
                let _ = fs::write(&path, &d);
                Some(d)
            });
            if let Some(img) = data.and_then(|d| image::load_from_memory_with_format(&d, image::ImageFormat::Png).ok()) {
                let img = img.resize(720, 720, image::imageops::FilterType::CatmullRom).to_rgba8();
                (self.send)(News::Picture(s.id.clone(), img));
            }
        }
    }

    fn install(&mut self, ids: &[String]) -> Result<String, String> {
        let c = self.catalog.clone().ok_or("The synth list hasn't loaded yet.")?;
        let downloads = self.places.data.join("downloads");
        fs::create_dir_all(&downloads).map_err(|e| format!("Couldn't save the download ({e})."))?;
        let (mut changes, mut chosen, mut problems) = (vec![], vec![], vec![]);
        for s in c.synths.iter().filter(|s| ids.contains(&s.id)) {
            let Some(f) = s.files.here() else {
                problems.push(format!("{} has no version for this computer.", s.name));
                continue;
            };
            (self.send)(News::Progress(s.id.clone(), 0.0));
            let got = self.net.file(&c, f, |n| (self.send)(News::Progress(s.id.clone(), n as f32 / f.size.max(1) as f32)));
            let path = downloads.join(&f.file);
            match got.and_then(|d| fs::write(&path, d).map_err(|e| format!("Couldn't save the download ({e})."))) {
                Ok(()) => {
                    changes.push(Change::Install(s.name.clone(), f.sha256.clone(), path));
                    chosen.push(s);
                }
                Err(e) => problems.push(e),
            }
        }
        for s in &chosen {
            (self.send)(News::Progress(s.id.clone(), 2.0));
        }
        let results = install::apply(&self.places, &changes);
        let mut notes = Notes::load(&self.places.data);
        let mut done = vec![];
        for (s, r) in chosen.iter().zip(results) {
            match (r, install::installed_hash(&self.places.vst3, &s.name)) {
                (Ok(()), Some(sha256)) => {
                    notes.0.insert(s.id.clone(), Note { version: s.version.clone(), sha256 });
                    done.push(s.name.as_str());
                }
                (Ok(()), None) => problems.push(format!("{} is missing after installing.", s.name)),
                (Err(e), _) => problems.push(e),
            }
        }
        for c in &changes {
            if let Change::Install(_, _, path) = c {
                let _ = fs::remove_file(path);
            }
        }
        notes.save(&self.places.data).map_err(|e| format!("Couldn't save the launcher's notes ({e})."))?;
        problems.dedup();
        if problems.is_empty() {
            Ok(format!("{} ready. Rescan plugins in your music software.", done.join(", ")))
        } else {
            Err(problems.join(" "))
        }
    }

    fn remove(&mut self, id: &str) -> Result<String, String> {
        let c = self.catalog.as_ref().ok_or("The synth list hasn't loaded yet.")?;
        let s = c.synths.iter().find(|s| s.id == id).ok_or("That synth isn't in the list.")?;
        (self.send)(News::Progress(s.id.clone(), 2.0));
        install::apply(&self.places, &[Change::Remove(s.name.clone())]).remove(0)?;
        let mut notes = Notes::load(&self.places.data);
        notes.0.remove(id);
        notes.save(&self.places.data)?;
        Ok(format!("{} removed.", s.name))
    }

    fn update_launcher(&mut self) -> Result<String, String> {
        let c = self.catalog.as_ref().ok_or("The synth list hasn't loaded yet.")?;
        if !newer(&c.launcher.version, crate::VERSION) {
            return Ok("The launcher is up to date.".into());
        }
        let f = c.launcher.files.here().ok_or("Download the new launcher from the releases page.")?;
        let data = self.net.file(c, f, |n| (self.send)(News::Progress(String::new(), n as f32 / f.size.max(1) as f32)))?;
        (self.send)(News::Progress(String::new(), 2.0));
        replace_launcher(&self.places, &f.file, &data)?;
        (self.send)(News::Quit);
        Ok(String::new())
    }
}

/// Runs the new setup program, which waits for this copy to close and reopens the launcher
#[cfg(windows)]
fn replace_launcher(places: &Places, file: &str, data: &[u8]) -> Result<(), String> {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = places.data.join("downloads");
    let path = dir.join(file);
    let hold = |e: std::io::Error| format!("Couldn't save the new launcher ({e}).");
    fs::create_dir_all(&dir).and_then(|_| fs::write(&path, data)).map_err(hold)?;
    // while this handle is open others may read the file, but not change it
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(&path).map_err(hold)?;
    if fs::read(&path).map_err(hold)? != data {
        return Err("The new launcher changed on disk, so it was not started.".into());
    }
    install::windows::run_as_admin(&path, "/S", false).map_err(|_| "Windows needs your permission to update the launcher.".to_string())?;
    drop(held);
    Ok(())
}

/// Swaps the .app this copy is running from, and opens the new one
#[cfg(target_os = "macos")]
fn replace_launcher(_: &Places, _: &str, data: &[u8]) -> Result<(), String> {
    let by_hand = "Couldn't replace the launcher. Move it to Applications and try again, or download the new one from the releases page.";
    let exe = std::env::current_exe().map_err(|_| by_hand)?;
    let app = exe.ancestors().nth(3).filter(|a| a.extension().is_some_and(|e| e == "app")).ok_or(by_hand)?;
    let dir = app.parent().ok_or(by_hand)?;
    let (stage, old) = (dir.join(".supernova-new"), dir.join(".supernova-old"));
    let _ = fs::remove_dir_all(&stage);
    let _ = fs::remove_dir_all(&old);
    let zip = stage.join("new.zip");
    fs::create_dir_all(&stage).and_then(|_| fs::write(&zip, data)).map_err(|_| by_hand)?;
    let ok = std::process::Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&zip).arg(&stage).status().is_ok_and(|s| s.success());
    let fresh = stage.join("Supernova Synths.app");
    if !ok || !fresh.is_dir() {
        let _ = fs::remove_dir_all(&stage);
        return Err(by_hand.into());
    }
    fs::rename(app, &old).map_err(|_| by_hand)?;
    if fs::rename(&fresh, app).is_err() {
        let _ = fs::rename(&old, app);
        return Err(by_hand.into());
    }
    let _ = fs::remove_dir_all(&old);
    let _ = fs::remove_dir_all(&stage);
    std::process::Command::new("/usr/bin/open").arg("-n").arg(app).spawn().map_err(|_| by_hand)?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn replace_launcher(_: &Places, _: &str, _: &[u8]) -> Result<(), String> {
    Err("Download the new launcher from the releases page.".into())
}
