use crate::errors::ParserErrors;
use crate::model::*;
use std::collections::HashMap;
use std::error::Error;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::str::FromStr;

impl Table {
    /// Reads transaction records from a TXT input stream.
    /// `key: value` pairs are expected.
    /// 
    /// The function accumulates all key–value pairs into an internal map,
    /// then converts them into a [`Record`] once a block boundary is reached.
    pub(crate) fn read_from_txt<R: Read>(&mut self, reader: R) -> Result<(), Box<dyn Error>> {
        let mut buf = BufReader::new(reader);

        fn get_field<'a>(
            column_name: &str,
            container: &'a HashMap<String, String>,
        ) -> Result<&'a String, ParserErrors> {
            let value: &String = container
                .get(column_name)
                .ok_or(ParserErrors::MissingKey(column_name.to_string()))?;
            Ok(value)
        }

        let mut container: HashMap<String, String> = HashMap::new();
        let mut line = String::new();
        loop {
            line.clear();
            let bytes = buf.read_line(&mut line)?;

            if !line.starts_with("# Record") && !line.trim().is_empty() {
                if let Some((key, value)) = line.trim().split_once(':') {
                    container.insert(key.trim().to_string(), value.trim().to_string());
                } else {
                    return Err(Box::new(ParserErrors::ParseFormatError(format!(
                        "Line has no key: val structure {line}"
                    ))));
                }
            }
            if line.starts_with("# Record") || line == "\n" || line.is_empty() || bytes == 0 {
                if !container.is_empty() {
                    let tx_type =
                        Operation::from_str((*get_field("TX_TYPE", &container)?).as_str())?;
                    let to_user_id = if tx_type == Operation::Withdrawal {
                        0
                    } else {
                        get_field("TO_USER_ID", &container)?.parse()?
                    };
                    let from_user_id = if tx_type == Operation::Deposit {
                        0
                    } else {
                        get_field("FROM_USER_ID", &container)?.parse()?
                    };

                    let record = Record {
                        tx_id: (*get_field("TX_ID", &container)?).parse()?,
                        tx_type,
                        from_user_id: from_user_id,
                        to_user_id: to_user_id,
                        amount: get_field("AMOUNT", &container)?.parse()?,
                        timestamp: get_field("TIMESTAMP", &container)?.parse()?,
                        status: Status::from_str(get_field("STATUS", &container)?)?,
                        description: get_field("DESCRIPTION", &container)?
                            .trim_matches('"')
                            .to_string(),
                    };
                    self.add_record(record);
                    container.clear();
                }
                if bytes == 0 {
                    break;
                } else {
                    continue;
                };
            }
        }

        Ok(())
    }

    /// Writes the table's records into a human-readable TXT format.
    ///
    /// Each record is written as a separate block preceded by
    /// `# Record N (tx_type)`, followed by `key: value` fields.
    /// String descriptions are automatically wrapped in quotes.
    pub(crate) fn write_to_txt<W: Write>(
        &self,
        mut writer: W,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut writer = BufWriter::new(&mut writer);
        if self.is_empty() {
            return Err(Box::new(ParserErrors::EmptyTable));
        }
        for (number, record) in self.iter().enumerate() {
            let tx_type = record.tx_type.as_str().to_string();
            write!(
                writer,
                "# Record {} ({})\nTX_ID: {}\nTX_TYPE: {}\nFROM_USER_ID: {}\nTO_USER_ID: {}\nAMOUNT: {}\nTIMESTAMP: {}\nSTATUS: {}\nDESCRIPTION: \"{}\"\n\n",
                number + 1,
                tx_type,
                record.tx_id.to_string(),
                tx_type,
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
    fn test_table_read_from_txt_method() -> Result<(), Box<dyn Error>> {
        let txt = r#"# Record 1000 (DEPOSIT)
AMOUNT: 100000
FROM_USER_ID: 0
TO_USER_ID: 3314635390654657431
TX_TYPE: DEPOSIT
DESCRIPTION: "Record number 1000"
TX_ID: 1000000000000999
STATUS: FAILURE
TIMESTAMP: 1633096800000
"#;

        let cursor = Cursor::new(txt);

        let mut table = Table::new();
        table.read_from_txt(cursor)?;

        let amount = table.get_record(0).expect("No data in the table").amount;
        assert_eq!(table.len(), 1);
        assert_eq!(amount, 100000);
        Ok(())
    }

    #[test]
    fn test_table_write_to_txt_method() -> Result<(), Box<dyn Error>> {
        let record = create_record();
        let mut table = Table::new();
        table.add_record(record);

        let buffer = Vec::new();
        let mut cursor = Cursor::new(buffer);

        table.write_to_txt(&mut cursor)?;

        cursor.set_position(0);

        let mut output = String::new();
        cursor.read_to_string(&mut output)?;
        let expected = r#"# Record 1 (TRANSFER)
TX_ID: 123
TX_TYPE: TRANSFER
FROM_USER_ID: 1
TO_USER_ID: 2
AMOUNT: 100
TIMESTAMP: 123456789
STATUS: SUCCESS
DESCRIPTION: "Record number 1"

"#;
        assert_eq!(output, expected);
        Ok(())
    }
}
