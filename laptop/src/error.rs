use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitStatus;

// everything that can go wrong in tabsweep

#[derive(Debug)]
pub enum TabSweepError {
    /// The text looked like a link but could not be read as one.
    InvalidLink(url::ParseError),

    /// A real link, but not http or https.
    UnsupportedScheme(String),

    /// The file does not exist, or we are not allowed to reach it.
    FileUnavailable { path: PathBuf, source: io::Error },

    /// The path exists but is not a PDF file.
    NotAPdf(PathBuf),

    /// The program that opens things could not be started.
    OpenerNotStarted(io::Error),

    /// The program that opens things ran, but reported a failure.
    OpenFailed(ExitStatus),

    /// The message is not in the format established
    InvalidMessage(String),

    /// The message uses a different version of the format
    UnsupportedVersion(u64),

    /// The message folds a kind of content for which no handler exists yet
    UnsupportedType,

    /// The settings file exists but could not be used.
    BadSettings { path: PathBuf, reason: String},

    /// The receiver could not listen on this address/
    CannotListen {
        address: SocketAddr,
        source: io::Error
    },

    /// A handler crashed instead of returning an error
    HandlerCrashed,
}

impl fmt::Display for TabSweepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLink(reason) => write!(f, "that link is not valid: {reason}"),

            Self::UnsupportedScheme(scheme) => {
                write!(f, "only http and https links are allowed, not {scheme}")
            }

            Self::FileUnavailable { path, source } => {
                write!(f, "cannot reach {}: {source}", path.display())
            }

            Self::NotAPdf(path) => write!(f, "{} is not a PDF file", path.display()),

            Self::OpenerNotStarted(reason) => write!(f, "could not start xdg-open: {reason}"),

            Self::OpenFailed(status) => write!(f, "xdg-open failed ({status})"),

            Self::InvalidMessage(reason) => write!(f, "cannot read this message: {reason}"),

            Self::UnsupportedVersion(version) => write!(f, "message version {version} is not supported"),

            Self::UnsupportedType => write!(f, "this type of content is not supported yet"),

            Self::BadSettings { path, reason } => {write!(f, "cannot use {}: {reason}", path.display())}

            Self::CannotListen { address, source } => {
                write!(f, "cannot listen on {address}: {source}")
            }

            Self::HandlerCrashed => write!(f, "something went wrong inside TabSweep"),
        }
    }
}

impl std::error::Error for TabSweepError {}

impl From<url::ParseError> for TabSweepError {
    fn from(reason: url::ParseError) -> Self {
        Self::InvalidLink(reason)
    }
}
