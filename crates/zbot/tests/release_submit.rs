//! `zbot release` and `zbot submit` into a registry checkout on disk.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Env, REV};

const APP: &str = "io.github.alice.ping";
const BOT: &str = "reg/bots/io.github.alice.ping";

fn release(env: &Env, version: &str) -> common::Run {
    env.bot("bot", APP, version, "");
    env.run(&[
        "release",
        "bot",
        "--component",
        "bot/bot.wasm",
        "--key",
        "k/publisher.key",
        "--source-repo",
        "alice/ping",
        "--source-rev",
        REV,
        "--repo-id",
        "777",
    ])
}

fn url(version: &str) -> String {
    format!("https://github.com/alice/ping/releases/download/v{version}/{APP}-{version}.zbot")
}

fn submit(env: &Env, version: &str, new_publisher: bool) -> common::Run {
    let package = format!("dist/{APP}-{version}.zbot");
    let url = url(version);
    let mut args = vec![
        "submit",
        "--registry",
        "reg",
        "--package",
        &package,
        "--url",
        &url,
        "--publisher",
        "alice",
    ];
    if new_publisher {
        args.extend(["--github-login", "alice", "--github-id", "42"]);
    }
    env.run(&args)
}

const LISTING: &str = "publisher = \"alice\"\nsummary = \"Answers /ping with pong.\"\n\
categories = [\"utility\"]\nlicense = \"MIT\"\n\n[source]\nrepo = \"https://github.com/alice/ping\"\n";

#[test]
fn release_writes_the_package_and_prints_its_row() {
    let env = Env::new();
    let id = env.keygen("k/publisher.key");
    let run = release(&env, "1.0.0");
    assert_eq!(run.code, 0, "{}", run.all());
    assert!(env.path(&format!("dist/{APP}-1.0.0.zbot")).is_file());
    assert!(
        env.path(&format!("dist/{APP}-1.0.0.release.toml"))
            .is_file()
    );
    for part in [
        "[[release]]",
        "version = \"1.0.0\"",
        "channel = \"stable\"",
        REV,
        &id,
        "repo_id = 777",
    ] {
        assert!(run.stdout.contains(part), "{part} missing:\n{}", run.stdout);
    }
    assert!(run.stdout.contains("zbot submit --registry"));
    let verify = env.run(&["verify", &format!("dist/{APP}-1.0.0.zbot")]);
    assert_eq!(verify.code, 0, "{}", verify.all());
    // A version is released once.
    let again = release(&env, "1.0.0");
    assert_eq!(again.code, 2, "{}", again.all());
    assert!(again.stderr.contains("released once"));
    // The version decides the channel.
    env.bot("bot", APP, "2.0.0", "");
    let chan = env.run(&[
        "release",
        "bot",
        "--component",
        "bot/bot.wasm",
        "--key",
        "k/publisher.key",
        "--source-repo",
        "alice/ping",
        "--source-rev",
        REV,
        "--channel",
        "prerelease",
    ]);
    assert_eq!(chan.code, 1, "{}", chan.all());
    assert!(chan.stderr.contains("error[E-CHANNEL]"));
}

#[test]
fn submit_new_publisher_then_a_second_release_then_refuse_a_lower_version() {
    let env = Env::new();
    let id = env.keygen("k/publisher.key");
    env.registry("reg", "private");
    assert_eq!(release(&env, "1.0.0").code, 0);

    // A new publisher and bot: starter files, the row, and TODOs left to fill in.
    let first = submit(&env, "1.0.0", true);
    assert_eq!(first.code, 1, "TODOs block: {}", first.all());
    assert!(
        first.stdout.contains("created publishers/alice.toml"),
        "{}",
        first.stdout
    );
    assert!(first.stdout.contains("added release 1.0.0"));
    // Regression: no git steps while the check refuses.
    assert!(
        first.stdout.contains("Fix the errors below"),
        "{}",
        first.stdout
    );
    assert!(!first.stdout.contains("git switch"), "{}", first.stdout);
    assert!(first.stderr.contains("still has TODO"), "{}", first.stderr);
    let publisher = std::fs::read_to_string(env.path("reg/publishers/alice.toml")).unwrap();
    assert!(publisher.contains(&id));
    assert!(publisher.contains("name = \"io.github.alice\""));
    assert!(publisher.contains("github_id = 42"));
    let releases = std::fs::read_to_string(env.path(&format!("{BOT}/releases.toml"))).unwrap();
    assert!(releases.starts_with("# APPEND-ONLY"));
    assert!(releases.contains("repo_id = 777"));

    // Fill in the listing and README; the same package again adds nothing and passes.
    std::fs::write(env.path(&format!("{BOT}/listing.toml")), LISTING).unwrap();
    std::fs::write(
        env.path(&format!("{BOT}/README.md")),
        "# Ping\n\nAnswers /ping.\n",
    )
    .unwrap();
    let same = submit(&env, "1.0.0", false);
    assert_eq!(same.code, 0, "{}", same.all());
    assert!(same.stdout.contains("already listed"));
    // Regression: the re-run keeps the "publisher file first, alone" advice.
    assert!(
        same.stdout
            .contains("publishers/alice.toml is not on the registry's main branch yet"),
        "{}",
        same.stdout
    );
    let unchanged = std::fs::read_to_string(env.path(&format!("{BOT}/releases.toml"))).unwrap();
    assert_eq!(unchanged, releases);

    // A second release is appended; the file's comments and first row stay as they were.
    assert_eq!(release(&env, "1.1.0").code, 0);
    let second = submit(&env, "1.1.0", false);
    assert_eq!(second.code, 0, "{}", second.all());
    assert!(!second.stdout.contains("goes first"), "{}", second.stdout);
    let two = std::fs::read_to_string(env.path(&format!("{BOT}/releases.toml"))).unwrap();
    assert!(two.starts_with(&releases));
    assert_eq!(two.lines().filter(|l| *l == "[[release]]").count(), 2);

    // A lower version is refused, and nothing is written.
    assert_eq!(release(&env, "1.0.5").code, 0);
    let lower = submit(&env, "1.0.5", false);
    assert_eq!(lower.code, 1, "{}", lower.all());
    assert!(
        lower.stderr.contains("error[E-VERSION-ORDER]"),
        "{}",
        lower.stderr
    );
    let after = std::fs::read_to_string(env.path(&format!("{BOT}/releases.toml"))).unwrap();
    assert_eq!(after, two);
}

#[test]
fn submit_refuses_a_key_the_publisher_does_not_list() {
    let env = Env::new();
    env.keygen("k/publisher.key");
    env.registry("reg", "private");
    assert_eq!(release(&env, "1.0.0").code, 0);
    assert_eq!(submit(&env, "1.0.0", true).code, 1);
    std::fs::rename(env.path("k/publisher.key"), env.path("k/old.key")).unwrap();
    std::fs::rename(env.path("k/publisher.key.pub"), env.path("k/old.key.pub")).unwrap();
    env.keygen("k/publisher.key");
    assert_eq!(release(&env, "1.1.0").code, 0);
    let before = std::fs::read(env.path(&format!("{BOT}/releases.toml"))).unwrap();
    let run = submit(&env, "1.1.0", false);
    assert_eq!(run.code, 1, "{}", run.all());
    assert!(
        run.stderr.contains("error[E-KEY-UNKNOWN]"),
        "{}",
        run.stderr
    );
    assert_eq!(
        std::fs::read(env.path(&format!("{BOT}/releases.toml"))).unwrap(),
        before
    );
    // A new publisher needs the GitHub account.
    let json = env.run(&[
        "submit",
        "--registry",
        "reg",
        "--package",
        &format!("dist/{APP}-1.1.0.zbot"),
        "--url",
        &url("1.1.0"),
        "--publisher",
        "bob",
        "--format",
        "json",
    ]);
    assert_eq!(json.code, 2, "{}", json.all());
    assert!(json.stdout.contains("--github-login"));
}
