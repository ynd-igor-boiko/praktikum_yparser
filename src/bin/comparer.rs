use std::env;
use std::error::Error;
use std::fs::File;
use std::str::FromStr;
use ypbank_converter::errors::ParserErrors;
use ypbank_converter::format_processing::file_format::FileFormat;
use ypbank_converter::model::Table;

fn run() -> Result<(), Box<dyn Error>> {
    // неплохо, отлично переизобретнный велосипед) в след раз используй готовое решение например clap
    let args: Vec<String> = env::args().skip(1).collect();
    let ivalid_command_text = "Expected command: ypbank_compare --file1 <file_1_path> --format1 <format1> --file2 <file_2_path> --format2 <format2>";

    if args.len() != 8 {
        return Err(Box::new(ParserErrors::InvalidCommand(
            ivalid_command_text.to_string(),
        )));
    } else {
        let path_1 = match args[0].as_str() {
            "--file1" => Ok(args[1].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let format_1 = match args[2].as_str() {
            "--format1" => Ok(args[3].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let path_2 = match args[4].as_str() {
            "--file2" => Ok(args[5].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let format_2 = match args[6].as_str() {
            "--format2" => Ok(args[7].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let file_1 = File::open(path_1?)?;
        let format_1 = FileFormat::from_str(format_1?)?;
        let file_2 = File::open(path_2?)?;
        let format_2 = FileFormat::from_str(format_2?)?;
        let mut table_1 = Table::new();
        let mut table_2 = Table::new();
        table_1.read(file_1, format_1)?;
        table_2.read(file_2, format_2)?;

        let mut eq: bool = true;
        for record in &table_1 {
            eq = Some(record) == table_2.find_transaction(&record.tx_id);
            if !eq {
                // println!("{:#?}", Some(record));
                // println!("{:#?}", table_2.find_transaction(&record.tx_id));
                break;
            }
        }
        if !eq {
            println!(
                "The transaction records in {} and {} are not identical.",
                args[1].as_str(),
                args[5].as_str()
            );
        } else {
            println!(
                "The transaction records in {} and {} are identical.",
                args[1].as_str(),
                args[5].as_str()
            );
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1)
    }
}
