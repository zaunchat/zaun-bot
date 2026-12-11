//! `zbot pack`: a component and its manifest into a `.zbot` package (specification §4.9),
//! written and signed by the protocol's own code.

use std::path::{Path, PathBuf};

use zaun_community_protocol::crypto::content_hash;
use zaun_community_protocol::limits::BOT_COMPONENT_MAX;
use zaun_community_protocol::signed::{BotPackage, write_unsigned_package};
use zaun_registry::keys::SecretKeyFile;
use zaun_registry::signing::{SignedPackage, sign_package};
use zaun_registry::{Diagnostic, ErrorCode};

use crate::files::{read_capped, write_atomic};
use crate::manifest::{self, Manifest};
use crate::output::{Failure, Outcome, Report};
use crate::{clock, hostcheck, keys};

/// The world this `zbot`'s templates build for: zaun:bot 1.2 (ADR-0021: one additive world
/// per major). A package's header names the world its component needs (see [`world_of`]).
pub const WORLD: &str = "zaun:bot/bot@1.2.0";

/// The world `wasm` was built for, read from the `zaun:bot` interfaces it imports; [`WORLD`]
/// when it imports none (a host then runs it as the current world).
pub fn built_world(wasm: &[u8]) -> String {
    zaun_registry::package::component_world(wasm).unwrap_or_else(|| WORLD.to_owned())
}

/// The world a header names for `wasm`: a 0.x world as built; for 1.x, the oldest 1.x world
/// that has every `zaun:bot` function it imports (`1.m.0`, never newer than the build), so
/// hosts of that minor or newer install it.
pub fn world_of(wasm: &[u8]) -> String {
    let built = built_world(wasm);
    let version = built
        .strip_prefix("zaun:bot/bot@")
        .and_then(crate::gates::version);
    match version {
        Some(v) if v[0] == 1 => {
            let [major, minor, _] = crate::minimum::of(wasm, v);
            format!("zaun:bot/bot@{major}.{minor}.0")
        }
        _ => built,
    }
}

/// A package just built.
pub struct Built {
    /// The source manifest.
    pub manifest: Manifest,
    /// The `.zbot` file.
    pub bytes: Vec<u8>,
    /// Its signature details, when it was signed.
    pub signed: Option<SignedPackage>,
}

fn manifest_failure(dir: &Path, message: String) -> Failure {
    Diagnostic::error(ErrorCode::Manifest, message)
        .in_file(dir.join("zaun-bot.toml").display().to_string())
        .with_hint("Fix zaun-bot.toml as the message says; `zbot check` checks it without packing.")
        .into()
}

/// Packs the bot in `dir`, signed with `key` when given.
pub fn build(
    dir: &Path,
    component: Option<PathBuf>,
    key: Option<&SecretKeyFile>,
) -> Result<Built, Failure> {
    let m = manifest::load(dir).map_err(|e| manifest_failure(dir, e))?;
    let json = serde_json::to_vec(&m).map_err(|e| Failure::Usage(e.to_string()))?;
    hostcheck::manifest(&json)
        .map_err(|d| d.in_file(dir.join("zaun-bot.toml").display().to_string()))?;
    let component = match component {
        Some(path) => path,
        None => crate::build_cmd::output(dir).map_err(Failure::Usage)?,
    };
    if !component.is_file() {
        return Err(Diagnostic::error(
            ErrorCode::Wasm,
            format!("no component at {}", component.display()),
        )
        .with_hint("Build it first with `zbot build`, or pass --component PATH.")
        .into());
    }
    let wasm = read_capped(
        &component,
        u64::try_from(BOT_COMPONENT_MAX).unwrap_or(u64::MAX),
    )?;
    let world = world_of(&wasm);
    hostcheck::world(&world)?;
    let created_at = clock::created_at()?;
    let header = BotPackage {
        app_id: m.app_id.clone(),
        version: m.version.clone(),
        publisher_key: None,
        world,
        manifest_sha3: content_hash(&json),
        component_sha3: content_hash(&wasm),
        created_at,
    };
    let unsigned = write_unsigned_package(&header, &json, &wasm).map_err(|e| {
        Diagnostic::error(ErrorCode::Package, format!("cannot write the package: {e}"))
    })?;
    let signed = key
        .map(|k| sign_package(&unsigned, k, created_at))
        .transpose()?;
    let bytes = signed.as_ref().map_or(unsigned, |s| s.bytes.clone());
    Ok(Built {
        manifest: m,
        bytes,
        signed,
    })
}

/// `zbot pack`: signed with the publisher key unless `unsigned`.
pub fn pack(
    dir: &Path,
    component: Option<PathBuf>,
    out: Option<PathBuf>,
    unsigned: bool,
    key: Option<PathBuf>,
) -> Outcome {
    let key = if unsigned {
        None
    } else {
        Some(keys::load(key.as_deref())?)
    };
    let built = build(dir, component, key.as_ref())?;
    let m = &built.manifest;
    let out = out.unwrap_or_else(|| PathBuf::from(format!("{}-{}.zbot", m.app_id, m.version)));
    write_atomic(&out, &built.bytes)?;
    let mut report = Report::default();
    let kib = built.bytes.len() / 1024;
    match &built.signed {
        Some(s) => {
            report.line(format!(
                "wrote {} (signed by {}, {kib} KiB)",
                out.display(),
                s.key
            ));
            report.set("key", s.key.to_string());
            report.set("sha3", s.sha3.to_string());
        }
        None => report.line(format!(
            "wrote {} (unsigned development package, {kib} KiB; hosts refuse it unless allow_unsigned)",
            out.display()
        )),
    }
    report.set("file", out.display().to_string());
    report.set("signed", built.signed.is_some());
    Ok(report)
}
