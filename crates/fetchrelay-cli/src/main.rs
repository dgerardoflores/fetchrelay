//! `fetchrelay-cli`: sends the requests of a FetchRelay collection from the
//! command line, for scripts and CI.

mod args;
mod flow;
mod iteration;
mod report;
mod source;

use std::io::{self, Write};
use std::process::ExitCode;

use fetchrelay_core::domain::collection::SavedRequest;
use fetchrelay_core::domain::group::ImportedCollection;
use fetchrelay_core::domain::model::Request;
use fetchrelay_core::run::{Runner, SendOptions};
use fetchrelay_core::script::{Effect, ScriptError, ScriptHost, ScriptInput, ScriptScopes};
use fetchrelay_http::{ReqwestTransport, TlsOptions, try_build_client};
use fetchrelay_script::Engine;

use crate::args::{Command, RunOptions, USAGE};
use crate::report::Outcome;

fn main() -> ExitCode {
    if log::set_logger(&StderrLog).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
    match args::utf8(std::env::args_os().skip(1)).and_then(args::parse) {
        Ok(Command::Run(options)) => match run(&options) {
            Ok(0) => ExitCode::SUCCESS,
            Ok(_) => ExitCode::FAILURE,
            Err(e) => {
                eprintln!("fetchrelay-cli: {e}");
                ExitCode::from(2)
            }
        },
        Ok(Command::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("fetchrelay-cli {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("fetchrelay-cli: {e}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// The library crates' warnings, such as a saved request that couldn't be
/// read, on stderr.
struct StderrLog;

impl log::Log for StderrLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn && metadata.target().starts_with("fetchrelay")
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            eprintln!("fetchrelay-cli: {}", record.args());
        }
    }

    fn flush(&self) {}
}

/// The scripting engine, or nothing with `--no-scripts`.
struct Scripting {
    enabled: bool,
}

impl ScriptHost for Scripting {
    fn run(&self, source: &str, input: ScriptInput) -> Result<Vec<Effect>, ScriptError> {
        if self.enabled {
            Engine.run(source, input)
        } else {
            Ok(Vec::new())
        }
    }
}

/// Sends the requests in order, reporting each as it finishes, and returns
/// how many failed.
fn run(options: &RunOptions) -> Result<usize, String> {
    let loaded = source::load(options)?;
    let available: Vec<&SavedRequest> = loaded
        .collections
        .iter()
        .flat_map(ImportedCollection::all_requests)
        .filter(|r| {
            options
                .request
                .as_ref()
                .is_none_or(|wanted| r.id == *wanted || r.name == *wanted)
        })
        .collect();
    // Resolve and validate the complete plan before sending any requests.
    let steps = match &options.flow {
        Some(path) => flow::load(path)?.resolve(&available)?,
        None => available
            .into_iter()
            .map(|request| flow::Step {
                request,
                expected: Vec::new(),
                extract: Default::default(),
                stop_on_failure: false,
            })
            .collect(),
    };
    if steps.is_empty() {
        return Err(match &options.request {
            Some(wanted) => format!("no request is called '{wanted}'"),
            None => "the collection has no requests".to_owned(),
        });
    }

    let client = try_build_client(TlsOptions {
        accept_invalid_certs: options.insecure,
        ..TlsOptions::default()
    })?;
    let runner = Runner::new(
        ReqwestTransport::new(client),
        SendOptions {
            timeout: options.timeout,
            ..SendOptions::default()
        },
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("cannot start the async runtime: {e}"))?;

    let output_error = |e: io::Error| format!("cannot write the results: {e}");
    let host = Scripting {
        enabled: options.scripts,
    };
    let mut env = loaded.env;
    let mut globals = loaded.script_globals;
    let mut collections: std::collections::HashMap<_, _> = loaded
        .collections
        .iter()
        .map(|c| (c.collection.id.clone(), c.collection.variables.clone()))
        .collect();
    let rows = match &options.iteration_data {
        Some(path) => iteration::load(path)?,
        None => vec![Vec::new()],
    };
    let mut locals = Vec::new();
    let mut out = io::stdout().lock();
    let mut outcomes = Vec::new();
    for data in rows {
        for step in &steps {
            let saved = step.request;
            let request = Request::from(saved.clone());
            let scopes = ScriptScopes {
                globals: globals.clone(),
                collection_available: true,
                collection: collections
                    .get(&saved.collection_id)
                    .cloned()
                    .unwrap_or_default(),
                data: data.clone(),
            };
            let run = runtime.block_on(runner.run_with_scopes_and_locals(
                &host,
                &loaded.global,
                request,
                Some(&mut env),
                &scopes,
                &locals,
            ));
            let updated = if run.response.is_some() {
                &run.tests
            } else {
                &run.pre_request
            };
            globals.clone_from(&updated.scopes.globals);
            collections.insert(
                saved.collection_id.clone(),
                updated.scopes.collection.clone(),
            );
            locals.clone_from(&updated.locals);
            let extracted = if step.extract.is_empty() {
                Ok(Vec::new())
            } else {
                match &run.response {
                    Some(response) => flow::extract(&response.body, &step.extract),
                    None => Err("flow extraction requires a response".into()),
                }
            };
            let mut outcome = Outcome::new(&saved.name, run);
            if !step.expected.is_empty() {
                outcome.passed = outcome.error.is_none()
                    && outcome.status != 0
                    && step.expected.contains(&outcome.status)
                    && outcome.tests.iter().all(|test| test.passed);
            }
            match extracted {
                Ok(values) if outcome.passed => {
                    for (key, value) in values {
                        locals.retain(|(name, _)| name != &key);
                        locals.push((key, value));
                    }
                }
                Err(error) => {
                    outcome.passed = false;
                    outcome.error.get_or_insert(error);
                }
                _ => {}
            }
            if !options.json {
                report::line(&mut out, &outcome).map_err(output_error)?;
            }
            let stop = step.stop_on_failure && !outcome.passed;
            outcomes.push(outcome);
            if stop {
                break;
            }
        }
    }
    if options.json {
        report::json(&mut out, &outcomes)
    } else {
        report::summary(&mut out, &outcomes)
    }
    .map_err(output_error)?;
    out.flush().map_err(output_error)?;
    Ok(report::failures(&outcomes))
}
