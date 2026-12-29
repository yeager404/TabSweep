use std::env;
use std::process::ExitCode;

use serde_json::error;
use tabsweep::desktop::xdg::XdgOpener;
use tabsweep::error::TabSweepError;
use tabsweep::handoff::dispatcher::{self, Dispatcher};
use tabsweep::handoff::checker;
use tabsweep::receiver::server;
use tabsweep::config::Settings;
use tabsweep::desktop::folders;

#[tokio::main]
async fn main() -> ExitCode {
    let Some(input) = env::args().nth(1) else {
        eprintln!("Usage tabsweep serve");
        eprintln!("Usage: tabsweep <link or PDF path>");
        return ExitCode::FAILURE;
    };

    let dispatcher = Dispatcher::new(Box::new(XdgOpener));

    let result = match input.as_str() {
        "serve" => serve(dispatcher).await,
        _ => open_once(&input, &dispatcher),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tabsweep: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn serve(dispatcher: Dispatcher) -> Result<(), TabSweepError> {
    let settings = match folders::settings_file() {
        Some(path) => Settings::load(&path)?,
        None => Settings::default(),
    };
    server::run(settings.socket_address(), dispatcher).await
}

fn open_once(input:&str, dispatcher: &Dispatcher) -> Result<(), TabSweepError> {
    let content = checker::check(input)?;
    dispatcher.dispatch(&content)
}
