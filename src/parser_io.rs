use crate::format_processing::file_format::FileFormat;
use crate::model::Table;
use std::error::Error;
use std::io::{Read, Write};

impl Table {
    /// Reads transaction records from a given input stream in the specified format.
    ///
    /// This method delegates the actual parsing to the corresponding format-specific method:
    /// - `FileFormat::Bin` → `read_from_bin`
    /// - `FileFormat::Csv` → `read_from_csv`
    /// - `FileFormat::Txt` → `read_from_txt`
    pub fn read<R: Read>(&mut self, reader: R, f: FileFormat) -> Result<(), Box<dyn Error>> {
        match f {
            FileFormat::Bin => self.read_from_bin(reader)?,
            FileFormat::Csv => self.read_from_csv(reader)?,
            FileFormat::Txt => self.read_from_txt(reader)?,
        }
        Ok(())
    }

    /// Writes all transaction records to a given output stream in the specified format.
    ///
    /// This method delegates the actual serialization to the corresponding format-specific method:
    /// - `FileFormat::Bin` → `write_to_bin`
    /// - `FileFormat::Csv` → `write_to_csv`
    /// - `FileFormat::Txt` → `write_to_txt`
    pub fn write<W: Write>(&self, writer: W, f: FileFormat) -> Result<(), Box<dyn Error>> {
        match f {
            FileFormat::Bin => self.write_to_bin(writer)?,
            FileFormat::Csv => self.write_to_csv(writer)?,
            FileFormat::Txt => self.write_to_txt(writer)?,
        }
        Ok(())
    }
}
