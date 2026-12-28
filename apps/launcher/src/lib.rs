//! Supernova Synths: lists the synths in the latest release, installs them and keeps them current.
pub mod catalog;
pub mod install;
pub mod net;
pub mod worker;

/// Where releases live. A catalogue names its own release tag, so its files never mix with a newer one's.
pub const RELEASES: &str = "https://github.com/PaoloSupernova/nymphesvst/releases";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
