use crate::errors::ParserErrors;
use crate::model::*;
use std::collections::HashMap;
use std::error::Error;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::str::FromStr;

impl Table {

    /// Reads transaction records from a CSV input stream.
    ///
    /// The function parses the header row to determine column positions,
    /// then reads each subsequent line, converts fields into a [`Record`],
    /// and inserts them into the table.
    ///
    /// The CSV must contain the columns:
    /// `TX_ID, TX_TYPE, FROM_USER_ID, TO_USER_ID, AMOUNT, TIMESTAMP, STATUS, DESCRIPTION`.
    pub(crate) fn read_from_csv<R: Read>(&mut self, reader: R) -> Result<(), Box<dyn Error>> {
        fn get_field<'a>(
            column_name: &str,
            row: &Vec<&'a str>,
            columns: &HashMap<&str, usize>,
        ) -> Result<&'a str, ParserErrors> {
            let idx = *columns
                .get(column_name)
                .ok_or(ParserErrors::MissingKey(column_name.into()))?;
            Ok(row[idx].trim())
        }

        let mut buf = BufReader::new(reader);
        let mut first_line = String::new();
        buf.read_line(&mut first_line)?;

        let columns: HashMap<&str, usize> = first_line
            .split(',')
            .enumerate()
            .map(|(k, v)| (v.trim(), k))
            .collect();

        let mut line = String::new();
        loop {
            line.clear();
            let bytes = buf.read_line(&mut line)?;
            if bytes == 0 {
                break;
            }

            let splitted_string: Vec<&str> = line.trim().split(',').collect();
            let tx_type = Operation::from_str(get_field("TX_TYPE", &splitted_string, &columns)?)?;

            let to_user_id = if tx_type == Operation::Withdrawal {
                0
            } else {
                get_field("TO_USER_ID", &splitted_string, &columns)?.parse()?
            };
            let from_user_id = if tx_type == Operation::Deposit {
                0
            } else {
                get_field("FROM_USER_ID", &splitted_string, &columns)?.parse()?
            };

            let record = Record {
                tx_id: get_field("TX_ID", &splitted_string, &columns)?.parse()?,
                tx_type,
                from_user_id: from_user_id,
                to_user_id: to_user_id,
                amount: get_field("AMOUNT", &splitted_string, &columns)?.parse()?,
                timestamp: get_field("TIMESTAMP", &splitted_string, &columns)?.parse()?,
                status: Status::from_str(get_field("STATUS", &splitted_string, &columns)?)?,
                description: get_field("DESCRIPTION", &splitted_string, &columns)?
                    .trim_matches('"')
                    .to_string(),
            };
            self.add_record(record);
        }
        Ok(())
    }

    /// Writes the table's records into a CSV output stream.
    ///
    /// The output contains a header row followed by one row per [`Record`],
    /// written in insertion order. Strings in `description` are automatically
    /// wrapped in quotes.
    pub(crate) fn write_to_csv<W: Write>(
        &self,
        mut writer: W,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut writer = BufWriter::new(&mut writer);
        if self.is_empty() {
            return Err(Box::new(ParserErrors::EmptyTable));
        }
        write!(
            writer,
            "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n"
        )?;
        for record in self {
            write!(
                writer,
                "{},{},{},{},{},{},{},\"{}\"\n",
                record.tx_id.to_string(),
                record.tx_type.as_str().to_string(),
                record.from_user_id.to_string(),
                record.to_user_id.to_string(),
                record.amount.to_string(),
                record.timestamp.to_string(),
                record.status.as_str().to_string(),
                record.description.to_string()
            )?;
        }
        writer.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::create_record;
    use std::io::Cursor;

    #[test]
    fn test_table_read_from_csv_method() -> Result<(), Box<dyn std::error::Error>> {
        let csv = r#"TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION
1000000000000000,DEPOSIT,0,9223372036854775807,100,1633036860000,FAILURE,"\"Record number 1"\"#;

        let cursor = Cursor::new(csv);

        let mut table = Table::new();
        table.read_from_csv(cursor)?;

        let amount = table.get_record(0).expect("No data in the table").amount;
        assert_eq!(table.len(), 1);
        assert_eq!(amount, 100);
        Ok(())
    }

    #[test]
    fn test_table_write_to_csv_method() -> Result<(), Box<dyn std::error::Error>> {
        let record = create_record();
        let mut table = Table::new();
        table.add_record(record);

        let buffer = Vec::new();
        let mut cursor = Cursor::new(buffer);

        table.write_to_csv(&mut cursor)?;

        cursor.set_position(0);

        let mut output = String::new();
        cursor.read_to_string(&mut output)?;
        let expected = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n123,TRANSFER,1,2,100,123456789,SUCCESS,\"Record number 1\"\n";
        assert_eq!(output, expected);
        Ok(())
    }
}
