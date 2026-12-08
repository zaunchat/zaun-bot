//! A member's events as console lines: messages, private answers, modals, failures.

use serde_json::Value;

use super::message;
use super::render::{Modal, View};

impl View {
    pub(super) fn event(&mut self, line: &Value) -> Vec<String> {
        let p = self.paint;
        // The community's setup is not news; neither is another member's copy.
        if !self.ready || line["to"].as_str() != Some(self.member.as_str()) {
            return Vec::new();
        }
        let e = &line["event"];
        let body = &e["body"];
        let author = line["author"].as_str().unwrap_or("?");
        let channel = line["channel"]
            .as_str()
            .map(|c| format!("#{c}"))
            .unwrap_or_default();
        let kind = e["type"].as_str().unwrap_or_default();
        let head = |edited: &str| format!("{} {}{edited}:", p.dim(&channel), p.bold(author));
        match kind {
            "message.created" | "message.updated" => {
                let edited = if kind == "message.updated" {
                    " (edited)"
                } else {
                    ""
                };
                self.message(body, &head(edited))
            }
            "message.deleted" => vec![p.dim(&format!("{channel} a message was deleted"))],
            "interaction.message" => match body["op"].as_str() {
                Some("deleted") => vec![p.dim("  (only you) a private answer was deleted")],
                _ if body["message"]["flags"].as_u64().unwrap_or(0) & 128 != 0 => {
                    vec![p.dim(&format!("  (only you) {author} is thinking…"))]
                }
                _ => self.message(
                    &body["message"],
                    &format!("{} {}:", p.dim("(only you)"), p.bold(author)),
                ),
            },
            "interaction.modal" => self.modal(body),
            "interaction.failed" => vec![p.red(&format!(
                "✗ the interaction failed: {}",
                body["reason"].as_str().unwrap_or("?")
            ))],
            "command.updated" => {
                let names: Vec<String> = body["commands"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|c| c["name"].as_str())
                    .map(|n| format!("/{n}"))
                    .collect();
                vec![p.dim(&format!("  · commands: {}", names.join(" ")))]
            }
            // Typing and presence signals would drown the conversation.
            other if other.starts_with("signal.") => Vec::new(),
            other => vec![p.dim(format!("  · {other} {channel}").trim_end())],
        }
    }

    fn message(&mut self, m: &Value, head: &str) -> Vec<String> {
        let mut pressable = Vec::new();
        let out = message::lines(m, head, self.paint, &mut pressable);
        if !pressable.is_empty() {
            self.pressable = pressable;
        }
        out
    }

    fn modal(&mut self, body: &Value) -> Vec<String> {
        let p = self.paint;
        self.modal = Some(Modal {
            interaction_id: body["interaction_id"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            custom_id: body["custom_id"].as_str().unwrap_or_default().to_owned(),
        });
        let mut out = vec![p.bold(&format!(
            "▣ modal “{}”",
            body["title"].as_str().unwrap_or_default()
        ))];
        for c in body["components"].as_array().into_iter().flatten() {
            let input = if c["component"].is_object() {
                &c["component"]
            } else {
                c
            };
            if let Some(id) = input["custom_id"].as_str() {
                let label = c["label"]
                    .as_str()
                    .or_else(|| input["label"].as_str())
                    .unwrap_or(id);
                out.push(format!("    {label}: {}", p.accent(&format!("{id}=…"))));
            } else if let Some(t) = c["content"].as_str() {
                out.push(format!("    {t}"));
            }
        }
        out.push(p.dim("    answer with :submit id=value …"));
        out
    }
}
