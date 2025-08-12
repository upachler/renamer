# Renamer

A Rust command-line tool that copies and renames files based on mappings defined in a Microsoft Excel file.

## Overview

This program reads an Excel file containing two columns:
- **Column 1**: Source file name (relative to the source folder)
- **Column 2**: Target file name (in the target folder)

The program then copies each file from the source folder to the target folder with the new name specified in the Excel file.

## Installation

Make sure you have Rust installed on your system. Then build the program:

```bash
cargo build --release
```

The executable will be available at `target/release/renamer`.

## Usage

```bash
renamer [OPTIONS] <EXCEL_FILE> <SOURCE_FOLDER> <TARGET_FOLDER>
```

### Arguments

- `<EXCEL_FILE>`: Path to the Excel file (.xlsx) containing the file mappings
- `<SOURCE_FOLDER>`: Path to the folder containing the source files
- `<TARGET_FOLDER>`: Path to the folder where files should be copied (created if it doesn't exist)

### Options

- `-s, --source-column <COLUMN>`: Source column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to A
- `-t, --target-column <COLUMN>`: Target column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to B

### Examples

#### Basic Usage (Default Columns A and B)
```bash
# Build the program
cargo build --release

# Run with default columns A (source) and B (target)
./target/release/renamer mappings.xlsx ./source_files ./renamed_files
```

#### Custom Column Selection
```bash
# Use columns C (source) and D (target)
./target/release/renamer -s C -t D mappings.xlsx ./source_files ./renamed_files

# Use multi-letter column designations
./target/release/renamer -s AA -t AB mappings.xlsx ./source_files ./renamed_files

# Mix single and multi-letter columns
./target/release/renamer -s A -t AC mappings.xlsx ./source_files ./renamed_files
```

#### One-time Development Run
```bash
# Using cargo run (slower, rebuilds if needed)
cargo run -- mappings.xlsx ./source_files ./renamed_files
cargo run -- -s C -t D mappings.xlsx ./source_files ./renamed_files
```

## Excel File Format

The Excel file should contain at least two columns with file mappings. By default, the program uses columns A and B, but you can specify different columns using the `-s` and `-t` options.

**Default layout (columns A and B):**
| A: Source File | B: Target File |
|----------------|----------------|
| document1.pdf | report_2024.pdf |
| image.jpg | banner.jpg |
| data/spreadsheet.xlsx | analysis.xlsx |

**Custom layout example (columns C and D):**
| A | B | C: Source File | D: Target File |
|---|---|----------------|----------------|
| ... | ... | document1.pdf | report_2024.pdf |
| ... | ... | image.jpg | banner.jpg |
| ... | ... | data/spreadsheet.xlsx | analysis.xlsx |

**Multi-letter column example (columns AA and AB):**
| A | B | ... | AA: Source File | AB: Target File |
|---|---|-----|-----------------|------------------|
| ... | ... | ... | old_report.pdf | new_report.pdf |
| ... | ... | ... | temp_image.jpg | final_image.jpg |

### Notes:
- The first worksheet in the Excel file will be used
- Empty rows are automatically skipped
- Source file paths are relative to the source folder
- Target file paths can include subdirectories (they will be created automatically)
- Column designations follow Excel conventions: A, B, C, ..., Z, AA, AB, AC, ..., AZ, BA, BB, etc.
- Source and target columns must be different

## Behavior

- If a source file is not found, an error message is printed to stdout and the program continues with the next file
- If the target folder doesn't exist, it will be created automatically
- If target subdirectories are specified in the Excel file, they will be created as needed
- Files are copied (not moved), so the original files remain in the source folder
- Progress is reported for each successful copy operation

## Error Handling

The program will exit with an error if:
- The Excel file doesn't exist or can't be opened
- The source folder doesn't exist
- The Excel file contains no valid mappings
- There are permission issues creating directories or copying files
- Invalid column designations are provided (must contain only letters)
- Source and target columns are the same

Individual file copy errors (like missing source files) are reported but don't stop the program from processing remaining files.

## Dependencies

- `calamine`: For reading Excel files
- `clap`: For command-line argument parsing
- `anyhow`: For error handling