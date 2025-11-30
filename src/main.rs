use std::env;
use std::error::Error;
use std::fs::File;
use std::str::FromStr;
use ypbank_converter::errors::ParserErrors;
use ypbank_converter::format_processing::file_format::FileFormat;
use ypbank_converter::model::Table;

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let ivalid_command_text = "Expected command: ypbank_converter --input_file <input_file_path> --input_format <input_format> --output_file <output_file_path> --output_format <output_format>";

    if args.len() != 8 {
        return Err(Box::new(ParserErrors::InvalidCommand(
            ivalid_command_text.to_string(),
        )));
    } else {
        let input_path = match args[0].as_str() {
            "--input_file" => Ok(args[1].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let input_format = match args[2].as_str() {
            "--input_format" => Ok(args[3].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let output_path = match args[4].as_str() {
            "--output_file" => Ok(args[5].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let output_format = match args[6].as_str() {
            "--output_format" => Ok(args[7].as_str()),
            _ => Err(Box::new(ParserErrors::InvalidCommand(
                ivalid_command_text.to_string(),
            ))),
        };

        let input_file = File::open(input_path?)?;
        let input_format = FileFormat::from_str(input_format?)?;
        let output_file = File::create(output_path?)?;
        let output_format = FileFormat::from_str(output_format?)?;
        let mut table = Table::new();
        table.read(input_file, input_format)?;
        table.write(output_file, output_format)?;

        println!("File was successfully written at {}", args[5].as_str());
        Ok(())
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1)
    }
}
