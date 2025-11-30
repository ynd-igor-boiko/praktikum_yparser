use crate::errors::ParserErrors;
use std::fmt::{self, Display};
use std::str::FromStr;


/// Represents supported input/output file formats for the converter.
///
/// `FileFormat` is used to determine how transaction tables should be
/// parsed and serialized. Each variant corresponds to one of the
/// supported data formats: CSV, plain text (TXT), or a custom binary
/// format (BIN).
#[derive(Debug, PartialEq)]
pub enum FileFormat {
    Csv,
    Bin,
    Txt,
}

/// Parses a `FileFormat` from a string.
///
/// The comparison is case–insensitive and ignores surrounding whitespace.
/// Accepts one of the following values:
/// - `"csv"`
/// - `"txt"`
/// - `"bin"`
impl FromStr for FileFormat {
    type Err = ParserErrors;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "csv" => Ok(FileFormat::Csv),
            "txt" => Ok(FileFormat::Txt),
            "bin" => Ok(FileFormat::Bin),
            _ => Err(ParserErrors::InvalidFileFormat(s.to_string())),
        }
    }
}

/// Formats the file type into a descriptive human-readable message.
impl Display for FileFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileFormat::Csv => write!(f, "You're working with CSV file"),
            FileFormat::Bin => write!(f, "You're working with BIN file"),
            FileFormat::Txt => write!(f, "You're working with TXT file"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fileformat_from_str_method() -> Result<(), ParserErrors> {
        assert_eq!(FileFormat::from_str("csv")?, FileFormat::Csv);
        assert_eq!(FileFormat::from_str("bin")?, FileFormat::Bin);
        assert_eq!(FileFormat::from_str("txt")?, FileFormat::Txt);
        Ok(())
    }
}
