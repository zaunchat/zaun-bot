//! The world a package header names for a 1.x component: the oldest 1.x world that has every
//! `zaun:bot` function the component imports (ADR-0021 in zaun-community). wasmtime links a
//! 1.x component to any host of its major that has each imported function, so a bot built
//! with a newer SDK that uses only 1.0 functions still runs on a 1.0 host.

use wasmparser::component_types::ComponentEntityType;
use wasmparser::{Parser, Payload, Validator};

use crate::gates::{self, Version};

/// The minimum world of a component built for `built` (`[1, n, p]`): the largest `@since` of
/// the interfaces and functions it imports, at least 1.0.0 and at most `built`. `built` itself
/// when anything is unknown to this zbot (an interface, a function, a newer minor) or the
/// component does not validate: always a world the component runs on.
pub fn of(wasm: &[u8], built: Version) -> Version {
    imports(wasm)
        .and_then(|list| needed(&list, built))
        .map_or(built, |v| v.min(built))
}

/// The largest gate of `imports` (`(interface@version, functions)`), or `None` when one is
/// unknown.
fn needed(imports: &[(String, Vec<String>)], built: Version) -> Option<Version> {
    let table = gates::interfaces();
    let mut out: Version = [1, 0, 0];
    for (name, functions) in imports {
        let Some((iface, v)) = name
            .strip_prefix("zaun:bot/")
            .and_then(|r| r.split_once('@'))
        else {
            continue;
        };
        let imported = gates::version(v)?;
        if imported[0] != built[0] || imported[1] > built[1] {
            return None;
        }
        let known = table.iter().find(|i| i.name == iface)?;
        out = out.max(known.since);
        for f in functions {
            let (_, since) = known.functions.iter().find(|(n, _)| n == f)?;
            out = out.max(*since);
        }
    }
    Some(out)
}

/// Each top-level import's full name and the functions of its instance type; `None` when the
/// component does not validate.
fn imports(wasm: &[u8]) -> Option<Vec<(String, Vec<String>)>> {
    let types = Validator::new_with_features(zaun_registry::package::host_features())
        .validate_all(wasm)
        .ok()?;
    let mut depth = 0usize;
    let mut out = Vec::new();
    for payload in Parser::new(0).parse_all(wasm) {
        match payload.ok()? {
            Payload::Version { .. } => depth += 1,
            Payload::End(_) => depth = depth.saturating_sub(1),
            Payload::ComponentImportSection(reader) if depth == 1 => {
                for import in reader {
                    let import = import.ok()?;
                    let item = types.component_item_for_import(import.name.name)?;
                    let functions = match item.ty {
                        ComponentEntityType::Instance(id) => types[id]
                            .exports
                            .iter()
                            .filter(|(_, e)| matches!(e.ty, ComponentEntityType::Func(_)))
                            .map(|(n, _)| n.clone())
                            .collect(),
                        _ => Vec::new(),
                    };
                    out.push((import.name.full_name().into_owned(), functions));
                }
            }
            _ => {}
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn import(name: &str, functions: &[&str]) -> (String, Vec<String>) {
        (
            name.to_owned(),
            functions.iter().map(|f| (*f).to_owned()).collect(),
        )
    }

    #[test]
    fn the_largest_gate_of_what_is_imported() {
        let old = [
            import("zaun:bot/messages@1.1.0", &["send", "history"]),
            import("zaun:bot/types@1.1.0", &[]),
            import("wasi:io/streams@0.2.0", &["x"]),
        ];
        assert_eq!(needed(&old, [1, 1, 0]), Some([1, 0, 0]));
        let get = [import("zaun:bot/messages@1.1.0", &["send", "get"])];
        assert_eq!(needed(&get, [1, 1, 0]), Some([1, 1, 0]));
        let roles = [import("zaun:bot/roles@1.1.0", &[])];
        assert_eq!(needed(&roles, [1, 1, 0]), Some([1, 1, 0]));
    }

    #[test]
    fn unknown_means_the_build_version() {
        let unknown_fn = [import("zaun:bot/messages@1.1.0", &["teleport"])];
        assert_eq!(needed(&unknown_fn, [1, 1, 0]), None);
        let unknown_iface = [import("zaun:bot/weather@1.1.0", &["get"])];
        assert_eq!(needed(&unknown_iface, [1, 1, 0]), None);
        let mixed = [import("zaun:bot/messages@1.2.0", &["send"])];
        assert_eq!(needed(&mixed, [1, 1, 0]), None);
        assert_eq!(of(b"not wasm", [1, 1, 0]), [1, 1, 0]);
    }
}
