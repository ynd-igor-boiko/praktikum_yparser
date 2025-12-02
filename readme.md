# Ypbank Converter

YPBank Converter — это Rust-библиотека и утилиты для работы с транзакционными файлами в различных форматах: CSV, TXT и бинарный формат.

Проект позволяет:

- Чтение и запись транзакционных файлов в разные форматы.  
- Сравнение данных между разными форматами.  
- Манипуляцию и поиск транзакций в памяти через структуры `Table` и `Record`.

## Структура проекта 🔥
```
src/
├─ bin/ # Бинарные утилиты
│ └─ comparer.rs # Утилита для сравнения двух файлов на соответствие данных внутри
├─ format_processing/ # Логика работы с разными форматами файлов
│ ├─ bin_format.rs
│ ├─ txt_format.rs
│ ├─ csv_format.rs
│ └─ file_format.rs
├─ errors.rs # Определение ParserErrors
├─ lib.rs # Основная библиотека проекта
├─ main.rs # Бинарник для конвертации между форматами
├─ model.rs # Структуры Record, Table и связанные enums
├─ parser_io.rs # Диспетчер методов read/write
└─ test_utils.rs # Вспомогательные функции для тестов
```

## Основные возможности

- `Table` — структура для хранения и поиска транзакций.  
- `Record` — структура одной транзакции.  
- `Operation` и `Status` — enums для типа транзакции и статуса.  
- Чтение/запись в форматы: CSV, TXT, BIN через методы `read()` и `write()`.  

## Использование

Пример чтения файла:

```rust
use std::fs::File;
use ypbank_converter::format_processing::file_format::FileFormat;
use ypbank_converter::model::Table;

let mut table = Table::new();
let file = File::open("records_example.bin")?;
table.read(file, FileFormat::Bin)?;
```

Пример записи:

```rust
use std::fs::File;
use ypbank_converter::format_processing::file_format::FileFormat;
use ypbank_converter::model::Table;

let output = File::create("records_example.csv")?;
table.write(output, FileFormat::Csv)?;
```

## Использование утилиты для конвертации между форматами
```bash
ypbank_converter \
--input_file <input_file_path> \
--input_format <bin|csv|txt> \
--output_file <output_file_path> \
--output_format <bin|csv|txt>
```