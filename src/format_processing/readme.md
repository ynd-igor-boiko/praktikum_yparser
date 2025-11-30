
# Format Processing

Модуль содержит логику чтения и записи транзакций для различных форматов файлов:

- `bin_format.rs` — чтение и запись бинарного формата YPBankBin.
- `csv_format.rs` — чтение и запись CSV файлов.
- `txt_format.rs` — чтение и запись текстовых файлов в формате "ключ: значение".
- `file_format.rs` — перечисление `FileFormat` для обозначения типа файла.

## Основные методы

- `read_from_bin`, `write_to_bin` — чтение/запись бинарного формата.
- `read_from_csv`, `write_to_csv` — чтение/запись CSV.
- `read_from_txt`, `write_to_txt` — чтение/запись TXT.
- Унифицированные методы через `Table::read()` и `Table::write()`.

## Использование

```rust
use std::fs::File;
use ypbank_converter::format_processing::file_format::FileFormat;
use ypbank_converter::model::Table;

let mut table = Table::new();
let file = File::open("records_example.csv")?;
table.read(file, FileFormat::Csv)?;

let output = File::create("output.bin")?;
table.write(output, FileFormat::Bin)?;
```
