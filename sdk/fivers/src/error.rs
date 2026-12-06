//! The error type of the SDK.

use std::fmt;

/// Result alias used throughout the SDK.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong when a script talks to the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The native raised an error (`ERR_NATIVE`). The text is the host message,
    /// `native <hash>: <text>`.
    Native(String),
    /// The host refused the call with another status code.
    Abi { code: i32, message: String },
    /// A value could not be encoded as MessagePack.
    Encode(String),
    /// A value could not be decoded from MessagePack.
    Decode(String),
    /// A function reference call failed.
    Ref(String),
    /// An export lookup or call failed. The text has the same shape as the
    /// Lua runtime's error.
    Export(String),
}

impl Error {
    /// Builds the error for a non-zero status, reading the message from the
    /// return buffer.
    pub(crate) fn from_status(code: i32) -> Self {
        let message = crate::native::read_error();

        if code == fivers_sys::ERR_NATIVE {
            Error::Native(message)
        } else {
            Error::Abi { code, message }
        }
    }

    /// Name of the status code, for messages.
    fn code_name(code: i32) -> &'static str {
        match code {
            fivers_sys::ERR_NATIVE => "ERR_NATIVE",
            fivers_sys::ERR_BOUNDS => "ERR_BOUNDS",
            fivers_sys::ERR_ARGS => "ERR_ARGS",
            fivers_sys::ERR_TYPE => "ERR_TYPE",
            fivers_sys::ERR_STATE => "ERR_STATE",
            fivers_sys::ERR_REF => "ERR_REF",
            fivers_sys::ERR_WOULD_BLOCK => "ERR_WOULD_BLOCK",
            _ => "unknown status",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Native(message) => f.write_str(message),
            Error::Abi { code, message } if message.is_empty() => {
                write!(f, "{} ({code})", Error::code_name(*code))
            }
            Error::Abi { code, message } => {
                write!(f, "{} ({code}): {message}", Error::code_name(*code))
            }
            Error::Encode(message) => write!(f, "cannot encode value: {message}"),
            Error::Decode(message) => write!(f, "cannot decode value: {message}"),
            Error::Ref(message) => write!(f, "function reference: {message}"),
            Error::Export(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

impl From<rmp_serde::encode::Error> for Error {
    fn from(e: rmp_serde::encode::Error) -> Self {
        Error::Encode(e.to_string())
    }
}

impl From<rmp_serde::decode::Error> for Error {
    fn from(e: rmp_serde::decode::Error) -> Self {
        Error::Decode(e.to_string())
    }
}

impl From<rmpv::ext::Error> for Error {
    fn from(e: rmpv::ext::Error) -> Self {
        Error::Decode(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        assert_eq!(
            Error::Native("native 0x1: boom".into()).to_string(),
            "native 0x1: boom"
        );
        assert_eq!(
            Error::Abi {
                code: fivers_sys::ERR_STATE,
                message: String::new()
            }
            .to_string(),
            "ERR_STATE (-5)"
        );
        assert_eq!(
            Error::Abi {
                code: fivers_sys::ERR_ARGS,
                message: "too many".into()
            }
            .to_string(),
            "ERR_ARGS (-3): too many"
        );
        assert_eq!(
            Error::Ref("the call failed".into()).to_string(),
            "function reference: the call failed"
        );
    }
}
