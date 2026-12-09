use std::process::ExitCode;

use clap::{Arg, ArgMatches, Command};

use crate::gen::runtime::{self, CliOverrides, Context};

pub fn command() -> Command {
    Command::new("air-cargo")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("list")
                .about("Get list of AWB numbers")
                .arg(
                    Arg::new("number")
                        .long("number")
                        .help("Air Waybill number."),
                )
                .arg(
                    Arg::new("icao")
                        .long("icao")
                        .help("Airline ICAO code (e.g. QTR for Qatar Airways)."),
                )
                .arg(
                    Arg::new("register-time-from")
                        .long("register-time-from")
                        .help("Registration start date (UTC)."),
                )
                .arg(
                    Arg::new("register-time-to")
                        .long("register-time-to")
                        .help("Registration end date (UTC)."),
                )
                .arg(
                    Arg::new("track-time-from")
                        .long("track-time-from")
                        .help("Latest tracking start date (UTC)."),
                )
                .arg(
                    Arg::new("track-time-to")
                        .long("track-time-to")
                        .help("Latest tracking end date (UTC)."),
                )
                .arg(
                    Arg::new("tracking-status")
                        .long("tracking-status")
                        .help("Auto-tracking status (Tracking or Stopped)."),
                )
                .arg(
                    Arg::new("push-time-from")
                        .long("push-time-from")
                        .help("Latest push start date (UTC)."),
                )
                .arg(
                    Arg::new("push-time-to")
                        .long("push-time-to")
                        .help("Latest push end date (UTC)."),
                )
                .arg(
                    Arg::new("push-status")
                        .long("push-status")
                        .help("Latest webhook push status."),
                )
                .arg(
                    Arg::new("stop-track-time-from")
                        .long("stop-track-time-from")
                        .help("Stop tracking start date (UTC)."),
                )
                .arg(
                    Arg::new("stop-track-time-to")
                        .long("stop-track-time-to")
                        .help("Stop tracking end date (UTC)."),
                )
                .arg(
                    Arg::new("package-status")
                        .long("package-status")
                        .help("Air Waybill main status (7 enum values)."),
                )
                .arg(
                    Arg::new("order-by")
                        .long("order-by")
                        .help("Result sort order."),
                )
                .arg(
                    Arg::new("page-no")
                        .long("page-no")
                        .value_parser(clap::value_parser!(i64))
                        .help("Page index (40 records per page)."),
                ),
        )
        .subcommand(
            Command::new("delete")
                .about("Delete bill of lading numbers")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("get-info")
                .visible_alias("info")
                .about("Get waybill number details")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("push")
                .about("Get a push manually")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("register")
                .about("Register an AWB number")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("retrack")
                .about("Re-track stopped AWB numbers")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("stop")
                .about("Stop tracking an AWB number")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
}

pub async fn run<O: CliOverrides>(ctx: &Context, o: &O, cmd_path: &[String], m: &ArgMatches) -> ExitCode {
    let parts: Vec<&str> = cmd_path.iter().map(String::as_str).collect();
    match parts.as_slice() {
        ["air-cargo", "list"] => handle_air_cargo_list(ctx, o, cmd_path, m).await,
        ["air-cargo", "delete"] => handle_air_cargo_delete(ctx, o, cmd_path, m).await,
        ["air-cargo", "get-info"] => handle_air_cargo_get_info(ctx, o, cmd_path, m).await,
        ["air-cargo", "push"] => handle_air_cargo_push(ctx, o, cmd_path, m).await,
        ["air-cargo", "register"] => handle_air_cargo_register(ctx, o, cmd_path, m).await,
        ["air-cargo", "retrack"] => handle_air_cargo_retrack(ctx, o, cmd_path, m).await,
        ["air-cargo", "stop"] => handle_air_cargo_stop(ctx, o, cmd_path, m).await,
        _ => {
            eprintln!("error: unknown command: {}", cmd_path.join(" "));
            ExitCode::FAILURE
        }
    }
}

async fn handle_air_cargo_list<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/awb/v2/gettracklist".to_string();
    let mut body = serde_json::Map::new();
    if let Some(v) = m.get_one::<String>("number") {
        body.insert("number".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("icao") {
        body.insert("icao".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("register-time-from") {
        body.insert("register_time_from".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("register-time-to") {
        body.insert("register_time_to".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("track-time-from") {
        body.insert("track_time_from".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("track-time-to") {
        body.insert("track_time_to".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("tracking-status") {
        body.insert("tracking_status".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("push-time-from") {
        body.insert("push_time_from".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("push-time-to") {
        body.insert("push_time_to".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("push-status") {
        body.insert("push_status".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("stop-track-time-from") {
        body.insert("stop_track_time_from".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("stop-track-time-to") {
        body.insert("stop_track_time_to".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("package-status") {
        body.insert("package_status".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("order-by") {
        body.insert("order_by".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<i64>("page-no") {
        body.insert("page_no".to_string(), serde_json::Value::from(*v));
    }
    let body_bytes = match serde_json::to_vec(&serde_json::Value::Object(body)) {
        Ok(bytes) => bytes,
        Err(err) => return o.print_error(cmd_path, &runtime::Error::Invalid(err.to_string())),
    };
    let req = runtime::Request {
        method: "POST",
        path,
        query: Vec::new(),
        headers: Vec::new(),
        body: Some(body_bytes),
    };
    runtime::run_request(ctx, o, cmd_path, req).await
}

async fn handle_air_cargo_delete<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/awb/v2/deletetrack".to_string();
    let body_bytes = match m.get_one::<String>("body").map(|v| match v.strip_prefix('@') {
        Some("-") => {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf).map(|_| buf).map_err(|err| format!("stdin: {err}"))
        }
        Some(literal) if literal.starts_with('@') => Ok(literal.as_bytes().to_vec()),
        Some(file) => std::fs::read(file).map_err(|err| format!("{file}: {err}")),
        None => Ok(v.clone().into_bytes()),
    }) {
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(err)) => return o.print_error(cmd_path, &runtime::Error::Invalid(format!("--body {err}"))),
        None => None,
    };
    let req = runtime::Request {
        method: "POST",
        path,
        query: Vec::new(),
        headers: Vec::new(),
        body: body_bytes,
    };
    runtime::run_request(ctx, o, cmd_path, req).await
}

async fn handle_air_cargo_get_info<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/awb/v2/gettrackinfo".to_string();
    let body_bytes = match m.get_one::<String>("body").map(|v| match v.strip_prefix('@') {
        Some("-") => {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf).map(|_| buf).map_err(|err| format!("stdin: {err}"))
        }
        Some(literal) if literal.starts_with('@') => Ok(literal.as_bytes().to_vec()),
        Some(file) => std::fs::read(file).map_err(|err| format!("{file}: {err}")),
        None => Ok(v.clone().into_bytes()),
    }) {
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(err)) => return o.print_error(cmd_path, &runtime::Error::Invalid(format!("--body {err}"))),
        None => None,
    };
    let req = runtime::Request {
        method: "POST",
        path,
        query: Vec::new(),
        headers: Vec::new(),
        body: body_bytes,
    };
    runtime::run_request(ctx, o, cmd_path, req).await
}

async fn handle_air_cargo_push<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/awb/v2/push".to_string();
    let body_bytes = match m.get_one::<String>("body").map(|v| match v.strip_prefix('@') {
        Some("-") => {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf).map(|_| buf).map_err(|err| format!("stdin: {err}"))
        }
        Some(literal) if literal.starts_with('@') => Ok(literal.as_bytes().to_vec()),
        Some(file) => std::fs::read(file).map_err(|err| format!("{file}: {err}")),
        None => Ok(v.clone().into_bytes()),
    }) {
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(err)) => return o.print_error(cmd_path, &runtime::Error::Invalid(format!("--body {err}"))),
        None => None,
    };
    let req = runtime::Request {
        method: "POST",
        path,
        query: Vec::new(),
        headers: Vec::new(),
        body: body_bytes,
    };
    runtime::run_request(ctx, o, cmd_path, req).await
}

async fn handle_air_cargo_register<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/awb/v2/register".to_string();
    let body_bytes = match m.get_one::<String>("body").map(|v| match v.strip_prefix('@') {
        Some("-") => {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf).map(|_| buf).map_err(|err| format!("stdin: {err}"))
        }
        Some(literal) if literal.starts_with('@') => Ok(literal.as_bytes().to_vec()),
        Some(file) => std::fs::read(file).map_err(|err| format!("{file}: {err}")),
        None => Ok(v.clone().into_bytes()),
    }) {
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(err)) => return o.print_error(cmd_path, &runtime::Error::Invalid(format!("--body {err}"))),
        None => None,
    };
    let req = runtime::Request {
        method: "POST",
        path,
        query: Vec::new(),
        headers: Vec::new(),
        body: body_bytes,
    };
    runtime::run_request(ctx, o, cmd_path, req).await
}

async fn handle_air_cargo_retrack<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/awb/v2/retrack".to_string();
    let body_bytes = match m.get_one::<String>("body").map(|v| match v.strip_prefix('@') {
        Some("-") => {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf).map(|_| buf).map_err(|err| format!("stdin: {err}"))
        }
        Some(literal) if literal.starts_with('@') => Ok(literal.as_bytes().to_vec()),
        Some(file) => std::fs::read(file).map_err(|err| format!("{file}: {err}")),
        None => Ok(v.clone().into_bytes()),
    }) {
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(err)) => return o.print_error(cmd_path, &runtime::Error::Invalid(format!("--body {err}"))),
        None => None,
    };
    let req = runtime::Request {
        method: "POST",
        path,
        query: Vec::new(),
        headers: Vec::new(),
        body: body_bytes,
    };
    runtime::run_request(ctx, o, cmd_path, req).await
}

async fn handle_air_cargo_stop<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/awb/v2/stoptrack".to_string();
    let body_bytes = match m.get_one::<String>("body").map(|v| match v.strip_prefix('@') {
        Some("-") => {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf).map(|_| buf).map_err(|err| format!("stdin: {err}"))
        }
        Some(literal) if literal.starts_with('@') => Ok(literal.as_bytes().to_vec()),
        Some(file) => std::fs::read(file).map_err(|err| format!("{file}: {err}")),
        None => Ok(v.clone().into_bytes()),
    }) {
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(err)) => return o.print_error(cmd_path, &runtime::Error::Invalid(format!("--body {err}"))),
        None => None,
    };
    let req = runtime::Request {
        method: "POST",
        path,
        query: Vec::new(),
        headers: Vec::new(),
        body: body_bytes,
    };
    runtime::run_request(ctx, o, cmd_path, req).await
}
