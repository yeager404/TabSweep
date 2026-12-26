use std::env;
use std::process::ExitCode;

use tabsweep::desktop::xdg::XdgOpener;
use tabsweep::error::TabSweepError;
use tabsweep::handoff::dispatcher::Dispatcher;
use tabsweep::handoff::{checker};


fn main() -> ExitCode {
    let Some(input) = env::args().nth(1) else {
        eprintln!("Usage: tabsweep <link or PDF path>");
        return ExitCode::FAILURE;
    };

    let dispatcher = Dispatcher::new(Box::new(XdgOpener));

    match open_once(&input, &dispatcher) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tabsweep: {error}");
            ExitCode::FAILURE
        }
    }
}

fn open_once(input:&str, dispatcher: &Dispatcher) -> Result<(), TabSweepError> {
    let content = checker::check(input)?;
    dispatcher.dispatch(&content)
}
