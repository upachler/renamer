# Renamer - Usage Summary

This document provides a comprehensive guide to using the Renamer tool for copying and renaming files based on Excel mappings.

## Quick Start

### CLI Mode (Traditional Command Line)
```bash
# Build the program
cargo build --release

# Basic usage with default columns A (source) and B (target)
./target/release/renamer mappings.xlsx ./source_files ./target_files

# Custom columns
./target/release/renamer -s C -t D mappings.xlsx ./source_files ./target_files
```

### TUI Mode (Terminal User Interface)
```bash
# Launch interactive interface
./target/release/renamer --ui

# Launch with pre-filled values
./target/release/renamer --ui mappings.xlsx ./source_files ./target_files
```

## Excel File Setup

Create an Excel file (.xlsx) with your file mappings:

| A (Source) | B (Target) |
|------------|------------|
| old_report.pdf | quarterly_report_2024.pdf |
| temp_image.jpg | company_logo.jpg |
| data/raw_data.xlsx | processed/analysis_results.xlsx |

### Column Designations
- **Single letters**: A, B, C, ..., Z (columns 1-26)
- **Multi-letters**: AA, AB, AC, ..., AZ, BA, BB, etc. (columns 27+)
- **Case insensitive**: Both 'A' and 'a' are valid

## Command Line Interface (CLI) Reference

### Syntax
```
renamer [OPTIONS] <EXCEL_FILE> <SOURCE_FOLDER> <TARGET_FOLDER>
```

### Required Arguments
- `EXCEL_FILE`: Path to Excel file with mappings
- `SOURCE_FOLDER`: Directory containing source files
- `TARGET_FOLDER`: Directory where renamed files will be copied

### Options
- `-s, --source-column <COLUMN>`: Source column (default: A)
- `-t, --target-column <COLUMN>`: Target column (default: B)
- `--ui`: Launch Terminal User Interface
- `-h, --help`: Show help information

### Examples
```bash
# Default behavior (columns A and B)
renamer mappings.xlsx ./docs ./renamed_docs

# Custom columns with multi-letter designations
renamer -s AA -t AB mappings.xlsx ./photos ./gallery

# Using relative paths
renamer -s C -t D ../data/mapping.xlsx ./input ../output

# Development mode
cargo run -- -s B -t C data.xlsx ./src ./dest
```

## Terminal User Interface (TUI) Reference

### Launching TUI
```bash
# Empty interface - fill in all fields manually
renamer --ui

# Pre-filled interface - modify as needed
renamer --ui mappings.xlsx ./source ./target -s C -t D
```

### TUI Navigation
- **↑/↓ Arrow Keys**: Navigate between fields and buttons
- **Enter**: Select button or close output window
- **Esc**: Exit program or close output window
- **Backspace**: Delete characters in input fields
- **q**: Quick quit from main screen
- **Type**: Add characters to column input fields (Source/Target Column only)

### TUI Interface Elements
1. **Excel File Field**: Interactive file selector - press Enter to browse for Excel files
2. **Source Folder Field**: Interactive folder selector - press Enter to browse for source directory
3. **Target Folder Field**: Interactive folder selector - press Enter to browse for target directory
4. **Source Column Field**: Text input field for Excel column designation
5. **Target Column Field**: Text input field for Excel column designation
6. **Launch Button**: Start the renaming process
7. **Quit Button**: Exit the application

### TUI Workflow
1. Navigate to fields using arrow keys
2. For file/folder fields: Press Enter to open browser, or Backspace to clear
   - **Excel File**: Opens file browser with .xlsx/.xls filter
   - **Source Folder**: Opens folder browser to select source directory
   - **Target Folder**: Opens folder browser to select target directory
3. For column fields: Type to edit values, Backspace to delete characters
4. Navigate to "Launch" button and press Enter
5. View progress in output window
6. Press Enter or Esc to close output window
7. Use "Quit" button or press Esc to exit

## File Processing Behavior

### What the Program Does
1. Reads the Excel file and extracts mappings from specified columns
2. Validates that source and target columns are different
3. Creates target directory if it doesn't exist
4. For each mapping:
   - Checks if source file exists
   - Creates target subdirectories as needed
   - Copies file with new name
   - Reports success or failure

### File Path Handling
- **Source paths**: Relative to source folder
- **Target paths**: Can include subdirectories (auto-created)
- **Examples**:
  ```
  Source: documents/report.pdf → Target: reports/2024/quarterly.pdf
  Source: image.jpg → Target: gallery/banner.jpg
  ```

### Error Handling
- Missing source files: Reported but processing continues
- Invalid Excel file: Program stops with error
- Permission issues: Individual file errors reported
- Invalid column designations: Program stops with error
- Same source/target columns: Program stops with error

## Common Use Cases

### 1. Batch File Renaming
```bash
# Rename product photos with proper naming convention
renamer product_mapping.xlsx ./raw_photos ./product_catalog
```

### 2. Document Organization
```bash
# Organize documents from temporary names to structured names
renamer -s B -t C document_mapping.xlsx ./temp_docs ./organized_docs
```

### 3. Multi-language File Processing
```bash
# Use TUI for complex mappings with special characters
renamer --ui translations.xlsx ./source_files ./localized_files
```

### 4. Development Workflow
```bash
# Quick renaming during development
cargo run -- --ui test_mapping.xlsx ./test_input ./test_output
```

## Troubleshooting

### Common Issues

**"Excel file does not exist"**
- Check file path spelling and extension (.xlsx)
- Use absolute paths if relative paths cause issues

**"Source folder does not exist"**
- Verify the source directory path
- Check permissions on parent directories

**"Source and target columns cannot be the same"**
- Ensure -s and -t flags specify different columns
- Remember: A ≠ B, but A = a (case insensitive)

**"Source file not found"**
- Check that files listed in Excel exist in source folder
- Verify relative paths in Excel match actual file structure

**"Invalid column designation"**
- Use only letters: A-Z, AA-ZZ, etc.
- No numbers or special characters in column names

### Getting Help
```bash
# Show command help
renamer --help

# Test with file and folder browsers in TUI mode
renamer --ui
```

## Advanced Usage

### Complex Directory Structures
Excel mapping with subdirectories:
```
Source Column (A)          | Target Column (B)
photos/IMG_001.jpg         | gallery/2024/january/sunset.jpg
docs/temp/draft.pdf        | publications/final/article.pdf
```

### Large File Sets
- Use TUI mode for better progress monitoring
- Excel file can contain hundreds of mappings
- Empty rows in Excel are automatically skipped

### Integration with Other Tools
```bash
# Generate Excel mappings programmatically
python generate_mappings.py > mappings.xlsx
renamer mappings.xlsx ./input ./output

# Batch processing multiple mapping files
for mapping in *.xlsx; do
    renamer "$mapping" ./source "./output/${mapping%.xlsx}"
done
```
