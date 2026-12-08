//! The dev host's output lines as console text, from the current member's point of view.

use serde_json::Value;

pub use super::paint::Paint;

/// A button or select that `:click` / `:select` can use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pressable {
    /// Its message.
    pub message_id: String,
    /// Its `custom_id`.
    pub custom_id: String,
    /// A select (takes values) rather than a button.
    pub select: bool,
}

impl Pressable {
    /// Button `c` of message `m`.
    pub fn button(m: &str, c: &Value) -> Self {
        let custom_id = c["custom_id"].as_str().unwrap_or_default().to_owned();
        Self {
            message_id: m.to_owned(),
            custom_id,
            select: false,
        }
    }
    /// Select `c` of message `m`.
    pub fn select(m: &str, c: &Value) -> Self {
        Self {
            select: true,
            ..Self::button(m, c)
        }
    }
}

/// The last modal opened for the current member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modal {
    /// The interaction that opened it.
    pub interaction_id: String,
    /// Its `custom_id`.
    pub custom_id: String,
}

/// What the console shows and where it is.
#[derive(Debug)]
pub struct View {
    /// Who the console speaks as.
    pub member: String,
    /// The current channel's name.
    pub channel: String,
    /// The channels' names.
    pub channels: Vec<String>,
    /// Buttons and selects of the last message that had any.
    pub pressable: Vec<Pressable>,
    /// The last modal.
    pub modal: Option<Modal>,
    /// Styling.
    pub paint: Paint,
    /// Whether the host said `ready` (events before it are the setup's).
    pub ready: bool,
}

impl View {
    /// A console for "you" in #general.
    pub fn new(paint: Paint) -> Self {
        Self {
            member: "you".into(),
            channel: "general".into(),
            channels: Vec::new(),
            pressable: Vec::new(),
            modal: None,
            paint,
            ready: false,
        }
    }

    /// The console lines for one output line of the dev host.
    pub fn render(&mut self, line: &Value) -> Vec<String> {
        let p = self.paint;
        if let Some(ready) = line.get("ready") {
            return self.ready(ready);
        }
        if let Some(e) = line.get("event") {
            return self.event(e);
        }
        if let Some(l) = line.get("log") {
            let level = l["level"].as_str().unwrap_or_default();
            let text = format!("  {level:>5} │ {}", l["line"].as_str().unwrap_or_default());
            return vec![if level == "error" {
                p.red(&text)
            } else {
                p.dim(&text)
            }];
        }
        if let Some(c) = line.get("crash") {
            let (kind, error) = (c["kind"].as_str(), c["error"].as_str());
            let text = format!(
                "✗ bot {}: {}",
                kind.unwrap_or("crashed"),
                error.unwrap_or_default()
            );
            return vec![p.red(&text)];
        }
        if let Some(f) = line.get("file") {
            let (to, caption) = (f["to"].as_str(), f["caption"].as_str());
            return vec![p.dim(&format!(
                "  📎 file for {}: {}",
                to.unwrap_or("?"),
                caption.unwrap_or_default()
            ))];
        }
        if let Some(r) = line.get("reply") {
            return self.reply(r);
        }
        Vec::new()
    }

    fn ready(&mut self, r: &Value) -> Vec<String> {
        self.ready = true;
        let p = self.paint;
        self.channels = r["channels"]
            .as_object()
            .map(|c| c.keys().cloned().collect())
            .unwrap_or_default();
        let bot = &r["bot"];
        let chans: Vec<String> = self.channels.iter().map(|c| format!("#{c}")).collect();
        vec![
            p.green(&format!(
                "● {} {} is running in a throwaway local community (dev only: all it asks for is granted)",
                bot["name"].as_str().unwrap_or("bot"),
                bot["version"].as_str().unwrap_or_default()
            )),
            p.dim(&format!("  channels {} · members you (owner), tester · :help for commands", chans.join(" "))),
        ]
    }

    fn reply(&self, r: &Value) -> Vec<String> {
        let p = self.paint;
        let to = r["to"].as_str().unwrap_or("request");
        if r["ok"] != true {
            let e = &r["error"];
            let code = e["code"].as_str().unwrap_or("ERROR");
            let msg = e["message"]
                .as_str()
                .map_or_else(|| e.to_string(), str::to_owned);
            return vec![p.red(&format!("✗ {to}: {code} {msg}"))];
        }
        let result = &r["result"];
        match to {
            "reload" => vec![p.green(&format!(
                "↻ reloaded {} {}",
                result["name"].as_str().unwrap_or("bot"),
                result["version"].as_str().unwrap_or_default()
            ))],
            "config" => vec![p.dim(&format!("  config {result}"))],
            "commands" => {
                let list = result["commands"].as_array().into_iter().flatten();
                let names: Vec<String> = list
                    .map(|c| {
                        format!(
                            "/{} — {}",
                            c["name"].as_str().unwrap_or("?"),
                            c["description"].as_str().unwrap_or_default()
                        )
                    })
                    .collect();
                if names.is_empty() {
                    vec![p.dim("  no slash commands")]
                } else {
                    names.iter().map(|n| format!("  {n}")).collect()
                }
            }
            _ => Vec::new(),
        }
    }
}
