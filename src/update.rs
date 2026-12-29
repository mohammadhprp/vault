//! Public release metadata is untrusted. Verify the pinned publisher signature
//! before extraction and check the bundle identity before offering installation.
use reqwest::blocking::Client;
use serde_json::Value;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    time::Duration,
};

type Result<T> = std::result::Result<T, &'static str>;
const ERROR: &str = "Could not check for updates.";
const INVALID: &str = "Update verification failed.";
const REPO: &str = "mohammadhprp/vault";

pub struct Ready {
    tag: String,
    installed: PathBuf,
    stage: tempfile::TempDir,
}

#[derive(Default)]
pub struct Updates {
    pending: Option<mpsc::Receiver<Result<Option<Ready>>>>,
    pub ready: Option<Ready>,
    pub status: &'static str,
    manual: bool,
}
impl Updates {
    pub fn check(&mut self, manual: bool) {
        self.manual |= manual;
        if self.ready.is_some() || self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(check());
        });
    }
    /// True only when the view-visible update status changes.
    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.pending else {
            return false;
        };
        let result = match rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => Err(ERROR),
        };
        self.pending = None;
        self.status = match result {
            Ok(Some(ready)) => {
                self.ready = Some(ready);
                ""
            }
            Ok(None) => "You’re up to date.",
            Err(message) => message,
        };
        true
    }
    pub fn banner(&self) -> Option<String> {
        if let Some(update) = &self.ready {
            return Some(format!("vault {} is ready", update.tag));
        }
        self.manual.then(|| {
            if self.pending.is_some() {
                "Checking for updates…"
            } else {
                self.status
            }
            .to_owned()
        })
    }
    pub fn dismiss(&mut self) {
        self.manual = false;
        self.ready = None
    }
    pub fn install(&mut self) {
        let Some(ready) = self.ready.take() else {
            return;
        };
        let launched = Command::new("/bin/bash")
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .args([
                "-c",
                include_str!("../scripts/install-update.sh"),
                "vault-update",
            ])
            .arg(std::process::id().to_string())
            .arg(&ready.installed)
            .arg(ready.stage.path())
            .current_dir("/")
            .stdin(Stdio::null())
            .spawn();
        if launched.is_ok() {
            std::process::exit(0)
        }
        self.manual = true;
        self.status = "Cannot launch installer.";
    }
}

fn version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix('v')?.split('.');
    let mut result = [0; 3];
    for n in &mut result {
        let part = parts.next()?;
        *n = part.parse().ok()?;
        if n.to_string() != part {
            return None;
        }
    }
    parts.next().is_none().then_some(result)
}

fn verify(dir: &Path, tag: &str) -> Result<()> {
    let allowed = dir.join("allowed");
    fs::write(&allowed, include_str!("../assets/update-signers")).map_err(|_| INVALID)?;
    let archive = fs::File::open(dir.join("vault.zip")).map_err(|_| INVALID)?;
    let signature = Command::new("/usr/bin/ssh-keygen")
        .current_dir(dir)
        .args([
            "-Y",
            "verify",
            "-f",
            "allowed",
            "-I",
            "vault",
            "-n",
            "vault-update",
            "-s",
            "vault.zip.sig",
        ])
        .stdin(archive)
        .output()
        .map_err(|_| INVALID)?;
    if !signature.status.success() {
        return Err(INVALID);
    }
    let run = |exe: &str, args: &[&str]| {
        Command::new(exe)
            .current_dir(dir)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| o.stdout)
            .ok_or(INVALID)
    };
    run("/usr/bin/ditto", &["-x", "-k", "vault.zip", "unpacked"])?;
    let app = "unpacked/vault.app";
    for (field, expected) in [
        ("CFBundleIdentifier", "io.github.mohammadhprp.vault"),
        ("CFBundleExecutable", "vault"),
        ("CFBundleShortVersionString", &tag[1..]),
    ] {
        let value = run(
            "/usr/bin/plutil",
            &[
                "-extract",
                field,
                "raw",
                "-o",
                "-",
                "unpacked/vault.app/Contents/Info.plist",
            ],
        )?;
        if String::from_utf8_lossy(&value).trim() != expected {
            return Err(INVALID);
        }
    }
    for file in ["vault", "vault-update"] {
        let path = dir.join(app).join("Contents/MacOS").join(file);
        if !path.is_file() || path.is_symlink() {
            return Err(INVALID);
        }
    }
    run(
        "/usr/bin/codesign",
        &["--verify", "--deep", "--strict", app],
    )?;
    Ok(())
}

fn check() -> Result<Option<Ready>> {
    let exe = std::env::current_exe().map_err(|_| ERROR)?;
    if !exe.ends_with("vault.app/Contents/MacOS/vault") {
        return Err("Open vault.app to check for updates.");
    }
    let installed = exe.ancestors().nth(3).ok_or(ERROR)?.to_owned();
    let client = Client::builder()
        .https_only(true)
        .user_agent("vault-updater")
        .timeout(Duration::from_secs(120))
        .connect_timeout(Duration::from_secs(12))
        .build()
        .map_err(|_| ERROR)?;
    let response = client
        .get(format!(
            "https://api.github.com/repos/{REPO}/releases/latest"
        ))
        .send()
        .map_err(|_| ERROR)?;
    if response.status().as_u16() == 404 {
        return Err("No published release found.");
    }
    let release: Value = response
        .error_for_status()
        .and_then(|r| r.json())
        .map_err(|_| ERROR)?;
    let tag = release["tag_name"].as_str().ok_or(ERROR)?;
    if version(tag).ok_or(INVALID)?
        <= version(concat!("v", env!("CARGO_PKG_VERSION"))).ok_or(ERROR)?
    {
        return Ok(None);
    }
    let stage = tempfile::Builder::new()
        .prefix(".vault-update-")
        .tempdir_in(installed.parent().ok_or(ERROR)?)
        .map_err(|_| "Move vault.app into a writable Applications folder.")?;
    for (name, limit) in [("vault.zip.sig", 8192), ("vault.zip", 200 * 1024 * 1024)] {
        let response = client
            .get(format!(
                "https://github.com/{REPO}/releases/download/{tag}/{name}"
            ))
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(|_| ERROR)?;
        let mut file = fs::File::create(stage.path().join(name)).map_err(|_| ERROR)?;
        if std::io::copy(&mut response.take(limit + 1), &mut file).map_err(|_| ERROR)? > limit {
            return Err(INVALID);
        }
    }
    verify(stage.path(), tag)?;
    fs::copy(
        installed.join("Contents/MacOS/vault-update"),
        stage.path().join("swap"),
    )
    .map_err(|_| ERROR)?;
    Ok(Some(Ready {
        tag: tag.to_owned(),
        installed,
        stage,
    }))
}

#[test]
fn stable_tags_only() {
    assert!(version("v0.10.0") > version("v0.9.9"));
    for tag in ["v0.1.1-rc1", "v1.2", "v1.2.3/other", "v01.2.3", "v1.2.3.4"] {
        assert!(version(tag).is_none())
    }
}

#[test]
#[ignore = "requires a signed local release"]
fn verify_release() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["vault.zip", "vault.zip.sig"] {
        fs::copy(Path::new("dist").join(name), dir.path().join(name)).unwrap();
    }
    verify(dir.path(), concat!("v", env!("CARGO_PKG_VERSION"))).unwrap();
    fs::write(dir.path().join("vault.zip"), b"tampered").unwrap();
    assert!(verify(dir.path(), concat!("v", env!("CARGO_PKG_VERSION"))).is_err());
}
