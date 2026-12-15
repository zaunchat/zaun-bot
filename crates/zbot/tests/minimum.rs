//! The world `zbot pack` writes for a 1.x component: the oldest 1.x world that has every
//! `zaun:bot` function it imports.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::Env;

fn leb(mut n: usize, out: &mut Vec<u8>) {
    loop {
        let byte = u8::try_from(n & 0x7f).unwrap();
        n >>= 7;
        if n == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

fn name(n: &str, out: &mut Vec<u8>) {
    out.push(0x00);
    leb(n.len(), out);
    out.extend_from_slice(n.as_bytes());
}

fn section(id: u8, count: usize, body: &[u8], out: &mut Vec<u8>) {
    let mut s = Vec::new();
    leb(count, &mut s);
    s.extend_from_slice(body);
    out.push(id);
    leb(s.len(), out);
    out.extend(s);
}

/// A component importing each `(instance, functions)`: an instance type per import, whose
/// functions take nothing and return nothing (only their names matter here).
fn component(imports: &[(&str, &[&str])]) -> Vec<u8> {
    let mut out = b"\0asm\x0d\x00\x01\x00".to_vec();
    let mut types = Vec::new();
    for (_, functions) in imports {
        types.push(0x42);
        leb(1 + functions.len(), &mut types);
        types.extend_from_slice(&[0x01, 0x40, 0x00, 0x01, 0x00]);
        for f in *functions {
            types.push(0x04);
            name(f, &mut types);
            types.extend_from_slice(&[0x01, 0x00]);
        }
    }
    section(0x07, imports.len(), &types, &mut out);
    let mut body = Vec::new();
    for (i, (instance, _)) in imports.iter().enumerate() {
        name(instance, &mut body);
        body.push(0x05);
        leb(i, &mut body);
    }
    section(0x0a, imports.len(), &body, &mut out);
    out
}

/// Packs and signs `wasm`, checks that `verify` (the registry's checks) accepts the package,
/// and returns the header's world and what `inspect` prints.
fn pack(wasm: &[u8]) -> (String, String) {
    let env = Env::new();
    env.keygen("k/publisher.key");
    let dir = env.bot("bot", "io.github.alice.mod", "1.0.0", "");
    std::fs::write(dir.join("bot.wasm"), wasm).unwrap();
    let run = env.run(&[
        "pack",
        "bot",
        "--component",
        "bot/bot.wasm",
        "--key",
        "k/publisher.key",
        "-o",
        "p.zbot",
    ]);
    assert_eq!(run.code, 0, "{}", run.all());
    let verify = env.run(&["verify", "p.zbot"]);
    assert_eq!(verify.code, 0, "{}", verify.all());
    let check = env.run(&["check", "p.zbot", "--format", "json"]);
    let v: serde_json::Value = serde_json::from_str(&check.stdout).unwrap();
    let inspect = env.run(&["inspect", "p.zbot"]);
    assert_eq!(inspect.code, 0, "{}", inspect.all());
    (v["world"].as_str().unwrap().to_owned(), inspect.stdout)
}

#[test]
fn only_1_0_functions_of_1_1_instances_need_a_1_0_host() {
    let wasm = component(&[
        ("zaun:bot/types@1.1.0", &[]),
        ("zaun:bot/messages@1.1.0", &["send", "history"]),
        ("zaun:bot/storage@1.1.0", &["get", "set"]),
        ("wasi:cli/environment@0.2.6", &["get-environment"]),
    ]);
    let (world, inspect) = pack(&wasm);
    assert_eq!(world, "zaun:bot/bot@1.0.0");
    assert!(
        inspect.contains("zaun:bot/bot@1.0.0 (minimum host world; built for zaun:bot/bot@1.1.0)"),
        "{inspect}"
    );
}

#[test]
fn a_1_1_function_or_interface_needs_a_1_1_host() {
    let roles = component(&[("zaun:bot/roles@1.1.0", &["create"])]);
    assert_eq!(pack(&roles).0, "zaun:bot/bot@1.1.0");
    let get = component(&[("zaun:bot/messages@1.1.0", &["send", "get"])]);
    assert_eq!(pack(&get).0, "zaun:bot/bot@1.1.0");
}

#[test]
fn a_1_3_function_needs_a_1_3_host() {
    let old = component(&[("zaun:bot/channels@1.3.0", &["create", "edit"])]);
    assert_eq!(pack(&old).0, "zaun:bot/bot@1.0.0");
    let encrypted = component(&[("zaun:bot/channels@1.3.0", &["create", "encrypted"])]);
    assert_eq!(pack(&encrypted).0, "zaun:bot/bot@1.3.0");
}

#[test]
fn an_unknown_function_keeps_the_build_version() {
    let wasm = component(&[("zaun:bot/messages@1.1.0", &["send", "teleport"])]);
    assert_eq!(pack(&wasm).0, "zaun:bot/bot@1.1.0");
}
