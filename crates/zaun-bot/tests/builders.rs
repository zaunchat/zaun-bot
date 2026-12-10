//! The builders' output equals what the raw WIT types say.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zaun_bot::types::{ChoiceValue, CommandEntry, OptionKind, OptionValue};
use zaun_bot::{CreateCommand, CreateCommandOption as Opt, FromOption, Options, Permissions};

mod common;
use common::*;

#[test]
fn every_option_kind_and_its_settings() {
    let kinds = [
        (Opt::boolean("b", "d"), OptionKind::Boolean),
        (Opt::number("n", "d"), OptionKind::Number),
        (Opt::channel("c", "d"), OptionKind::Channel),
        (Opt::role("r", "d"), OptionKind::Role),
        (Opt::mentionable("m", "d"), OptionKind::Mentionable),
        (Opt::attachment("a", "d"), OptionKind::Attachment),
    ];
    for (b, kind) in kinds {
        assert_eq!(b.build().kind, kind);
    }
    let o = Opt::integer("sides", "Sides")
        .min(2.0)
        .max(100.0)
        .int_choice("d20", 20)
        .build();
    assert_eq!((o.min_value, o.max_value), (Some(2.0), Some(100.0)));
    assert!(matches!(o.choices[0].value, ChoiceValue::Integer(20)));
    let c = Opt::channel("where", "Where")
        .channel_types(["text", "announcement"])
        .localized_description("ar", "أين")
        .build();
    assert_eq!(c.channel_types, ["text", "announcement"]);
    assert_eq!(c.description_localizations[0].locale, "ar");
}

#[test]
fn needs_sets_default_member_permissions() {
    let cmd = CreateCommand::new("ban", "Ban")
        .needs(Permissions::BAN_MEMBERS)
        .build();
    assert_eq!(cmd.default_member_permissions, Some(1 << 8));
    assert_eq!(
        CreateCommand::new("x", "y")
            .owner_only()
            .build()
            .default_member_permissions,
        Some(0)
    );
    let def = CreateCommand::new("t", "T")
        .option(Opt::boolean("on", "On"))
        .build();
    assert!(
        matches!(&def.options[0], CommandEntry::ValueOption(o) if o.kind == OptionKind::Boolean)
    );
}

#[test]
fn typed_option_reads() {
    let mut cmd = command(
        "tickets",
        Some("settings"),
        Some("set"),
        vec![
            opt("limit", OptionKind::Integer, OptionValue::Integer(3)),
            opt("neg", OptionKind::Integer, OptionValue::Integer(-3)),
            opt("ratio", OptionKind::Number, OptionValue::Number(0.5)),
            opt("for", OptionKind::String, OptionValue::Text("1h".into())),
            opt("who", OptionKind::User, OptionValue::Id(A.into())),
        ],
    );
    cmd.resolved.members.push(member(A, &[]));
    assert_eq!(cmd.path(), "tickets settings set");
    assert_eq!(cmd.get::<u32>("limit"), Some(3));
    assert_eq!(cmd.get::<u32>("neg"), None, "out of range");
    assert_eq!(cmd.number("limit"), Some(3.0));
    assert_eq!(cmd.number("ratio"), Some(0.5));
    assert_eq!(
        cmd.get::<std::time::Duration>("for"),
        Some(std::time::Duration::from_secs(3600))
    );
    assert_eq!(cmd.id("who"), Some(A));
    assert_eq!(
        cmd.member("who").map(|m| m.display_name.as_str()),
        Some("Sam")
    );
    assert!(cmd.role("who").is_none());
    assert_eq!(
        cmd.require::<bool>("limit").unwrap_err().message(),
        "Option `limit` has the wrong kind of value."
    );
    assert_eq!(
        cmd.require::<String>("q").unwrap_err().message(),
        "Missing option `q`."
    );
    assert_eq!(cmd.str("for"), Some("1h"));
    assert_eq!(
        String::from_option(&OptionValue::Id(B.into())).as_deref(),
        Some(B)
    );
}

#[test]
fn modal_values_cover_selects() {
    let mut m = modal("open-form");
    m.components.push(zaun_bot::types::ModalValue {
        id: None,
        custom_id: "category".into(),
        component_type: 3,
        value: None,
        values: vec!["billing".into()],
    });
    m.components.push(zaun_bot::types::ModalValue {
        id: None,
        custom_id: "text".into(),
        component_type: 4,
        value: Some("hi".into()),
        values: vec![],
    });
    assert_eq!(m.value("category"), Some("billing"));
    assert_eq!(m.value("text"), Some("hi"));
    assert_eq!(m.values("category"), ["billing"]);
    assert!(m.values("none").is_empty());
}

#[test]
fn string_select_from_owned_pairs() {
    let rows = vec![("Ticket 1".to_owned(), "t:1".to_owned())];
    let zaun_bot::CreateSelectMenu::Strings(s) =
        zaun_bot::CreateSelectMenu::string_options("cancel", rows)
    else {
        panic!("a string select");
    };
    assert_eq!(
        (
            s.custom_id.as_str(),
            s.options[0].label.as_str(),
            s.options[0].value.as_str()
        ),
        ("cancel", "Ticket 1", "t:1")
    );
}
