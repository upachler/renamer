# Renamer

A Rust command-line tool that copies and renames files based on mappings defined in a Microsoft Excel file. Features both traditional CLI and modern Terminal User Interface (TUI) modes with native file and folder selection dialogs.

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

The program can run in two modes: **Command Line Interface (CLI)** mode or **Terminal User Interface (TUI)** mode.

### Command Line Interface (CLI) Mode

```bash
renamer [OPTIONS] <EXCEL_FILE> <SOURCE_FOLDER> <TARGET_FOLDER>
```

#### Arguments

- `<EXCEL_FILE>`: Path to the Excel file (.xlsx) containing the file mappings
- `<SOURCE_FOLDER>`: Path to the folder containing the source files
- `<TARGET_FOLDER>`: Path to the folder where files should be copied (created if it doesn't exist)

#### Options

- `-s, --source-column <COLUMN>`: Source column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to A
- `-t, --target-column <COLUMN>`: Target column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to B

### Terminal User Interface (TUI) Mode

```bash
renamer --ui [OPTIONS] [EXCEL_FILE] [SOURCE_FOLDER] [TARGET_FOLDER]
```

When using the `--ui` flag, the program launches with a terminal-based user interface. All other arguments become optional and can be pre-filled by providing them on the command line, or entered interactively in the TUI.

#### TUI Features

- **Native File/Folder Selection**: Cross-platform dialogs for all path fields
  - **Excel File Field**: File browser with .xlsx/.xls filtering
  - **Source Folder Field**: Folder browser for source directory selection
  - **Target Folder Field**: Folder browser for target directory selection
  - **Auto-path completion**: Full absolute paths filled automatically
  - **Error-free selection**: No typos in file paths

- **Smart Field Types**: Different behaviors for different field types
  - **Path Fields** (cyan highlight): Enter to browse, Backspace to clear, no typing
  - **Column Fields** (yellow highlight): Type to edit, Backspace to delete characters
  - **Action Buttons** (green/red): Enter to execute, arrow keys to navigate

- **Interactive Interface Elements**:
  - **Real-time Navigation**: ↑/↓ arrow keys between all fields and buttons
  - **Launch Button**: Execute file renaming with progress feedback
  - **Quit Button**: Safe exit with confirmation
  - **Live Output Window**: Scrollable results display with process status
  - **Context-sensitive Help**: Instructions update based on selected field

- **Advanced Keyboard Controls**:
  - `Enter`: Browse files/folders OR execute buttons OR close output
  - `Backspace`: Clear path fields OR delete text in column fields  
  - `Esc`: Exit program OR close output window
  - `↑/↓`: Navigate fields/buttons OR scroll output content
  - `q`: Instant quit from main interface
  - `Typing`: Works only in column designation fields

### Examples

#### CLI Mode Examples

**Basic Usage (Default Columns A and B)**
```bash
# Build the program
cargo build --release

# Run with default columns A (source) and B (target)
./target/release/renamer mappings.xlsx ./source_files ./renamed_files
```

**Custom Column Selection**
```bash
# Use columns C (source) and D (target)
./target/release/renamer -s C -t D mappings.xlsx ./source_files ./renamed_files

# Use multi-letter column designations
./target/release/renamer -s AA -t AB mappings.xlsx ./source_files ./renamed_files

# Mix single and multi-letter columns
./target/release/renamer -s A -t AC mappings.xlsx ./source_files ./renamed_files
```

**One-time Development Run**
```bash
# Using cargo run (slower, rebuilds if needed)
cargo run -- mappings.xlsx ./source_files ./renamed_files
cargo run -- -s C -t D mappings.xlsx ./source_files ./renamed_files
```

#### TUI Mode Examples

**Launch TUI with Empty Fields**
```bash
# Launch interactive TUI
./target/release/renamer --ui
```

**Launch TUI with Pre-filled Values**
```bash
# Launch TUI with pre-filled file paths
./target/release/renamer --ui mappings.xlsx ./source_files ./renamed_files

# Launch TUI with custom columns and pre-filled paths
./target/release/renamer --ui -s C -t D mappings.xlsx ./source_files ./renamed_files

# Using cargo run for development
cargo run -- --ui mappings.xlsx ./source_files ./renamed_files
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

## Technical Features

### Core Functionality
- **Excel Integration**: Reads .xlsx and .xls files using the `calamine` crate
- **File Operations**: Safe copying with directory creation and error handling
- **Column Flexibility**: Support for single (A-Z) and multi-letter (AA, AB, etc.) Excel columns
- **Path Handling**: Cross-platform path resolution and validation
- **Error Recovery**: Detailed error reporting with graceful failure handling

### User Interface Modes
- **CLI Mode**: Traditional command-line interface for automation and scripting
- **TUI Mode**: Modern terminal interface with native OS integration
- **Hybrid Support**: Can mix CLI arguments with TUI interaction

### Cross-Platform Support
- **Windows**: File Explorer and UNC path integration
- **macOS**: Finder integration with full system dialog support  
- **Linux**: GTK/KDE dialog support with desktop environment detection

## Dependencies

- `calamine`: For reading Excel files (.xlsx/.xls)
- `clap`: For command-line argument parsing and help generation
- `anyhow`: For comprehensive error handling and context
- `ratatui`: For terminal user interface rendering and layout
- `crossterm`: For cross-platform terminal manipulation and events
- `rfd`: For native file and folder selection dialogs