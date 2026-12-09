//! Publisher keys: `zbot keygen` and where every signing command finds its key.
//!
//! The key file format and its checks are the registry's (`SecretKeyFile`, kind
//! `publisher`); signatures are the protocol's composite ML-DSA-65 + Ed25519. A key is read
//! from `--key`, else from `ZBOT_SIGNING_KEY` (CI), else from the default path. Key text is
//! never printed.

use std::path::{Path, PathBuf};

use zaun_registry::keys::{KeyKind, PublicKeyFile, SecretKeyFile, ZBOT_SIGNING_KEY};
use zaun_registry::{Diagnostic, ErrorCode};

use crate::output::{Failure, Outcome, Report};

/// `$XDG_CONFIG_HOME/zbot/publisher.key`, else `~/.config/zbot/publisher.key`.
pub fn default_path() -> Result<PathBuf, Failure> {
    let non_empty = |v: std::ffi::OsString| (!v.is_empty()).then(|| PathBuf::from(v));
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .and_then(non_empty)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .and_then(non_empty)
                .map(|h| h.join(".config"))
        })
        .ok_or_else(|| {
            Failure::Usage("set HOME or XDG_CONFIG_HOME, or pass the key path".to_owned())
        })?;
    Ok(config.join("zbot").join("publisher.key"))
}

/// The publisher key from `--key`, `ZBOT_SIGNING_KEY` or the default path, in that order.
pub fn load(key: Option<&Path>) -> Result<SecretKeyFile, Failure> {
    if let Some(path) = key {
        return Ok(SecretKeyFile::read(path, KeyKind::Publisher)?);
    }
    if let Some(file) = SecretKeyFile::from_env(KeyKind::Publisher)? {
        return Ok(file);
    }
    let path = default_path()?;
    if path.exists() {
        return Ok(SecretKeyFile::read(&path, KeyKind::Publisher)?);
    }
    Err(Diagnostic::error(ErrorCode::KeyFile, "no publisher key was found")
        .with_hint(format!(
            "Run `zbot keygen` once, pass --key, or set {ZBOT_SIGNING_KEY} to the key file's contents."
        ))
        .into())
}

/// The Git working tree `path` would be inside, if any, unless Git ignores `path` there.
fn git_tree(path: &Path) -> Option<PathBuf> {
    let abs = std::path::absolute(path).ok()?;
    let tree = abs
        .ancestors()
        .skip(1)
        .find(|dir| dir.join(".git").exists())
        .map(Path::to_path_buf)?;
    let ignored = crate::build_cmd::keyless(&mut std::process::Command::new("git"))
        .arg("-C")
        .arg(&tree)
        .args(["check-ignore", "-q", "--no-index", "--"])
        .arg(&abs)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    (!ignored).then_some(tree)
}

#[cfg(unix)]
fn private_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt as _;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
}

#[cfg(not(unix))]
fn private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)
}

/// `zbot keygen [-o PATH]`.
pub fn keygen(out: Option<PathBuf>) -> Outcome {
    let path = match out {
        Some(path) => path,
        None => default_path()?,
    };
    let public_path = PublicKeyFile::path_for(&path);
    for p in [&path, &public_path] {
        if p.exists() {
            return Err(Failure::Usage(format!(
                "{} already exists: you already have a publisher key, and zbot signs with it. \
                 A key is never overwritten; keep it (hosts pin it), or pass -o PATH for a second key.",
                p.display()
            )));
        }
    }
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        private_dir(dir).map_err(|e| crate::files::io_failure(dir, &e))?;
    }
    let (secret, public) = SecretKeyFile::generate(KeyKind::Publisher)?;
    secret.write(&path)?;
    public.write(&public_path)?;
    let mut report = Report::default();
    report.line(format!("publisher key id: {}", secret.id()));
    report.line(format!("secret key:       {} (mode 0600)", path.display()));
    report.line(format!("public key:       {}", public_path.display()));
    report.line(
        "Back up the secret key somewhere safe and keep it private. Hosts pin the key of a \
         bot's first install, so a lost key cannot sign updates of your bots.",
    );
    report.line(format!(
        "For CI, store the whole secret key file as the secret {ZBOT_SIGNING_KEY}."
    ));
    if let Some(tree) = git_tree(&path) {
        report.line(format!(
            "WARNING: the key is inside the Git working tree {}; never commit it.",
            tree.display()
        ));
    }
    report.set("key_id", secret.id().to_string());
    report.set("secret_path", path.display().to_string());
    report.set("public_path", public_path.display().to_string());
    Ok(report)
}
