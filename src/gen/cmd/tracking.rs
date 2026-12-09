use std::process::ExitCode;

use clap::{Arg, ArgMatches, Command};

use crate::gen::runtime::{self, CliOverrides, Context};

pub fn command() -> Command {
    Command::new("tracking")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("list")
                .about("Search tracking info by condition")
                .arg(
                    Arg::new("number")
                        .long("number")
                        .help("Comma-separated tracking numbers to filter (up to 200 numbers)."),
                )
                .arg(
                    Arg::new("carrier")
                        .long("carrier")
                        .value_parser(clap::value_parser!(i64))
                        .help("Filter by 17TRACK numeric carrier code."),
                )
                .arg(
                    Arg::new("data-origin")
                        .long("data-origin")
                        .help("Filter by upload source (Api, Manual, or Import)."),
                )
                .arg(
                    Arg::new("package-status")
                        .long("package-status")
                        .help("Filter by standardized main package status."),
                )
                .arg(
                    Arg::new("register-time-from")
                        .long("register-time-from")
                        .help("Filter start time for registration (UTC, e.g. 2026-01-01)."),
                )
                .arg(
                    Arg::new("register-time-to")
                        .long("register-time-to")
                        .help("Filter end time for registration (UTC, e.g. 2026-02-01)."),
                )
                .arg(
                    Arg::new("tracking-status")
                        .long("tracking-status")
                        .help("Filter by automatic tracking state (Tracking or Stopped)."),
                )
                .arg(
                    Arg::new("sync-status")
                        .long("sync-status")
                        .num_args(0..=1)
                        .require_equals(true)
                        .default_missing_value("true")
                        .value_parser(clap::value_parser!(bool))
                        .help("Filter by latest carrier data synchronization result (true = sync successful, false = sync failed; added in v2.4)."),
                )
                .arg(
                    Arg::new("track-time-from")
                        .long("track-time-from")
                        .help("Filter start time for latest carrier tracking attempt (UTC)."),
                )
                .arg(
                    Arg::new("track-time-to")
                        .long("track-time-to")
                        .help("Filter end time for latest carrier tracking attempt (UTC)."),
                )
                .arg(
                    Arg::new("push-time-from")
                        .long("push-time-from")
                        .help("Filter start time for latest webhook push (UTC)."),
                )
                .arg(
                    Arg::new("push-time-to")
                        .long("push-time-to")
                        .help("Filter end time for latest webhook push (UTC)."),
                )
                .arg(
                    Arg::new("push-status")
                        .long("push-status")
                        .help("Filter by webhook push status (NotPushed, Success, or Failure)."),
                )
                .arg(
                    Arg::new("push-status-code")
                        .long("push-status-code")
                        .value_parser(clap::value_parser!(i64))
                        .help("Filter by HTTP status code returned by your webhook endpoint (e.g. 200)."),
                )
                .arg(
                    Arg::new("stop-track-time-from")
                        .long("stop-track-time-from")
                        .help("Filter start time when automatic tracking stopped (UTC)."),
                )
                .arg(
                    Arg::new("stop-track-time-to")
                        .long("stop-track-time-to")
                        .help("Filter end time when automatic tracking stopped (UTC)."),
                )
                .arg(
                    Arg::new("page-no")
                        .long("page-no")
                        .value_parser(clap::value_parser!(i64))
                        .help("Page index (40 records per page)."),
                )
                .arg(
                    Arg::new("order-by")
                        .long("order-by")
                        .help("Sort order for returned tracking records."),
                ),
        )
        .subcommand(
            Command::new("delete")
                .about("Delete tracking numbers")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("change-carrier")
                .about("Change carrier")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("change-info")
                .about("Change registration info")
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
                .about("Get tracking details")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("get-realtime-info")
                .visible_alias("realtime")
                .about("Get real-time tracking details")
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
                .about("Register tracking numbers")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("retrack")
                .about("Retrack a stopped tracking number")
                .arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body as a JSON string")
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("stop")
                .about("Stop tracking")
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
        ["tracking", "list"] => handle_tracking_list(ctx, o, cmd_path, m).await,
        ["tracking", "delete"] => handle_tracking_delete(ctx, o, cmd_path, m).await,
        ["tracking", "change-carrier"] => handle_tracking_change_carrier(ctx, o, cmd_path, m).await,
        ["tracking", "change-info"] => handle_tracking_change_info(ctx, o, cmd_path, m).await,
        ["tracking", "get-info"] => handle_tracking_get_info(ctx, o, cmd_path, m).await,
        ["tracking", "get-realtime-info"] => handle_tracking_get_realtime_info(ctx, o, cmd_path, m).await,
        ["tracking", "push"] => handle_tracking_push(ctx, o, cmd_path, m).await,
        ["tracking", "register"] => handle_tracking_register(ctx, o, cmd_path, m).await,
        ["tracking", "retrack"] => handle_tracking_retrack(ctx, o, cmd_path, m).await,
        ["tracking", "stop"] => handle_tracking_stop(ctx, o, cmd_path, m).await,
        _ => {
            eprintln!("error: unknown command: {}", cmd_path.join(" "));
            ExitCode::FAILURE
        }
    }
}

async fn handle_tracking_list<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/gettracklist".to_string();
    let mut body = serde_json::Map::new();
    if let Some(v) = m.get_one::<String>("number") {
        body.insert("number".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<i64>("carrier") {
        body.insert("carrier".to_string(), serde_json::Value::from(*v));
    }
    if let Some(v) = m.get_one::<String>("data-origin") {
        body.insert("data_origin".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("package-status") {
        body.insert("package_status".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("register-time-from") {
        body.insert("register_time_from".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("register-time-to") {
        body.insert("register_time_to".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("tracking-status") {
        body.insert("tracking_status".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<bool>("sync-status") {
        body.insert("sync_status".to_string(), serde_json::Value::Bool(*v));
    }
    if let Some(v) = m.get_one::<String>("track-time-from") {
        body.insert("track_time_from".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("track-time-to") {
        body.insert("track_time_to".to_string(), serde_json::Value::String(v.clone()));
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
    if let Some(v) = m.get_one::<i64>("push-status-code") {
        body.insert("push_status_code".to_string(), serde_json::Value::from(*v));
    }
    if let Some(v) = m.get_one::<String>("stop-track-time-from") {
        body.insert("stop_track_time_from".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<String>("stop-track-time-to") {
        body.insert("stop_track_time_to".to_string(), serde_json::Value::String(v.clone()));
    }
    if let Some(v) = m.get_one::<i64>("page-no") {
        body.insert("page_no".to_string(), serde_json::Value::from(*v));
    }
    if let Some(v) = m.get_one::<String>("order-by") {
        body.insert("order_by".to_string(), serde_json::Value::String(v.clone()));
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

async fn handle_tracking_delete<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/deletetrack".to_string();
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

async fn handle_tracking_change_carrier<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/changecarrier".to_string();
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

async fn handle_tracking_change_info<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/changeinfo".to_string();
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

async fn handle_tracking_get_info<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/gettrackinfo".to_string();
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

async fn handle_tracking_get_realtime_info<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/getRealTimeTrackInfo".to_string();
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

async fn handle_tracking_push<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/push".to_string();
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

async fn handle_tracking_register<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/register".to_string();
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

async fn handle_tracking_retrack<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/retrack".to_string();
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

async fn handle_tracking_stop<O: CliOverrides>(
    ctx: &Context,
    o: &O,
    cmd_path: &[String],
    m: &ArgMatches,
) -> ExitCode {
    let path = "/stoptrack".to_string();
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
