//! AutoMod alerts (zaun:bot 1.1, feature `json`): the `automod.alert` event reaches bots as
//! [`Event::Other`](crate::types::Event::Other), and [`RawEvent::automod_alert`] reads it.
//!
//! ```ignore
//! // EventHandler::automod_action gets each alert; in a low-level `Bot`, read them from raw events:
//! if let Some(alert) = event.automod_alert() {
//!     log_info!("{} matched {}", alert.member_id, alert.rule_name);
//! }
//! ```

use crate::types::RawEvent;

/// A rule matched, on the stream of the text channel its `alert` action names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomodAlert {
    /// The rule.
    pub rule_id: String,
    /// Its name.
    pub rule_name: String,
    /// Its trigger kind.
    pub trigger: String,
    /// Who matched it.
    pub member_id: String,
    /// `message`, `edit`, `display_name`, `status` or `join`.
    pub source: String,
    /// The channel of the message, when one matched.
    pub source_channel_id: Option<String>,
    /// The message, when one matched.
    pub message_id: Option<String>,
    /// At most 100 characters of the matched text; empty without `message_content`.
    pub matched: String,
    /// The rule's action kinds.
    pub actions: Vec<String>,
    /// When the timeout it gave ends, ms.
    pub timeout_until: Option<u64>,
}

impl RawEvent {
    /// The alert, when this is an `automod.alert` whose body reads as one.
    #[must_use]
    pub fn automod_alert(&self) -> Option<AutomodAlert> {
        if self.kind != "automod.alert" {
            return None;
        }
        let v: serde_json::Value = serde_json::from_str(&self.json).ok()?;
        let text = |k: &str| {
            v.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        Some(AutomodAlert {
            rule_id: text("rule_id")?,
            rule_name: text("rule_name")?,
            trigger: text("trigger")?,
            member_id: text("member_id")?,
            source: text("source")?,
            source_channel_id: text("source_channel_id"),
            message_id: text("message_id"),
            matched: text("matched").unwrap_or_default(),
            actions: v
                .get("actions")
                .and_then(serde_json::Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            timeout_until: v.get("timeout_until").and_then(serde_json::Value::as_u64),
        })
    }
}
