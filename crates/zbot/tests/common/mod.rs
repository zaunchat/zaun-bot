//! Running `zbot` in a sealed temporary home: its own HOME and XDG_CONFIG_HOME, no
//! ZBOT_SIGNING_KEY, so no test ever reads or writes a real key.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use zaun_community_protocol::b64;
use zaun_registry::keys::{KeyKind, SecretKeyFile};

/// The smallest component of a zaun:bot 1.0 world: the component preamble, an empty instance
/// type, and one import of it named `zaun:bot/types@1.0.0` (registries read a 1.x bot's
/// world from its imports).
pub const BOT_COMPONENT: &[u8] = b"\0asm\x0d\x00\x01\x00\
    \x07\x03\x01\x42\x00\
    \x0a\x19\x01\x00\x14zaun:bot/types@1.0.0\x05\x00";
/// A full commit id.
pub const REV: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// A temporary directory for one test.
pub struct Env {
    dir: tempfile::TempDir,
}

/// What one run printed.
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// Everything it printed.
    pub fn all(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

impl Env {
    pub fn new() -> Self {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        std::fs::create_dir_all(&base).unwrap();
        let dir = tempfile::Builder::new()
            .prefix("zbot-test-")
            .tempdir_in(base)
            .unwrap();
        Self { dir }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    /// Runs `zbot args` with `extra` environment variables.
    pub fn run_with(&self, args: &[&str], extra: &[(&str, &str)]) -> Run {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_zbot"));
        cmd.args(args)
            .current_dir(self.dir.path())
            .env("HOME", self.path("home"))
            .env("XDG_CONFIG_HOME", self.path("config"))
            .env("NO_COLOR", "1")
            .env_remove("ZBOT_SIGNING_KEY")
            .env_remove("SOURCE_DATE_EPOCH");
        for (k, v) in extra {
            cmd.env(k, v);
        }
        let out: Output = cmd.output().unwrap();
        Run {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    pub fn run(&self, args: &[&str]) -> Run {
        self.run_with(args, &[])
    }

    /// A publisher key at `rel` (made with `zbot keygen`); returns its key id.
    pub fn keygen(&self, rel: &str) -> String {
        let run = self.run(&["keygen", "-o", rel, "--format", "json"]);
        assert_eq!(run.code, 0, "{}", run.all());
        let v: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
        v["key_id"].as_str().unwrap().to_owned()
    }

    /// A bot project at `rel` with the empty component.
    pub fn bot(&self, rel: &str, app_id: &str, version: &str, extra: &str) -> PathBuf {
        let dir = self.path(rel);
        std::fs::create_dir_all(&dir).unwrap();
        let toml = format!(
            "app_id = \"{app_id}\"\nversion = \"{version}\"\nname = \"Ping\"\n\
             description = \"Answers /ping with pong.\"\npermissions = [\"VIEW_CHANNEL\", \"SEND_MESSAGES\"]\n{extra}"
        );
        std::fs::write(dir.join("zaun-bot.toml"), toml).unwrap();
        std::fs::write(dir.join("bot.wasm"), BOT_COMPONENT).unwrap();
        dir
    }

    /// An empty registry checkout at `rel` with a valid `registry.toml`.
    pub fn registry(&self, rel: &str, profile: &str) -> PathBuf {
        self.registry_with(rel, profile, "")
    }

    /// A community registry that pins `official` as the official registry's key.
    pub fn community(&self, rel: &str, official: &SecretKeyFile) -> PathBuf {
        let ok = b64::encode(official.public().key.as_bytes());
        let extra = format!(
            "\n[policy.official]\ncatalog_url = \"https://example.github.io/official/catalog.json\"\nkey = \"{ok}\"\n"
        );
        self.registry_with(rel, "community", &extra)
    }

    fn registry_with(&self, rel: &str, profile: &str, extra: &str) -> PathBuf {
        let dir = self.path(rel);
        std::fs::create_dir_all(&dir).unwrap();
        let (key, _) = SecretKeyFile::generate(KeyKind::Registry).unwrap();
        let pk = b64::encode(key.public().key.as_bytes());
        std::fs::write(
            dir.join("registry.toml"),
            format!(
                "spec = 1\nname = \"Test Bots\"\nprofile = \"{profile}\"\nkey = \"{pk}\"\n\
                 catalog_url = \"https://example.github.io/test-bots/catalog.json\"\n{extra}"
            ),
        )
        .unwrap();
        dir
    }
}

/// The body line of an armored secret key: what must never be printed.
pub fn secret_body(key_file: &Path) -> String {
    let text = std::fs::read_to_string(key_file).unwrap();
    text.lines().nth(3).unwrap().to_owned()
}

/// Writes `rel` (and `rel.sig`): an empty catalog signed by `key`, current now.
pub fn official_catalog(env: &Env, rel: &str, key: &SecretKeyFile) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - 60;
    let id = key.id();
    let bytes = format!(
        r#"{{"spec":1,"registry":{{"id":"{id}","name":"Official","profile":"official",
        "catalog_url":"https://example.github.io/official/catalog.json","artifact_hosts":["github.com"],
        "redirect_hosts":["objects.githubusercontent.com"]}},
        "serial":{now},"issued_at":{now},"expires":{e},"bots":[],"publishers":[],
        "advisories":[],"collections":[],"revoked_keys":[]}}"#,
        e = now + 30 * 86_400
    );
    let sig = zaun_registry::signing::sign_catalog(key, bytes.as_bytes()).unwrap();
    std::fs::write(env.path(rel), bytes).unwrap();
    std::fs::write(env.path(&format!("{rel}.sig")), format!("{sig}\n")).unwrap();
}

/// Every file under `dir`, with its bytes.
pub fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push((path.clone(), std::fs::read(&path).unwrap()));
            }
        }
    }
    out.sort();
    out
}
