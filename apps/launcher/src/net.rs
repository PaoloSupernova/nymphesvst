//! Downloads. Every file but the catalogue itself is checked against the catalogue's SHA-256.
use crate::catalog::{sha256, Catalog, File};
use std::io::Read;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig};

pub struct Net(ureq::Agent);

impl Default for Net {
    fn default() -> Self {
        let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build();
        Self(
            ureq::Agent::config_builder()
                .tls_config(tls)
                .user_agent(concat!("supernova-synths/", env!("CARGO_PKG_VERSION")))
                .timeout_connect(Some(Duration::from_secs(15)))
                .timeout_recv_response(Some(Duration::from_secs(30)))
                .timeout_recv_body(Some(Duration::from_secs(600)))
                .build()
                .new_agent(),
        )
    }
}

/// A test build's own server, only ever on this computer
fn local() -> Option<String> {
    let base = if cfg!(feature = "local-catalog") { std::env::var("SUPERNOVA_CATALOG").ok()? } else { return None };
    base.starts_with("http://127.0.0.1:").then_some(base)
}

impl Net {
    fn get(&self, url: &str, limit: u64, mut progress: impl FnMut(u64)) -> Result<Vec<u8>, String> {
        let offline = |e: String| format!("Couldn't reach GitHub ({e}).");
        let r = self.0.get(url).call().map_err(|e| offline(e.to_string()))?;
        let mut body = r.into_body().into_reader().take(limit + 1);
        let (mut data, mut buf) = (Vec::new(), vec![0; 64 * 1024]);
        loop {
            match body.read(&mut buf).map_err(|e| offline(e.to_string()))? {
                0 => return Ok(data),
                n => data.extend_from_slice(&buf[..n]),
            }
            if data.len() as u64 > limit {
                return Err("The download is larger than the synth list says.".into());
            }
            progress(data.len() as u64);
        }
    }

    pub fn catalog(&self) -> Result<Vec<u8>, String> {
        let url = local().map_or(format!("{}/latest/download/catalog.json", crate::RELEASES), |b| format!("{b}/catalog.json"));
        self.get(&url, 1 << 20, |_| {})
    }

    pub fn file(&self, catalog: &Catalog, f: &File, progress: impl FnMut(u64)) -> Result<Vec<u8>, String> {
        let url = local().map_or(format!("{}/download/{}/{}", crate::RELEASES, catalog.tag, f.file), |b| format!("{b}/{}", f.file));
        let data = self.get(&url, f.size, progress)?;
        if sha256(&data) != f.sha256 {
            return Err(format!("{} doesn't match its published checksum, so it was discarded. Try again.", f.file));
        }
        Ok(data)
    }
}
