use crate::errors::ParserErrors;
use crate::model::*;
use std::error::Error;
use std::io::{self, Read, Write};

impl Table {

    /// Reads transaction records from a binary-encoded stream.
    /// 
    /// The method continuously reads records until EOF is reached.
    /// For each record, a `Record` struct is reconstructed and appended to the table.
    pub(crate) fn read_from_bin<R: Read>(&mut self, mut reader: R) -> Result<(), Box<dyn Error>> {
        fn read_u8<R: Read>(r: &mut R) -> io::Result<u8> {
            let mut buf = [0; 1];
            r.read_exact(&mut buf)?;
            Ok(buf[0])
        }

        fn read_u32_be<R: Read>(r: &mut R) -> io::Result<u32> {
            let mut buf = [0; 4];
            r.read_exact(&mut buf)?;
            Ok(u32::from_be_bytes(buf))
        }

        fn read_u64_be<R: Read>(r: &mut R) -> io::Result<u64> {
            let mut buf = [0; 8];
            r.read_exact(&mut buf)?;
            Ok(u64::from_be_bytes(buf))
        }

        fn read_i64_be<R: Read>(r: &mut R) -> io::Result<i64> {
            let mut buf = [0; 8];
            r.read_exact(&mut buf)?;
            Ok(i64::from_be_bytes(buf))
        }

        loop {
            let magic = match read_u32_be(&mut reader) {
                Ok(value) => value,
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e.into()),
            };


            if magic != MAGIC {
                eprintln!("Invalid MAGIC in your bin File. Expeted: {}. Got: {}", MAGIC, magic);
                break;
            }

            let body_size = read_u32_be(&mut reader)?;
            let mut body = vec![0u8; body_size as usize];
            reader.read_exact(&mut body)?;

            let mut c = io::Cursor::new(body);

            let tx_id = read_u64_be(&mut c)?;
            let tx_type_u8 = read_u8(&mut c)?;
            let tx_type = Operation::from_u8(tx_type_u8)?;

            let from_user_id = if tx_type == Operation::Deposit {
                read_u64_be(&mut c)?;
                0
            } else {
                read_u64_be(&mut c)?
            };

            let to_user_id = if tx_type == Operation::Withdrawal {
                read_u64_be(&mut c)?;
                0
            } else {
                read_u64_be(&mut c)?
            };
            let amount = read_i64_be(&mut c)?;
            let timestamp = read_u64_be(&mut c)?;

            let status_u8 = read_u8(&mut c)?;
            let status = Status::from_u8(status_u8)?;

            let desc_len = read_u32_be(&mut c)? as usize;

            let description = {
                if desc_len > 0 {
                    let mut buf = vec![0u8; desc_len];
                    c.read_exact(&mut buf)?;
                    String::from_utf8(buf)?.trim_matches('"').to_string()
                } else {
                    String::new()
                }
            };

            self.add_record(Record {
                tx_id,
                tx_type,
                from_user_id,
                to_user_id,
                amount,
                timestamp,
                status,
                description,
            });
        }

        Ok(())
    }

    /// Serializes all records in the table into the binary format understood by `read_from_bin`.
    pub(crate) fn write_to_bin<W: Write>(&self, mut writer: W) -> Result<(), Box<dyn Error>> {
        if self.is_empty() {
            return Err(Box::new(ParserErrors::EmptyTable));
        }
        fn write_u8<W: Write>(w: &mut W, v: u8) -> io::Result<()> {
            w.write_all(&[v])
        }

        fn write_u32_be<W: Write>(w: &mut W, v: u32) -> io::Result<()> {
            w.write_all(&v.to_be_bytes())
        }

        fn write_u64_be<W: Write>(w: &mut W, v: u64) -> io::Result<()> {
            w.write_all(&v.to_be_bytes())
        }

        fn write_i64_be<W: Write>(w: &mut W, v: i64) -> io::Result<()> {
            w.write_all(&v.to_be_bytes())
        }

        for record in self {
            write_u32_be(&mut writer, MAGIC)?;

            let desc_bytes = record.description.as_bytes();
            let record_size = 8 + 1 + 8 + 8 + 8 + 8 + 1 + 4 + desc_bytes.len();
            write_u32_be(&mut writer, record_size as u32)?;
            write_u64_be(&mut writer, record.tx_id)?;
            write_u8(&mut writer, record.tx_type.to_u8())?;
            write_u64_be(&mut writer, record.from_user_id)?;
            write_u64_be(&mut writer, record.to_user_id)?;
            write_i64_be(&mut writer, record.amount)?;
            write_u64_be(&mut writer, record.timestamp)?;
            write_u8(&mut writer, record.status.to_u8())?;
            write_u32_be(&mut writer, desc_bytes.len() as u32)?;
            writer.write_all(desc_bytes)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::create_record;
    use std::io::Cursor;

    #[test]
    fn test_write_and_read_bin_methods() {
        let record = create_record();
        let mut buffer = Vec::new();

        let mut table = Table::new();
        table.add_record(record.clone());
        table.write_to_bin(&mut buffer).expect("write failed");

        let mut table = Table::new();
        let mut cursor = Cursor::new(buffer);
        table.read_from_bin(&mut cursor).expect("read failed");

        assert_eq!(table.get_record(0), Some(&record));
    }
}
