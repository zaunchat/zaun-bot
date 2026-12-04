//! `zbot keygen`, key sources (`--key`, `ZBOT_SIGNING_KEY`, the default path) and that no
//! command prints key text.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Env, secret_body};
use zaun_registry::keys::{KeyKind, PublicKeyFile};

#[test]
fn keygen_writes_a_private_key_and_its_pub_and_never_overwrites() {
    let env = Env::new();
    let run = env.run(&["keygen", "-o", "keys/publisher.key"]);
    assert_eq!(run.code, 0, "{}", run.all());
    let key = env.path("keys/publisher.key");
    let public = PublicKeyFile::read(&env.path("keys/publisher.key.pub"))
        .unwrap()
        .expect_kind(KeyKind::Publisher)
        .unwrap();
    assert!(
        run.stdout.contains(&public.id.to_string()),
        "prints the key id"
    );
    assert!(run.stdout.contains("publisher.key.pub"));
    assert!(run.stdout.contains("Back up"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(&key).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let before = std::fs::read(&key).unwrap();
    let again = env.run(&["keygen", "-o", "keys/publisher.key"]);
    // Exit 2, like `zreg keygen`, with a message that says the key is already in use.
    assert_eq!(again.code, 2, "{}", again.all());
    assert!(
        again.stderr.contains("you already have a publisher key"),
        "{}",
        again.stderr
    );
    assert!(again.stderr.contains("never overwritten"));
    assert_eq!(std::fs::read(&key).unwrap(), before);
    // A stray .pub alone also stops keygen before it writes anything.
    std::fs::write(env.path("keys/other.key.pub"), "x").unwrap();
    let stray = env.run(&["keygen", "-o", "keys/other.key"]);
    assert_eq!(stray.code, 2);
    assert!(!env.path("keys/other.key").exists());
}

#[test]
fn keygen_defaults_to_the_config_dir_and_signing_finds_it_there() {
    let env = Env::new();
    let run = env.run(&["keygen"]);
    assert_eq!(run.code, 0, "{}", run.all());
    let key = env.path("config/zbot/publisher.key");
    assert!(key.is_file());
    assert!(env.path("config/zbot/publisher.key.pub").is_file());
    env.bot("bot", "io.github.alice.ping", "1.0.0", "");
    let pack = env.run(&["pack", "bot", "--component", "bot/bot.wasm", "-o", "p.zbot"]);
    assert_eq!(pack.code, 0, "{}", pack.all());
    assert!(pack.stdout.contains("signed by"));
}

#[test]
fn pack_without_any_key_is_refused_with_a_hint() {
    let env = Env::new();
    env.bot("bot", "io.github.alice.ping", "1.0.0", "");
    let run = env.run(&["pack", "bot", "--component", "bot/bot.wasm"]);
    assert_eq!(run.code, 1, "{}", run.all());
    assert!(run.stderr.contains("error[E-KEY-FILE]"));
    assert!(run.stderr.contains("hint: Run `zbot keygen` once"));
}

#[test]
fn the_env_var_key_signs_and_a_damaged_one_is_refused_without_echo() {
    let env = Env::new();
    let id = env.keygen("k/publisher.key");
    let key = env.path("k/publisher.key");
    let armor = std::fs::read_to_string(&key).unwrap();
    let body = secret_body(&key);
    env.bot("bot", "io.github.alice.ping", "1.0.0", "");
    let args = ["pack", "bot", "--component", "bot/bot.wasm", "-o", "e.zbot"];
    let run = env.run_with(&args, &[("ZBOT_SIGNING_KEY", &armor)]);
    assert_eq!(run.code, 0, "{}", run.all());
    assert!(run.stdout.contains(&id));
    let verify = env.run(&["verify", "e.zbot"]);
    assert_eq!(verify.code, 0, "{}", verify.all());
    assert!(verify.stdout.contains(&id));
    let damaged = armor.replace(&body, &body[..40]);
    let bad = env.run_with(&args, &[("ZBOT_SIGNING_KEY", &damaged)]);
    assert_eq!(bad.code, 1, "{}", bad.all());
    assert!(bad.stderr.contains("ZBOT_SIGNING_KEY"));
    assert!(!bad.all().contains(&body[..40]), "the key is never quoted");
    // A registry key is never a publisher key.
    let (reg, _) = zaun_registry::keys::SecretKeyFile::generate(KeyKind::Registry).unwrap();
    let wrong = env.run_with(&args, &[("ZBOT_SIGNING_KEY", &reg.to_armor())]);
    assert_eq!(wrong.code, 1);
    assert!(
        wrong.stderr.contains("not a publisher key"),
        "{}",
        wrong.stderr
    );
}

#[test]
fn no_command_prints_key_text() {
    let env = Env::new();
    let key = env.path("k/publisher.key");
    let mut outputs = vec![env.run(&["keygen", "-o", "k/publisher.key"])];
    let body = secret_body(&key);
    let armor = std::fs::read_to_string(&key).unwrap();
    env.bot("bot", "io.github.alice.ping", "1.0.0", "");
    let k = "k/publisher.key";
    outputs.push(env.run(&[
        "pack",
        "bot",
        "--component",
        "bot/bot.wasm",
        "--unsigned",
        "-o",
        "u.zbot",
    ]));
    outputs.push(env.run(&[
        "sign", "u.zbot", "--key", k, "-o", "s.zbot", "--format", "json",
    ]));
    outputs.push(env.run(&["sign", "u.zbot", "--key", k, "-o", "s2.zbot"]));
    outputs.push(env.run(&["verify", "s.zbot", "--format", "json"]));
    outputs.push(env.run(&["inspect", "s.zbot"]));
    outputs.push(env.run_with(
        &["sign", "u.zbot", "-o", "s3.zbot"],
        &[("ZBOT_SIGNING_KEY", &armor)],
    ));
    env.registry("reg", "private");
    let release = [
        "release",
        "bot",
        "--component",
        "bot/bot.wasm",
        "--key",
        k,
        "--source-repo",
        "alice/ping",
        "--source-rev",
        common::REV,
        "--repo-id",
        "7",
    ];
    outputs.push(env.run(&release));
    outputs.push(env.run(&[&release[..], &["-o", "dist2", "--format", "json"]].concat()));
    let url =
        "https://github.com/alice/ping/releases/download/v1.0.0/io.github.alice.ping-1.0.0.zbot";
    let submit = [
        "submit",
        "--registry",
        "reg",
        "--package",
        "dist/io.github.alice.ping-1.0.0.zbot",
        "--url",
        url,
        "--publisher",
        "alice",
        "--github-login",
        "alice",
        "--github-id",
        "42",
    ];
    outputs.push(env.run(&submit));
    outputs.push(env.run(&[&submit[..], &["--format", "json"]].concat()));
    // Error paths: the key passed where a package goes, and a key readable by others.
    outputs.push(env.run(&["verify", k]));
    outputs.push(env.run(&["check", k]));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
        let open = env.run(&["sign", "u.zbot", "--key", k, "-o", "s4.zbot"]);
        assert_eq!(open.code, 1, "{}", open.all());
        assert!(open.stderr.contains("chmod 600"));
        outputs.push(open);
    }
    for out in &outputs {
        let all = out.all();
        assert!(!all.contains(&body), "secret key body printed: {all}");
        assert!(
            !all.contains(&body[..20]),
            "part of the secret key printed: {all}"
        );
        assert!(
            !all.contains("BEGIN ZAUN SECRET KEY"),
            "armor printed: {all}"
        );
    }
}
