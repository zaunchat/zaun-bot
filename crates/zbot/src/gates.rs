//! The `@since` gates of the `zaun:bot` WIT this zbot was built with: for each interface, the
//! version that added it and the version that added each of its functions. Read from the WIT
//! itself (embedded), so the table never drifts from it.

/// `[major, minor, patch]`.
pub type Version = [u64; 3];

/// One interface: its gate and its functions' gates.
#[derive(Debug, Default)]
pub struct Interface {
    /// The interface's name, as imported (`voice-moderation`).
    pub name: String,
    /// The version that added it (the larger of its own gate and the world import's).
    pub since: Version,
    /// Each function's name (`list`, not `%list`) and gate (the interface's when it has none).
    pub functions: Vec<(String, Version)>,
}

/// The WIT files the gates come from.
const WIT: [&str; 2] = [
    include_str!("../../../wit/types.wit"),
    include_str!("../../../wit/host.wit"),
];

/// The 1.x line starts at 1.0.0: an item without a gate is in every 1.x world.
const FIRST: Version = [1, 0, 0];

/// `1.2.3` → `[1, 2, 3]`; `None` for anything else.
pub fn version(text: &str) -> Option<Version> {
    let mut out = [0u64; 3];
    let mut parts = text.split('.');
    for slot in &mut out {
        *slot = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

/// The gate a line `@since(version = 1.1.0)` sets for the next item.
fn since(line: &str) -> Option<Version> {
    let inner = line.strip_prefix("@since(")?.strip_suffix(')')?;
    version(inner.split_once('=')?.1.trim())
}

/// The name before `: func(` on a function line.
fn function(line: &str) -> Option<&str> {
    let (name, rest) = line.split_once(':')?;
    rest.trim_start()
        .starts_with("func(")
        .then(|| name.trim().trim_start_matches('%'))
}

/// Every interface of the embedded WIT, with its gates.
pub fn interfaces() -> Vec<Interface> {
    let mut out: Vec<Interface> = Vec::new();
    for wit in WIT {
        parse(wit, &mut out);
    }
    out
}

fn parse(wit: &str, out: &mut Vec<Interface>) {
    let (mut depth, mut pending, mut current, mut in_world) = (0usize, None, None, false);
    for raw in wit.lines() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(v) = since(line) {
            pending = Some(v);
            continue;
        }
        let gate = pending.take().unwrap_or(FIRST);
        if depth == 0 {
            if let Some(name) = line.strip_prefix("interface ") {
                let name = name.trim_end_matches('{').trim().to_owned();
                current = Some(out.len());
                out.push(Interface {
                    name,
                    since: gate,
                    functions: Vec::new(),
                });
            }
            in_world = line.starts_with("world ");
        } else if depth == 1 {
            if let (Some(i), Some(name)) = (current.and_then(|i| out.get_mut(i)), function(line)) {
                let since = gate.max(i.since);
                i.functions.push((name.to_owned(), since));
            }
            if let Some(name) = line.strip_prefix("import ").filter(|_| in_world) {
                let name = name.trim_end_matches(';').trim();
                if let Some(i) = out.iter_mut().find(|i| i.name == name) {
                    i.since = i.since.max(gate);
                }
            }
        }
        depth += line.matches('{').count();
        depth = depth.saturating_sub(line.matches('}').count());
        if depth == 0 {
            current = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate(iface: &str, func: &str) -> Option<Version> {
        let all = interfaces();
        let i = all.iter().find(|i| i.name == iface)?;
        i.functions.iter().find(|(n, _)| n == func).map(|(_, v)| *v)
    }

    #[test]
    fn the_gates_come_from_the_wit() {
        assert_eq!(gate("messages", "send"), Some([1, 0, 0]));
        assert_eq!(gate("messages", "get"), Some([1, 1, 0]));
        assert_eq!(gate("storage", "compare-and-set"), Some([1, 1, 0]));
        assert_eq!(gate("audit", "list"), Some([1, 0, 0]));
        assert_eq!(gate("roles", "create"), Some([1, 1, 0]));
        assert_eq!(gate("automod", "list"), Some([1, 1, 0]));
        assert_eq!(gate("voice-moderation", "move"), Some([1, 1, 0]));
        assert_eq!(gate("channels", "set-overrides"), Some([1, 0, 0]));
        assert_eq!(gate("channels", "encrypted"), Some([1, 3, 0]));
        assert_eq!(gate("channels", "create-encrypted"), Some([1, 3, 0]));
        let all = interfaces();
        assert!(
            all.iter()
                .any(|i| i.name == "types" && i.functions.is_empty())
        );
        // Every function of the WIT is found: count `: func(` lines inside interfaces.
        let found: usize = all.iter().map(|i| i.functions.len()).sum();
        let lines = WIT
            .iter()
            .flat_map(|w| w.lines())
            .filter(|l| function(l.trim()).is_some() && !l.trim().starts_with("export "))
            .count();
        assert_eq!(found, lines);
    }

    /// An interface without a gate would count as 1.0.0: every one must have its own.
    #[test]
    fn every_interface_is_gated() {
        for wit in WIT {
            let mut previous = "";
            for line in wit.lines().map(str::trim) {
                if line.starts_with("interface ") || line.starts_with("world ") {
                    assert!(previous.starts_with("@since("), "{line} has no @since");
                }
                if !line.is_empty() && !line.starts_with("//") {
                    previous = line;
                }
            }
        }
    }
}
