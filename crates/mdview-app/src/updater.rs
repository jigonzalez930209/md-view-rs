//! Manual update checking, download, and checksum verification.

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[path = "updater_github.rs"]
mod github;
use github::fetch_text;
pub use github::{DEFAULT_MANIFEST_URL, fetch_manifest_for};

/// One downloadable release asset.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateAsset {
    /// File name.
    pub name: String,
    /// Absolute URL.
    pub url: String,
    /// Lowercase SHA-256 hex digest.
    pub sha256: String,
    /// Size in bytes.
    #[serde(default)]
    pub size: u64,
}

/// The update manifest written by `cargo xtask package`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateManifest {
    /// Released version.
    pub version: String,
    /// Release notes summary.
    #[serde(default)]
    pub notes: String,
    /// Channel label (`stable` or `beta`).
    #[serde(default)]
    pub channel: String,
    /// Assets.
    pub assets: Vec<UpdateAsset>,
}

/// UI state for the manual update flow.
pub enum UpdateState {
    /// Waiting for the manifest.
    Checking(Receiver<UpdateEvent>),
    /// A newer release is available.
    Available {
        /// Parsed manifest.
        manifest: UpdateManifest,
        /// Manifest URL for relative assets.
        manifest_url: String,
        /// Download worker, when running.
        downloading: Option<Receiver<UpdateEvent>>,
    },
    /// The download finished and can be installed.
    Downloaded {
        /// Verified download path.
        path: PathBuf,
        /// Install worker, when running.
        installing: Option<Receiver<UpdateEvent>>,
    },
    /// The installer finished.
    Installed {
        /// Whether a restart is the next step.
        restart: bool,
        /// User-facing result.
        message: String,
    },
    /// Informational message.
    Info(String),
    /// Failure message.
    Failed(String),
}

/// The launch-time background update: one check, then at most one download.
pub enum AutoUpdate {
    /// Reading the manifest.
    Checking(Receiver<UpdateEvent>),
    /// Downloading and verifying the asset.
    Downloading(Receiver<UpdateEvent>),
}

/// Messages from the update worker.
#[derive(Debug)]
pub enum UpdateEvent {
    /// A newer version is available.
    Available(UpdateManifest),
    /// The current version is up to date.
    UpToDate,
    /// The download finished and the checksum matched.
    Downloaded(PathBuf),
    /// The installer finished.
    Installed(crate::install::InstallOutcome),
    /// The operation failed.
    Failed(String),
}

/// Start checking a manifest URL on a worker thread.
pub fn start_check(manifest_url: String, current_version: String) -> Receiver<UpdateEvent> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let event = match fetch_manifest_for(&manifest_url, &current_version) {
            Ok(manifest) => {
                if update_is_offered(&manifest.version, &current_version) {
                    UpdateEvent::Available(manifest)
                } else {
                    UpdateEvent::UpToDate
                }
            }
            Err(error) => UpdateEvent::Failed(error),
        };
        let _ = sender.send(event);
    });
    receiver
}

/// Start downloading an asset and verifying its checksum.
pub fn start_download(manifest_url: String, asset: UpdateAsset) -> Receiver<UpdateEvent> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let event = match download_asset(&manifest_url, &asset) {
            Ok(path) => UpdateEvent::Downloaded(path),
            Err(error) => UpdateEvent::Failed(error),
        };
        let _ = sender.send(event);
    });
    receiver
}

/// Start installing a verified asset on a worker thread.
pub fn start_install(path: PathBuf) -> Receiver<UpdateEvent> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let event = match crate::install::install(&path) {
            Ok(outcome) => UpdateEvent::Installed(outcome),
            Err(error) => UpdateEvent::Failed(error),
        };
        let _ = sender.send(event);
    });
    receiver
}

/// Download and verify one asset into the update cache.
pub fn download_asset(manifest_url: &str, asset: &UpdateAsset) -> Result<PathBuf, String> {
    let url = absolute_url(manifest_url, &asset.url);
    let agent = ureq::config::Config::builder()
        .timeout_global(Some(Duration::from_secs(300)))
        .http_status_as_error(false)
        .build()
        .new_agent();
    let response = agent
        .get(&url)
        .header("User-Agent", "MD-View/0.9")
        .call()
        .map_err(|error| error.to_string())?;
    if !(200..300).contains(&response.status().as_u16()) {
        return Err(format!("HTTP {}", response.status().as_u16()));
    }
    let mut body = response;
    let bytes = body
        .body_mut()
        .with_config()
        .limit(256 * 1024 * 1024)
        .read_to_vec()
        .map_err(|error| error.to_string())?;
    if !verify_sha256(&bytes, &asset.sha256) {
        return Err("The downloaded file does not match its SHA-256 checksum.".to_owned());
    }
    let directory = dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("mdview")
        .join("updates");
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let name = Path::new(&asset.name)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("mdview-update");
    let path = directory.join(name);
    fs::write(&path, &bytes).map_err(|error| error.to_string())?;
    Ok(path)
}

/// Fetch and parse a manifest.
pub fn fetch_manifest(url: &str) -> Result<UpdateManifest, String> {
    parse_manifest(&fetch_text(url, 1024 * 1024)?)
}

/// Parse a manifest document.
pub fn parse_manifest(text: &str) -> Result<UpdateManifest, String> {
    let manifest: UpdateManifest =
        serde_json::from_str(text).map_err(|error| format!("Invalid update manifest: {error}"))?;
    if manifest.version.trim().is_empty() {
        return Err("The update manifest has no version.".to_owned());
    }
    Ok(manifest)
}

/// Whether a manifest version should be offered to this build.
///
/// A stable build never receives a pre-release, even when its manifest URL points at a beta
/// channel. A build already on a pre-release keeps receiving newer pre-releases and the final
/// stable release.
pub fn update_is_offered(offered: &str, current: &str) -> bool {
    version_is_newer(offered, current) && (!parse_version(current).1.is_empty() || parse_version(offered).1.is_empty())
}

/// Compare dotted versions. Pre-release suffixes sort before their release.
pub fn version_is_newer(offered: &str, current: &str) -> bool {
    let (offered_core, offered_pre) = parse_version(offered);
    let (current_core, current_pre) = parse_version(current);
    for index in 0..offered_core.len().max(current_core.len()) {
        let left = *offered_core.get(index).unwrap_or(&0);
        let right = *current_core.get(index).unwrap_or(&0);
        if left != right {
            return left > right;
        }
    }
    match (offered_pre.is_empty(), current_pre.is_empty()) {
        (false, true) => false,
        (true, false) => true,
        (false, false) => compare_prerelease(&offered_pre, &current_pre) == Ordering::Greater,
        (true, true) => false,
    }
}

fn parse_version(version: &str) -> (Vec<u64>, Vec<&str>) {
    let without_build = version.split('+').next().unwrap_or(version);
    let (core, prerelease) = match without_build.split_once('-') {
        Some((core, prerelease)) => (core, Some(prerelease)),
        None => (without_build, None),
    };
    let core = core.split('.').map(|part| part.parse::<u64>().unwrap_or(0)).collect();
    let prerelease = prerelease
        .map(|value| value.split('.').filter(|part| !part.is_empty()).collect())
        .unwrap_or_default();
    (core, prerelease)
}

fn compare_prerelease(left: &[&str], right: &[&str]) -> Ordering {
    for (left, right) in left.iter().zip(right) {
        let order = match (left.parse::<u64>(), right.parse::<u64>()) {
            (Ok(left), Ok(right)) => left.cmp(&right),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => left.cmp(right),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    left.len().cmp(&right.len())
}

/// Compute the lowercase hex SHA-256 digest of `bytes`.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Verify a SHA-256 digest in constant-ish time over the digest bytes.
pub fn verify_sha256(bytes: &[u8], expected: &str) -> bool {
    sha256_hex(bytes).eq_ignore_ascii_case(expected.trim())
}

fn absolute_url(manifest_url: &str, asset_url: &str) -> String {
    if asset_url.starts_with("http://") || asset_url.starts_with("https://") {
        return asset_url.to_owned();
    }
    let base = manifest_url
        .rsplit_once('/')
        .map(|(base, _)| base)
        .unwrap_or(manifest_url);
    format!("{base}/{}", asset_url.trim_start_matches('/'))
}

/// Whether this build targets Windows 7 (`x86_64-win7-windows-gnu`). Its asset is the
/// `windows7` zip; the regular Windows packages need Windows 10.
const WINDOWS7_BUILD: bool = cfg!(target_vendor = "win7");

/// Whether this build runs on an Intel Mac, which the Apple Silicon packages do not support.
const INTEL_MAC: bool = cfg!(all(target_os = "macos", target_arch = "x86_64"));

/// Choose the best asset for this platform and installation method.
pub fn select_asset(manifest: &UpdateManifest) -> Option<&UpdateAsset> {
    select_asset_for(manifest, WINDOWS7_BUILD, crate::install::detect_linux_install())
}

fn select_asset_for(
    manifest: &UpdateManifest,
    windows7: bool,
    linux: crate::install::LinuxInstall,
) -> Option<&UpdateAsset> {
    let preferred: &[&str] = if cfg!(target_os = "linux") {
        match linux {
            crate::install::LinuxInstall::Flatpak => &[".flatpak", ".tar.gz"],
            crate::install::LinuxInstall::AppImage => &[".AppImage", ".tar.gz"],
            crate::install::LinuxInstall::Debian => &[".deb", ".tar.gz"],
            crate::install::LinuxInstall::Rpm => &[".rpm", ".tar.gz"],
            crate::install::LinuxInstall::Portable => &[".tar.gz"],
        }
    } else if cfg!(target_os = "macos") {
        &[".dmg", ".tar.gz"]
    } else if windows7 {
        &["windows7-x86_64.zip"]
    } else {
        &[".msi", "windows-x86_64.zip"]
    };
    // A Windows 7 build only takes the Windows 7 package, and the others never take it.
    // macOS packages are Apple Silicon only: an Intel Mac (an older universal build)
    // takes no update rather than one it cannot run.
    let fits = |asset: &&UpdateAsset| {
        (asset.name.contains("windows7") == windows7 || !cfg!(windows)) && !(INTEL_MAC && asset.name.contains("arm64"))
    };
    preferred
        .iter()
        .find_map(|suffix| {
            manifest
                .assets
                .iter()
                .filter(fits)
                .find(|asset| asset.name.ends_with(suffix))
        })
        .or_else(|| manifest.assets.iter().find(fits))
}

#[cfg(test)]
#[path = "updater_tests.rs"]
mod tests;
