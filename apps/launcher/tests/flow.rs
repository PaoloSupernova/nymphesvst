//! The launcher's work from end to end, against a server on this computer and a temporary folder.
//! cargo test -p supernova-synths --features local-catalog
use launcher::catalog::{newer, sha256, Catalog};
use launcher::install::{apply_args, install, Notes, Places, Status};
use launcher::net::Net;
use launcher::worker::{Job, News, Worker};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type Files = Arc<Mutex<HashMap<String, Vec<u8>>>>;

fn serve(files: Files) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut first = String::new();
            r.read_line(&mut first).unwrap();
            let mut line = String::from("-");
            while line.trim() != "" {
                line.clear();
                r.read_line(&mut line).unwrap();
            }
            let path = first.split(' ').nth(1).unwrap().trim_start_matches('/').to_string();
            let body = files.lock().unwrap().get(&path).cloned();
            let code = if body.is_some() { "200 OK" } else { "404 Not Found" };
            let body = body.unwrap_or_default();
            let _ = write!(s, "HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = s.write_all(&body);
        }
    });
    base
}

fn inner(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.vst3/Contents/x86_64-win/{name}.vst3")
    } else if cfg!(target_os = "macos") {
        format!("{name}.vst3/Contents/MacOS/{name}")
    } else {
        format!("{name}.vst3/Contents/x86_64-linux/{name}.so")
    }
}
fn package(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
    for (path, text) in entries {
        z.start_file(*path, zip::write::SimpleFileOptions::default().unix_permissions(0o755)).unwrap();
        z.write_all(text.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}
fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("supernova-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Publishes two synths, Moth and Eel, at a version. Their plugin files hold "NAME VERSION".
fn publish(files: &Files, version: &str) {
    let system = if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "macos" } else { "linux" };
    let mut f = files.lock().unwrap();
    let mut add = |name: String, data: Vec<u8>| {
        let e = serde_json::json!({ "file": name, "sha256": sha256(&data), "size": data.len() });
        f.insert(name, data);
        e
    };
    let mut png = Cursor::new(vec![]);
    image::RgbaImage::new(8, 6).write_to(&mut png, image::ImageFormat::Png).unwrap();
    let synths: Vec<_> = ["Moth", "Eel"].map(|name| {
        let zip = package(&[(&inner(name), &format!("{name} {version}")), ("LICENSE", "text")]);
        serde_json::json!({
            "id": name.to_lowercase(), "name": name, "kind": "Synth", "about": "Test", "version": version, "future": true,
            "picture": add(format!("{name}.png"), png.get_ref().clone()),
            system: add(format!("{name}-{version}.zip"), zip),
        })
    }).into();
    let c = serde_json::json!({ "schema": 1, "tag": "v1", "launcher": { "version": "0.0.1" }, "synths": synths });
    f.insert("catalog.json".into(), c.to_string().into_bytes());
}

struct Rig {
    w: Worker,
    seen: Arc<Mutex<Vec<News>>>,
}
impl Rig {
    fn new(places: &Places) -> Self {
        let seen: Arc<Mutex<Vec<News>>> = Default::default();
        let log = seen.clone();
        let send = Box::new(move |n| log.lock().unwrap().push(n));
        Self { w: Worker { places: places.clone(), net: Net::default(), send, catalog: None }, seen }
    }
    /// Runs a job; returns its closing message, whether it failed, and Moth's and Eel's status
    fn go(&mut self, job: Job) -> (String, bool, [Status; 2]) {
        self.seen.lock().unwrap().clear();
        self.w.job(job);
        let seen = self.seen.lock().unwrap();
        let state = seen.iter().rev().find_map(|n| match n {
            News::List(_, s) => Some(["moth", "eel"].map(|i| s[i].clone())),
            _ => None,
        });
        let Some(News::Done(text, bad)) = seen.last() else { panic!("no closing message") };
        (text.clone(), *bad, state.unwrap_or([Status::Missing, Status::Missing]))
    }
}

#[test]
fn installs_updates_and_removes() {
    let files = Files::default();
    std::env::set_var("SUPERNOVA_CATALOG", serve(files.clone()));
    let dir = folder("flow");
    let places = Places { vst3: dir.join("vst3"), data: dir.join("data") };
    let read = |name: &str| std::fs::read_to_string(places.vst3.join(inner(name))).unwrap();
    let both = || Job::Install(vec!["moth".into(), "eel".into()]);
    let v = |s: &str| Status::Version(s.into());
    let mut rig = Rig::new(&places);

    let (_, bad, _) = rig.go(Job::Check);
    assert!(bad, "nothing published yet");

    publish(&files, "1.9.0");
    let (_, bad, state) = rig.go(Job::Check);
    assert!(!bad);
    assert_eq!(state, [Status::Missing, Status::Missing]);
    assert_eq!(rig.seen.lock().unwrap().iter().filter(|n| matches!(n, News::Picture(..))).count(), 2);

    // a copy put there by hand is recognised and replaced
    install(&places.vst3, "Moth", &package(&[(&inner("Moth"), "older")])).unwrap();
    assert_eq!(rig.go(Job::Check).2, [Status::ByHand, Status::Missing]);
    let (text, bad, state) = rig.go(both());
    assert!(!bad, "{text}");
    assert_eq!(state, [v("1.9.0"), v("1.9.0")]);
    assert_eq!((read("Moth").as_str(), read("Eel").as_str()), ("Moth 1.9.0", "Eel 1.9.0"));

    // an update is offered, then applied
    publish(&files, "1.10.0");
    assert_eq!(rig.go(Job::Check).2, [v("1.9.0"), v("1.9.0")]);
    assert!(newer("1.10.0", "1.9.0") && !newer("1.9.0", "1.10.0") && !newer("1.9.0", "1.9.0"));
    assert_eq!(rig.go(Job::Install(vec!["moth".into()])).2, [v("1.10.0"), v("1.9.0")]);

    // a damaged download changes nothing, and does not stop the other synth
    publish(&files, "2.0.0");
    rig.go(Job::Check);
    files.lock().unwrap().get_mut("Moth-2.0.0.zip").unwrap()[20] ^= 1;
    let (text, bad, state) = rig.go(both());
    assert!(bad && text.contains("checksum"), "{text}");
    assert_eq!(state, [v("1.10.0"), v("2.0.0")]);
    assert_eq!(read("Moth"), "Moth 1.10.0");

    // music software holding the plugin open: the old copy stays whole (Windows locks files in use)
    publish(&files, "3.0.0");
    rig.go(Job::Check);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(places.vst3.join(inner("Moth"))).unwrap();
        let (text, bad, state) = rig.go(both());
        assert!(bad && text.contains("Close your music software"), "{text}");
        assert_eq!(state, [v("1.10.0"), v("3.0.0")]);
        assert_eq!(read("Moth"), "Moth 1.10.0");
        assert!(rig.go(Job::Remove("moth".into())).1);
        assert_eq!(read("Moth"), "Moth 1.10.0");
        drop(held);
    }
    assert_eq!(rig.go(both()).2, [v("3.0.0"), v("3.0.0")]);

    // offline, the last list still works
    std::env::set_var("SUPERNOVA_CATALOG", "http://127.0.0.1:1");
    let mut rig = Rig::new(&places);
    let (_, bad, state) = rig.go(Job::Check);
    assert!(bad);
    assert_eq!(state, [v("3.0.0"), v("3.0.0")]);
    assert_eq!(rig.go(Job::Remove("moth".into())).2, [Status::Missing, v("3.0.0")]);
    assert_eq!(Notes::load(&places.data).0.len(), 1);

    // nothing is left behind
    let left: Vec<_> = std::fs::read_dir(&places.vst3).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(left, ["Eel.vst3"]);
    assert_eq!(std::fs::read_dir(places.data.join("downloads")).unwrap().count(), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_administrator_copy_checks_everything_again() {
    let dir = folder("admin");
    let vst3 = dir.join("vst3");
    let good = package(&[(&inner("Moth"), "moth")]);
    let path = dir.join("a b.zip");
    std::fs::write(&path, &good).unwrap();
    let run = |args: &[&str]| apply_args(&vst3, &args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let p = path.to_str().unwrap();
    let hash = sha256(&good);
    // wrong checksum, good, a name that would escape the folder
    assert_eq!(run(&["install", "Eel", &"0".repeat(64), p, "install", "Moth", &hash, p, "install", "../Moth", &hash, p]), 0b101);
    assert!(vst3.join(inner("Moth")).exists());
    assert_eq!(run(&["remove", "..", "remove", "Moth"]), 0b01);
    assert_eq!(run(&["format"]), -1);
    assert_eq!(std::fs::read_dir(&vst3).unwrap().count(), 0);

    let refuse = |entries: &[(&str, &str)]| {
        assert!(install(&vst3, "Moth", &package(entries)).is_err());
        assert_eq!(std::fs::read_dir(&vst3).unwrap().count(), 0);
        assert!(!Path::new(&dir.join("out")).exists());
    };
    refuse(&[(&inner("Moth"), "x"), ("Moth.vst3/../../out", "x")]);
    refuse(&[("Moth.vst3/readme", "x")]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn odd_catalogues_are_refused() {
    let list = |tag: &str, name: &str| {
        let f = serde_json::json!({ "file": "a.zip", "sha256": "0".repeat(64), "size": 1 });
        serde_json::json!({ "schema": 1, "tag": tag, "launcher": { "version": "1" },
            "synths": [{ "id": "a", "name": name, "kind": "", "about": "", "version": "1", "picture": f }] }).to_string()
    };
    assert_eq!(Catalog::parse(list("v1", "Moth").as_bytes()).unwrap().synths.len(), 1);
    assert_eq!(Catalog::parse(list("v1", "../Moth").as_bytes()).unwrap().synths.len(), 0);
    assert!(Catalog::parse(list("../v1", "Moth").as_bytes()).is_err());
    assert!(Catalog::parse(b"<html>").is_err());
}
