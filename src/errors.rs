use std::fmt;

/// Represents errors that can occur during parsing, validation, or processing
/// of transaction records in different file formats (CSV, TXT, BIN).
#[derive(Debug/* thiserror::Error */)]
pub enum ParserErrors {
    /// Raised when the provided file format string is invalid.
    /// Example: parsing `"xml"` when only `"csv"`, `"txt"`, or `"bin"` are supported.
    InvalidFileFormat(String),
    /// Raised when a record in `"txt"` file cannot be parsed according to the expected key: value format.
    /// Contains a message describing the parsing failure.
    ParseFormatError(String),
    /// Raised when a required key is missing in HashMap while parsing `"txt"` or `"csv"`.
    MissingKey(String),
    /// Raised when a provided operation type is invalid.
    /// Expected values: Deposit, Transfer, Withdrawal.
    InvalidOperation(String),
    /// Raised when a provided status value is invalid.
    /// Expected values: Success, Failure, Pending.
    InvalidStatus(String),
    /// Raised when a command or argument is invalid (e.g., CLI parsing errors).
    InvalidCommand(String),
    /// Raised when attempting to write an empty table.
    EmptyTable,
}

/// Provides human-readable descriptions of parser errors.
/// Each variant maps to a descriptive error message.
impl fmt::Display for ParserErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParserErrors::InvalidFileFormat(e) => write!(f, "Invalid file format: {e}"),
            ParserErrors::ParseFormatError(e) => write!(f, "Invalid format: {e}"),
            ParserErrors::MissingKey(e) => write!(f, "No such field in file: {e}"),
            ParserErrors::InvalidCommand(e) => write!(f, "{e}"),
            ParserErrors::InvalidOperation(e) => write!(
                f,
                "Invalid operation type: {e}. Expected: Deposit, Transaction, Withdrawal."
            ),
            ParserErrors::InvalidStatus(e) => write!(
                f,
                "Invalid status: {e}. Expected: Success, Failure, Pending."
            ),
            ParserErrors::EmptyTable => write!(f, "There is nothing to write"),
        }
    }
}

/// Marks `ParserErrors` as compatible with the standard error trait,
/// allowing it to be used in `Result<T, Box<dyn Error>>` and propagated with `?`.
impl std::error::Error for ParserErrors {}
