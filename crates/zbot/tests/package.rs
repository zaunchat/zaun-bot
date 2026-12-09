//! `zbot pack`, `sign`, `verify`, `inspect` and `check` on packed examples.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::Env;

const APP: &str = "io.github.alice.ping";

#[test]
fn pack_with_a_key_then_verify() {
    let env = Env::new();
    let id = env.keygen("k/publisher.key");
    env.bot("bot", APP, "1.0.0", "");
    let pack = env.run(&[
        "pack",
        "bot",
        "--component",
        "bot/bot.wasm",
        "--key",
        "k/publisher.key",
    ]);
    assert_eq!(pack.code, 0, "{}", pack.all());
    let file = format!("{APP}-1.0.0.zbot");
    assert!(
        env.path(&file).is_file(),
        "default name is <app_id>-<version>.zbot"
    );
    let verify = env.run(&["verify", &file, "--format", "json"]);
    assert_eq!(verify.code, 0, "{}", verify.all());
    let v: serde_json::Value = serde_json::from_str(&verify.stdout).unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(v["key"], id.as_str());
    assert_eq!(v["app_id"], APP);
    assert_eq!(v["world"], "zaun:bot/bot@0.6.0");
}

#[test]
fn sign_round_trip_on_an_unsigned_package() {
    let env = Env::new();
    let id = env.keygen("k/publisher.key");
    env.bot("bot", APP, "1.0.0", "");
    let pack = env.run(&[
        "pack",
        "bot",
        "--component",
        "bot/bot.wasm",
        "--unsigned",
        "-o",
        "p.zbot",
    ]);
    assert_eq!(pack.code, 0, "{}", pack.all());
    assert!(pack.stdout.contains("unsigned"));
    let unsigned = env.run(&["verify", "p.zbot"]);
    assert_eq!(unsigned.code, 1, "registries refuse unsigned packages");
    assert!(
        unsigned.stderr.contains("error[E-UNSIGNED] p.zbot:"),
        "{}",
        unsigned.stderr
    );
    assert!(unsigned.stderr.contains("\n  hint: "));
    let inspect = env.run(&["inspect", "p.zbot"]);
    assert_eq!(inspect.code, 0, "{}", inspect.all());
    assert!(inspect.stdout.contains("signature  NONE"));

    let sign = env.run(&["sign", "p.zbot", "--key", "k/publisher.key"]);
    assert_eq!(sign.code, 0, "{}", sign.all());
    let verify = env.run(&["verify", "p.zbot"]);
    assert_eq!(verify.code, 0, "{}", verify.all());
    assert!(verify.stdout.contains(&id));
    let inspect = env.run(&["inspect", "p.zbot"]);
    assert!(
        inspect
            .stdout
            .contains(&format!("valid, by publisher key {id}"))
    );
    // Signing again with the same key keeps the header, so the file is the same.
    let first = std::fs::read(env.path("p.zbot")).unwrap();
    let again = env.run(&["sign", "p.zbot", "--key", "k/publisher.key", "-o", "q.zbot"]);
    assert_eq!(again.code, 0, "{}", again.all());
    let second = std::fs::read(env.path("q.zbot")).unwrap();
    assert_eq!(first.len(), second.len());

    let mut flipped = first;
    let last = flipped.len() - 1;
    flipped[last] ^= 1;
    std::fs::write(env.path("bad.zbot"), flipped).unwrap();
    let bad = env.run(&["verify", "bad.zbot"]);
    assert_eq!(bad.code, 1);
    assert!(bad.stderr.contains("error[E-PACKAGE]"), "{}", bad.stderr);
}

#[test]
fn check_accepts_a_valid_manifest_and_refuses_an_invalid_one() {
    let env = Env::new();
    env.bot(
        "good",
        APP,
        "1.0.0",
        "\n[capabilities]\nnetwork = [\"api.example.com\"]\n",
    );
    let ok = env.run(&["check", "good"]);
    assert_eq!(ok.code, 0, "{}", ok.all());
    assert!(ok.stdout.contains("passes the host's rules"));
    let file = env.run(&["check", "good/zaun-bot.toml"]);
    assert_eq!(file.code, 0, "{}", file.all());

    env.bot(
        "bad",
        APP,
        "1.0.0",
        "\n[capabilities]\nnetwork = [\"Not A Host\"]\n",
    );
    let bad = env.run(&["check", "bad"]);
    assert_eq!(bad.code, 1, "{}", bad.all());
    assert!(bad.stderr.contains("error[E-MANIFEST]"), "{}", bad.stderr);
    assert!(bad.stderr.contains("network"));
    let json = env.run(&["check", "bad", "--format", "json"]);
    assert_eq!(json.code, 1);
    let v: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
    assert_eq!(v["ok"], false);
    assert_eq!(v["diagnostics"][0]["code"], "E-MANIFEST");

    env.bot("badver", APP, "1.0", "");
    let badver = env.run(&["check", "badver"]);
    assert_eq!(badver.code, 1);
    assert!(
        badver.stderr.contains("manifest.version"),
        "{}",
        badver.stderr
    );

    // A package is checked from its own manifest and world.
    let pack = env.run(&[
        "pack",
        "good",
        "--component",
        "good/bot.wasm",
        "--unsigned",
        "-o",
        "g.zbot",
    ]);
    assert_eq!(pack.code, 0, "{}", pack.all());
    let pkg = env.run(&["check", "g.zbot"]);
    assert_eq!(pkg.code, 0, "{}", pkg.all());
    // pack refuses what check refuses.
    let refused = env.run(&["pack", "bad", "--component", "bad/bot.wasm", "--unsigned"]);
    assert_eq!(refused.code, 1);
    assert!(refused.stderr.contains("error[E-MANIFEST]"));
}

#[test]
fn missing_files_are_usage_errors() {
    let env = Env::new();
    let run = env.run(&["verify", "nope.zbot"]);
    assert_eq!(run.code, 2, "{}", run.all());
    let json = env.run(&["verify", "nope.zbot", "--format", "json"]);
    assert_eq!(json.code, 2);
    let v: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
    assert!(v["error"].as_str().unwrap().contains("nope.zbot"));
}

/// A valid component that imports `name` as an (empty) instance.
fn importing(name: &str) -> Vec<u8> {
    let mut out = b"\0asm\x0d\x00\x01\x00".to_vec();
    out.extend_from_slice(&[0x07, 0x03, 0x01, 0x42, 0x00]);
    let mut import = vec![0x01, 0x00, u8::try_from(name.len()).unwrap()];
    import.extend_from_slice(name.as_bytes());
    import.extend_from_slice(&[0x05, 0x00]);
    out.push(0x0a);
    out.push(u8::try_from(import.len()).unwrap());
    out.extend(import);
    out
}

#[test]
fn the_header_names_the_world_the_component_imports() {
    let env = Env::new();
    env.keygen("k/publisher.key");
    env.bot("bot", "io.github.alice.ping", "1.0.0", "");
    std::fs::write(env.path("bot/old.wasm"), importing("zaun:bot/host@0.1.0")).unwrap();
    let pack = env.run(&[
        "pack",
        "bot",
        "--component",
        "bot/old.wasm",
        "--key",
        "k/publisher.key",
        "-o",
        "old.zbot",
    ]);
    assert_eq!(pack.code, 0, "{}", pack.all());
    let verify = env.run(&["verify", "old.zbot", "--format", "json"]);
    assert_eq!(verify.code, 0, "{}", verify.all());
    let v: serde_json::Value = serde_json::from_str(&verify.stdout).unwrap();
    assert_eq!(v["world"], "zaun:bot/bot@0.1.0");
}

#[test]
fn an_example_app_id_is_warned_about() {
    let env = Env::new();
    env.bot("bot", "com.example.ping", "1.0.0", "");
    let check = env.run(&["check", "bot"]);
    assert_eq!(check.code, 0, "{}", check.all());
    assert!(
        check.stderr.contains("warning[E-NAMESPACE]"),
        "{}",
        check.all()
    );
}
