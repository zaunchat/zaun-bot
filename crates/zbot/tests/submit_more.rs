//! `zbot submit`: starter publisher files for other namespaces, and community registries
//! checked against a downloaded official catalog.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Env, REV, Run, official_catalog, snapshot};
use zaun_community_protocol::b64;
use zaun_registry::keys::{KeyKind, SecretKeyFile};
use zaun_registry::spec::{Publisher, read};

fn release(env: &Env, app: &str) -> Run {
    env.bot("bot", app, "1.0.0", "");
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

fn submit(env: &Env, app: &str, login: &str, extra: &[&str]) -> Run {
    let package = format!("dist/{app}-1.0.0.zbot");
    let url = format!("https://github.com/alice/ping/releases/download/v1.0.0/{app}-1.0.0.zbot");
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
        "--github-login",
        login,
        "--github-id",
        "42",
    ];
    args.extend(extra);
    env.run(&args)
}

#[test]
fn a_domain_app_id_gets_a_domain_namespace_and_a_foreign_github_one_is_refused() {
    let env = Env::new();
    env.keygen("k/publisher.key");
    env.registry("reg", "private");
    assert_eq!(release(&env, "org.example.ping").code, 0);
    let run = submit(&env, "org.example.ping", "alice", &[]);
    assert_eq!(run.code, 1, "TODO(zbot) lines block: {}", run.all());
    let text = std::fs::read(env.path("reg/publishers/alice.toml")).unwrap();
    let publisher: Publisher = read("alice.toml", &text).unwrap();
    assert_eq!(publisher.namespaces[0].name.as_str(), "org.example");
    assert_eq!(publisher.namespaces[0].github_id, None);
    assert!(
        String::from_utf8(text)
            .unwrap()
            .contains("example.org/.well-known/zaun-publisher.txt")
    );

    let other = Env::new();
    other.keygen("k/publisher.key");
    other.registry("reg", "private");
    assert_eq!(release(&other, "io.github.bob.ping").code, 0);
    let before = snapshot(&other.path("reg"));
    let refused = submit(&other, "io.github.bob.ping", "alice", &[]);
    assert_eq!(refused.code, 1, "{}", refused.all());
    assert!(
        refused.stderr.contains("error[E-NAMESPACE]"),
        "{}",
        refused.stderr
    );
    assert_eq!(snapshot(&other.path("reg")), before, "nothing is written");
}

#[test]
fn a_community_registry_needs_the_official_catalog() {
    let env = Env::new();
    env.keygen("k/publisher.key");
    let (official, public) = SecretKeyFile::generate(KeyKind::Registry).unwrap();
    env.community("reg", &official);
    official_catalog(&env, "official.json", &official);
    let (other, _) = SecretKeyFile::generate(KeyKind::Registry).unwrap();
    official_catalog(&env, "forged.json", &other);
    public.write(&env.path("official.pub")).unwrap();
    let key = b64::encode(public.key.as_bytes());
    let app = "io.github.alice.ping";
    assert_eq!(release(&env, app).code, 0);

    let before = snapshot(&env.path("reg"));
    let forged = submit(
        &env,
        app,
        "alice",
        &["--official", "forged.json", "--official-key", &key],
    );
    assert_eq!(forged.code, 1, "{}", forged.all());
    assert!(
        forged.stderr.contains("error[E-CATALOG-SIGNATURE]"),
        "{}",
        forged.stderr
    );
    assert_eq!(snapshot(&env.path("reg")), before, "nothing is written");

    // Regression: without an official catalog, nothing is written at all.
    let without = submit(&env, app, "alice", &[]);
    assert_eq!(without.code, 1);
    assert!(
        without.stderr.contains("error[E-FETCH] registry.toml"),
        "{}",
        without.stderr
    );
    assert!(
        without.stderr.contains("Download catalog.json"),
        "{}",
        without.stderr
    );
    assert_eq!(snapshot(&env.path("reg")), before, "nothing is written");
    // A key that is not policy.official.key is refused; the key is never needed.
    other.public().write(&env.path("forged.pub")).unwrap();
    let wrong = submit(
        &env,
        app,
        "alice",
        &[
            "--official",
            "official.json",
            "--official-key",
            "forged.pub",
        ],
    );
    assert_eq!(wrong.code, 1, "{}", wrong.all());
    assert!(
        wrong.stderr.contains("is not the policy.official.key"),
        "{}",
        wrong.stderr
    );
    let starter = submit(&env, app, "alice", &["--official", "official.json"]);
    assert_eq!(starter.code, 1, "TODO lines block: {}", starter.all());

    let bot = "reg/bots/io.github.alice.ping";
    let listing = std::fs::read_to_string(env.path(&format!("{bot}/listing.toml"))).unwrap();
    let listing: String = listing
        .lines()
        .filter(|l| !l.contains("TODO(zbot)") && !l.starts_with("# productivity"))
        .map(|l| {
            if l.starts_with("license") {
                "license = \"MIT\""
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(env.path(&format!("{bot}/listing.toml")), listing).unwrap();
    std::fs::write(
        env.path(&format!("{bot}/README.md")),
        "# Ping\n\nAnswers /ping.\n",
    )
    .unwrap();
    // The catalog in the directory above the checkout is found without any flag.
    std::fs::copy(env.path("official.json"), env.path("catalog.json")).unwrap();
    std::fs::copy(env.path("official.json.sig"), env.path("catalog.json.sig")).unwrap();
    let with = submit(&env, app, "alice", &["--official-key", "official.pub"]);
    assert_eq!(with.code, 0, "{}", with.all());
    assert!(with.stdout.contains("already listed"));
}
