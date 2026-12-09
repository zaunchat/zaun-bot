//! App ids under example domains: they pass every format check, but nobody can prove such
//! a namespace, so a registry refuses their first release. Warn early.

use zaun_registry::{Diagnostic, ErrorCode};

/// Whether `app_id` sits under a domain reserved for examples and tests (RFC 2606):
/// `example`, `test`, `invalid` and `localhost`, and `example.com`, `example.org` and
/// `example.net`.
pub fn example_domain(app_id: &str) -> bool {
    let mut labels = app_id.split('.');
    matches!(
        (labels.next(), labels.next()),
        (Some("example" | "test" | "invalid" | "localhost"), _)
            | (Some("com" | "org" | "net"), Some("example"))
    )
}

/// A warning for an app id under an example domain, if it is one.
pub fn warning(app_id: &str) -> Option<Diagnostic> {
    example_domain(app_id).then(|| {
        Diagnostic::warning(
            ErrorCode::Namespace,
            format!("{app_id} is under an example domain, which no one can prove, so a registry refuses its first release"),
        )
        .with_hint("Set app_id in zaun-bot.toml to io.github.<your GitHub login>.<name>, or to a domain you own, before you release.")
    })
}

/// A warning when a new publisher's GitHub login does not own the app id's namespace.
pub fn login_warning(app_id: &str, login: &str) -> Option<Diagnostic> {
    let own = format!("io.github.{}.", login.to_ascii_lowercase());
    (!app_id.starts_with("io.github.") && !app_id.starts_with(&own)).then(|| {
        Diagnostic::warning(
            ErrorCode::Namespace,
            format!("{app_id} is not under io.github.{login}, so the registry needs a domain proof for it"),
        )
        .with_hint(format!(
            "Rename the bot to {own}<name>, or publish https://<domain>/.well-known/zaun-publisher.txt listing your key."
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_domains_are_recognised() {
        assert!(example_domain("com.example.weather"));
        assert!(example_domain("example.harborlabs.feedback"));
        assert!(example_domain("test.acme.bot"));
        assert!(!example_domain("io.github.alice.weather"));
        assert!(!example_domain("org.examples.weather"));
        assert!(login_warning("com.acme.bot", "alice").is_some());
        assert!(login_warning("io.github.alice.bot", "alice").is_none());
    }
}
