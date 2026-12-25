mod desktop;
mod error;
mod handoff;

use std::env;
use std::process::ExitCode;

use desktop::opener::Opener;
use desktop::xdg::XdgOpener;

use error::TabSweepError;

use handoff::checker;
use handoff::content::Content;


fn main() -> ExitCode {
    let Some(input) = env::args().nth(1) else {
        eprintln!("Usage: tabsweep <link or PDF path>");
        return ExitCode::FAILURE;
    };

    match run(&input, &XdgOpener) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tabsweep: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Checks the input, then hands it to whichever opener it was given.
fn run(input: &str, opener: &dyn Opener) -> Result<(), TabSweepError> {
    let content = checker::check(input)?;
    match &content {
        Content::Link(url) => opener.open(url.as_str().as_ref()),
        Content::Pdf(path) => opener.open(path.as_os_str()),
    }
}
