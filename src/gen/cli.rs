use std::process::ExitCode;

use clap::ArgMatches;

use super::cmd;
use super::runtime::{CliOverrides, Context, CustomCommands};

/// The generated root command tree.
pub fn root_command() -> clap::Command {
    clap::Command::new("17track")
        .about("Global multi-carrier shipment tracking API supporting 3,645+ carriers worldwide with structured additional fields, carrier official multilingual events, provider_tips, sync_status, automated background tracking, webhook push notifications, and real-time queries.")
        .version("2.4.0")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(cmd::air_cargo::command())
        .subcommand(cmd::quota::command())
        .subcommand(cmd::tracking::command())
}

/// Parse args, resolve the invoked command path, and dispatch — custom commands
/// first (so user registrations can override generated behavior), then the
/// generated handlers.
pub async fn run<O: CliOverrides>(o: O, customs: CustomCommands) -> ExitCode {
    let matches = customs.graft(root_command()).get_matches();
    let ctx = Context::from_env();
    let (cmd_path, leaf) = descend(&matches);

    if let Some(handler) = customs.find(&cmd_path) {
        return match handler(ctx.clone(), leaf.clone()).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => o.print_error(&cmd_path, &err),
        };
    }

    match cmd_path.first().map(String::as_str) {
        Some("air-cargo") => cmd::air_cargo::run(&ctx, &o, &cmd_path, leaf).await,
        Some("quota") => cmd::quota::run(&ctx, &o, &cmd_path, leaf).await,
        Some("tracking") => cmd::tracking::run(&ctx, &o, &cmd_path, leaf).await,
        _ => {
            eprintln!("error: unknown command: {}", cmd_path.join(" "));
            ExitCode::FAILURE
        }
    }
}

/// Walk matches to the invoked leaf, collecting the full command path.
fn descend(matches: &ArgMatches) -> (Vec<String>, &ArgMatches) {
    let mut path = Vec::new();
    let mut current = matches;
    while let Some((name, sub)) = current.subcommand() {
        path.push(name.to_string());
        current = sub;
    }
    (path, current)
}
