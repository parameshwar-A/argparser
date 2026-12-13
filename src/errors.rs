use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum ArgParserError {
    InvalidFlagError(String),
    InvalidValueError(String),
}

impl fmt::Display for ArgParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArgParserError::InvalidValueError(err) => write!(f, "INVALID VALUE ERROR: {}", err),
            ArgParserError::InvalidFlagError(err) => write!(f, "INVALID FLAG ERROR: {}", err),
        }
    }
}

impl Error for ArgParserError {}
