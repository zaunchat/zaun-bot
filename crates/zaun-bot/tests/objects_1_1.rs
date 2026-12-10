//! zaun:bot 1.1 in the object layer, natively: the role builders and AutoMod alerts. The calls
//! themselves need a host.

use zaun_bot::Permissions;
use zaun_bot::raw::roles::{NewRole, RoleEdit};
use zaun_bot::types::RawEvent;

#[test]
fn role_builders_fill_the_wit_records() {
    let new = NewRole::named("Moderators")
        .color(0x00ff_0000)
        .permissions(Permissions::KICK_MEMBERS)
        .hoist();
    assert_eq!(new.name, "Moderators");
    assert_eq!(new.color, Some(0x00ff_0000));
    assert_eq!(new.permissions, Permissions::KICK_MEMBERS.bits());
    assert!(new.hoist && !new.mentionable);
    let edit = RoleEdit::new().name("Mods").color(None);
    assert_eq!(edit.name.as_deref(), Some("Mods"));
    assert_eq!(edit.color, Some(None));
    assert!(edit.permissions.is_none() && edit.hoist.is_none());
}

#[cfg(feature = "json")]
#[test]
fn automod_alerts_read_from_raw_events() {
    let raw = RawEvent {
        kind: "automod.alert".into(),
        json: r#"{"rule_id":"A1","rule_name":"spam","trigger":"keyword","member_id":"M1","source":"message",
                 "source_channel_id":"C1","message_id":"X","matched":"bad","actions":["block","alert"]}"#
            .into(),
    };
    let alert = raw.automod_alert().expect("an alert");
    assert_eq!(alert.rule_name, "spam");
    assert_eq!(alert.actions, ["block", "alert"]);
    assert_eq!(alert.source_channel_id.as_deref(), Some("C1"));
    assert_eq!(alert.timeout_until, None);
    let other = RawEvent {
        kind: "automod.rules_updated".into(),
        json: "{}".into(),
    };
    assert!(other.automod_alert().is_none());
}
