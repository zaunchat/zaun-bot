//! `zbot`: scaffold, build, pack, sign, verify, release and submit Zaun bots (ADR-0019,
//! specification §4.9).
//!
//! Exit codes: 0 ok, 1 refused (a check failed), 2 usage or file error.

mod build_cmd;
mod check;
mod cli;
mod cli_release;
mod clock;
mod config_keys;
mod dev;
mod files;
mod gates;
mod hostcheck;
mod inspect;
mod keys;
mod local_network;
mod manifest;
mod minimum;
mod naming;
mod output;
mod package;
mod perms;
mod record;
mod release;
mod row;
mod scaffold;
mod sign;
mod stdio;
mod submit;
mod verify;

use std::process::ExitCode;

use clap::Parser as _;

pub use cli::Lang;
use cli::{Cli, Command};
use output::{Failure, Format, Outcome, Report, finish};

/// A command that prints its own output and returns a plain error.
fn plain(result: Result<(), String>) -> Outcome {
    result.map(|()| Report::default()).map_err(Failure::Usage)
}

fn main() -> ExitCode {
    let (outcome, format) = match Cli::parse().command {
        Command::New { name, lang, app_id } => (
            plain(scaffold::run(&name, lang, app_id.as_deref())),
            Format::Text,
        ),
        Command::Build { dir } => (plain(build_cmd::run(&dir).map(|_| ())), Format::Text),
        Command::Pack {
            dir,
            component,
            out,
            unsigned,
            key,
            output,
        } => (
            package::pack(&dir, component, out, unsigned, key),
            output.format,
        ),
        Command::Dev {
            dir,
            host,
            config,
            data,
            json,
            no_watch,
        } => (
            plain(dev::run(&dev::Options {
                dir,
                host,
                config,
                data,
                json,
                no_watch,
            })),
            Format::Text,
        ),
        Command::Inspect { package } => (inspect::run(&package), Format::Text),
        Command::Keygen { out, output } => (keys::keygen(out), output.format),
        Command::Sign {
            package,
            key,
            out,
            output,
        } => (sign::run(&package, key.as_deref(), out), output.format),
        Command::Verify { package, output } => (verify::run(&package), output.format),
        Command::Check { path, output } => (check::run(&path), output.format),
        Command::Release(args) => {
            let format = args.output.format;
            (release::run(args.into_args()), format)
        }
        Command::Submit(args) => {
            let format = args.output.format;
            (submit::run(args.into_args()), format)
        }
    };
    finish(outcome, format)
}
