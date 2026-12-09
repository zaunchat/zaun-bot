//! The files `zbot submit` starts a new bot or publisher with. Lines the publisher must
//! fill in carry [`TODO`]; `zbot submit` refuses while any is left.

/// The mark on lines the publisher must fill in.
pub const TODO: &str = "TODO(zbot)";

use zaun_community_protocol::command::object::Manifest;
use zaun_registry::spec::{AppId, Date, Handle, HttpsUrl, KeyId, Login};

fn quoted(text: &str) -> String {
    toml::Value::String(text.to_owned()).to_string()
}

/// A starter `listing.toml`. It parses, so the full check can run on it.
pub fn listing(handle: &Handle, source: &HttpsUrl, description: Option<&str>) -> String {
    let summary = description
        .and_then(|d| d.lines().map(str::trim).find(|l| !l.is_empty()))
        .filter(|l| (1..=140).contains(&l.chars().count()))
        .unwrap_or("TODO(zbot): one line about what the bot does");
    format!(
        "# How the bot is presented. Answer each marked line below, then delete its mark.\n\
         # Format: https://github.com/zaunchat/zaun-registry/blob/main/schemas/listing.schema.json\n\n\
         publisher = {handle}\n\
         # TODO(zbot): check the summary (1-140 characters, one line).\n\
         summary = {summary}\n\
         # TODO(zbot): 1-3 of community, developer, fun, games, integrations, moderation, music,\n\
         # productivity, utility.\n\
         categories = [\"utility\"]\n\
         # TODO(zbot): the bot's licence, an SPDX expression like \"MIT\" or \"MIT OR Apache-2.0\".\n\
         license = \"TODO\"\n\n\
         [source]\n\
         repo = {repo}\n",
        handle = quoted(handle.as_str()),
        summary = quoted(summary),
        repo = quoted(source.as_str()),
    )
}

/// A starter `README.md`.
pub fn readme(manifest: &Manifest) -> String {
    let about = manifest.description.as_deref().unwrap_or_default();
    format!(
        "# {name}\n\n{about}\n\n\
         TODO(zbot): say what the bot does, its commands, and why it needs each permission. The \
         marketplace shows this page. Remove this line when done.\n",
        name = manifest.name,
    )
}

/// The namespace a new publisher claims for `app_id`: `io.github.<login>` for a GitHub
/// app id, else the app id without its last label (a domain, which needs a proof file).
fn namespace(app_id: &AppId, login: &Login, github_id: u64) -> String {
    let id = app_id.as_str();
    let gh = format!("io.github.{}", login.as_str().to_ascii_lowercase());
    if id.starts_with(&format!("{gh}.")) {
        return format!(
            "[[namespaces]]\nname = {}\ngithub_id = {github_id}\n",
            quoted(&gh)
        );
    }
    let parent = id.rsplit_once('.').map_or(id, |(p, _)| p);
    let domain: Vec<&str> = parent.split('.').rev().collect();
    format!(
        "# A domain namespace needs https://{}/.well-known/zaun-publisher.txt listing your key id.\n\
         [[namespaces]]\nname = {}\n",
        domain.join("."),
        quoted(parent)
    )
}

/// A new `publishers/<handle>.toml` with its first maintainer, namespace and key.
pub fn publisher(
    app_id: &AppId,
    login: &Login,
    github_id: u64,
    key: KeyId,
    added: &Date,
) -> String {
    format!(
        "# A publisher: who may change its bots, the app ids it claims and its signing keys.\n\
         # Format: https://github.com/zaunchat/zaun-registry/blob/main/schemas/publisher.schema.json\n\n\
         name = {name}\n\n\
         [[maintainers]]\nlogin = {name}\ngithub_id = {github_id}\n\n\
         {ns}\n\
         # The key id `zbot keygen` printed. Rows are never removed.\n\
         [[keys]]\nid = \"{key}\"\nadded = \"{added}\"\nstatus = \"active\"\n",
        name = quoted(login.as_str()),
        ns = namespace(app_id, login, github_id),
    )
}

/// The header of a new `releases.toml`.
pub const RELEASES: &str = "# APPEND-ONLY. `zbot submit` adds one [[release]] row per version after it has\n\
# verified the signed package. Once a row is merged, only `yanked` may be set on it.\n\
# Format: https://github.com/zaunchat/zaun-registry/blob/main/schemas/releases.schema.json\n";

/// What to do after a submit that passed. `first_release`: the publisher has no other
/// release yet, so its publisher file may still need its own pull request.
pub fn next_steps(handle: &Handle, app_id: &AppId, version: &str, first_release: bool) -> String {
    let mut s = String::from("Next steps, in the registry checkout:\n");
    if first_release {
        s.push_str(&format!(
            "  1. If publishers/{handle}.toml is not on the registry's main branch yet, it goes first, alone:\n     \
             git switch -c publisher-{handle} && git add publishers/{handle}.toml && git commit -m \"Add publisher {handle}\"\n     \
             Push it and open a pull request. A key cannot sign a release in the pull request that adds it.\n  \
             2. After it merges, update your fork's main branch, then:\n     "
        ));
    } else {
        s.push_str("  1. ");
    }
    s.push_str(&format!(
        "git switch -c {app_id}-{version} && git add bots/{app_id} && git commit -m \"Add {app_id} {version}\"\n"
    ));
    s.push_str("  Then push the branch to your fork and open a pull request. Registry CI runs the same checks, then a maintainer reviews it.");
    s
}
