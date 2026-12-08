//! A message as console lines: its text, embeds and components, each button or select
//! numbered for `:click N` / `:select N`.

use serde_json::Value;

use super::render::{Paint, Pressable};

/// Lines for message `m`; its buttons and selects are added to `pressable`.
pub fn lines(m: &Value, head: &str, paint: Paint, pressable: &mut Vec<Pressable>) -> Vec<String> {
    let mut out = Vec::new();
    let content = m["content"].as_str().unwrap_or_default();
    let mut text = content.lines();
    out.push(format!("{head} {}", text.next().unwrap_or_default()));
    out.extend(text.map(|l| format!("    {l}")));
    for e in m["embeds"].as_array().into_iter().flatten() {
        embed(e, paint, &mut out);
    }
    let id = m["message_id"].as_str().unwrap_or_default();
    let mut row = Vec::new();
    for c in m["components"].as_array().into_iter().flatten() {
        component(c, id, paint, pressable, &mut row, &mut out);
    }
    flush(&mut row, &mut out);
    for a in m["attachments"].as_array().into_iter().flatten() {
        let name = a["name"].as_str().or_else(|| a["filename"].as_str());
        out.push(paint.dim(&format!("    📎 {}", name.unwrap_or("file"))));
    }
    out
}

fn embed(e: &Value, paint: Paint, out: &mut Vec<String>) {
    let bar = paint.accent("    ┃");
    let mut put = |s: String| out.push(format!("{bar} {s}"));
    if let Some(a) = e["author"]["name"].as_str() {
        put(paint.dim(a));
    }
    if let Some(t) = e["title"].as_str() {
        put(paint.bold(t));
    }
    for l in e["description"].as_str().unwrap_or_default().lines() {
        put(l.to_owned());
    }
    for f in e["fields"].as_array().into_iter().flatten() {
        let (n, v) = (f["name"].as_str(), f["value"].as_str());
        put(format!(
            "{}: {}",
            paint.bold(n.unwrap_or_default()),
            v.unwrap_or_default()
        ));
    }
    if let Some(f) = e["footer"]["text"].as_str() {
        put(paint.dim(f));
    }
}

/// Buttons waiting to be printed on one line.
type Row = Vec<String>;

fn flush(row: &mut Row, out: &mut Vec<String>) {
    if !row.is_empty() {
        out.push(format!("    {}", row.join(" ")));
        row.clear();
    }
}

fn component(
    c: &Value,
    message: &str,
    paint: Paint,
    pressable: &mut Vec<Pressable>,
    row: &mut Row,
    out: &mut Vec<String>,
) {
    let mut children = |list: &Value, row: &mut Row, out: &mut Vec<String>| {
        for child in list.as_array().into_iter().flatten() {
            component(child, message, paint, pressable, row, out);
        }
    };
    match c["type"].as_u64().unwrap_or_default() {
        // Action row, container, section (its accessory too), label.
        1 | 17 => {
            flush(row, out);
            children(&c["components"], row, out);
            flush(row, out);
        }
        9 => {
            children(&c["components"], row, out);
            component(&c["accessory"], message, paint, pressable, row, out);
        }
        18 => component(&c["component"], message, paint, pressable, row, out),
        2 => {
            let label = c["label"].as_str().or_else(|| c["emoji"]["name"].as_str());
            let label = label.unwrap_or("button");
            if let Some(url) = c["url"].as_str() {
                row.push(paint.dim(&format!("[↗ {label} {url}]")));
                return;
            }
            let disabled = c["disabled"].as_bool().unwrap_or(false);
            let n = pressable.len() + 1;
            pressable.push(Pressable::button(message, c));
            let text = format!("[{n} {label}]");
            row.push(if disabled {
                paint.dim(&text)
            } else {
                paint.accent(&text)
            });
        }
        3 | 5 | 6 | 7 | 8 => {
            flush(row, out);
            let n = pressable.len() + 1;
            pressable.push(Pressable::select(message, c));
            let hint = c["placeholder"].as_str().unwrap_or("choose");
            let options: Vec<String> = c["options"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|o| {
                    format!(
                        "{}={}",
                        o["label"].as_str().unwrap_or("?"),
                        o["value"].as_str().unwrap_or("?")
                    )
                })
                .collect();
            let options = if options.is_empty() {
                String::new()
            } else {
                format!(": {}", options.join(", "))
            };
            out.push(format!(
                "    {}",
                paint.accent(&format!("[{n} ▾ {hint}{options}]"))
            ));
        }
        10 => {
            flush(row, out);
            let text = c["content"].as_str().unwrap_or_default();
            out.extend(text.lines().map(|l| format!("    {l}")));
        }
        14 => {
            flush(row, out);
            out.push(paint.dim("    ────"));
        }
        11..=13 => out.push(paint.dim("    [media]")),
        _ => {}
    }
}
