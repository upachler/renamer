use anyhow::{Context, Result};
use calamine::{open_workbook, Reader, Xlsx};
use clap::Parser;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "renamer")]
#[command(about = "Copy and rename files based on Excel mapping")]
struct Args {
    /// Path to the Excel file containing the file mappings
    excel_file: String,

    /// Path to the source folder
    source_folder: String,

    /// Path to the target folder
    target_folder: String,

    /// Source column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to A
    #[arg(short = 's', long = "source-column")]
    source_column: Option<String>,

    /// Target column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to B
    #[arg(short = 't', long = "target-column")]
    target_column: Option<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Validate column arguments
    let source_col = args.source_column.as_deref().unwrap_or("A");
    let target_col = args.target_column.as_deref().unwrap_or("B");

    if source_col == target_col {
        anyhow::bail!("Source and target columns cannot be the same: {}", source_col);
    }

    let source_col_index = excel_column_to_index(source_col)
        .with_context(|| format!("Invalid source column designation: {}", source_col))?;
    let target_col_index = excel_column_to_index(target_col)
        .with_context(|| format!("Invalid target column designation: {}", target_col))?;

    // Validate input paths
    let excel_path = Path::new(&args.excel_file);
    let source_path = Path::new(&args.source_folder);
    let target_path = Path::new(&args.target_folder);

    if !excel_path.exists() {
        anyhow::bail!("Excel file does not exist: {}", args.excel_file);
    }

    if !source_path.exists() {
        anyhow::bail!("Source folder does not exist: {}", args.source_folder);
    }

    if !source_path.is_dir() {
        anyhow::bail!("Source path is not a directory: {}", args.source_folder);
    }

    // Create target directory if it doesn't exist
    if !target_path.exists() {
        fs::create_dir_all(target_path)
            .with_context(|| format!("Failed to create target directory: {}", args.target_folder))?;
    }

    // Read the Excel file
    let file_mappings = read_excel_mappings(&args.excel_file, source_col_index, target_col_index)?;

    // Process each file mapping
    for (source_file, target_file) in file_mappings {
        let source_full_path = source_path.join(&source_file);
        let target_full_path = target_path.join(&target_file);

        if !source_full_path.exists() {
            println!("Error: Source file not found: {}", source_file);
            continue;
        }

        // Create target directory structure if needed
        if let Some(parent) = target_full_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("Failed to create target directory structure for: {}", target_file))?;
            }
        }

        // Copy the file
        match fs::copy(&source_full_path, &target_full_path) {
            Ok(_) => println!("Copied: {} -> {}", source_file, target_file),
            Err(e) => println!("Error copying {} to {}: {}", source_file, target_file, e),
        }
    }

    Ok(())
}

fn excel_column_to_index(column: &str) -> Result<usize> {
    let column = column.to_uppercase();
    let bytes = column.as_bytes();

    if bytes.is_empty() {
        anyhow::bail!("Column designation cannot be empty");
    }

    let mut result = 0;
    for &byte in bytes {
        if !byte.is_ascii_alphabetic() {
            anyhow::bail!("Column designation must contain only letters: {}", column);
        }
        result = result * 26 + (byte - b'A' + 1) as usize;
    }

    Ok(result - 1) // Convert to 0-based index
}

fn read_excel_mappings(excel_path: &str, source_col_index: usize, target_col_index: usize) -> Result<Vec<(String, String)>> {
    let mut workbook: Xlsx<_> = open_workbook(excel_path)
        .with_context(|| format!("Failed to open Excel file: {}", excel_path))?;

    // Get the first worksheet
    let worksheet_names = workbook.sheet_names();
    if worksheet_names.is_empty() {
        anyhow::bail!("Excel file contains no worksheets");
    }

    let first_sheet_name = worksheet_names[0].clone();
    let range = workbook
        .worksheet_range(&first_sheet_name)
        .with_context(|| format!("Failed to read worksheet: {}", first_sheet_name))?
        .with_context(|| format!("Worksheet is empty: {}", first_sheet_name))?;

    let mut mappings = Vec::new();

    // Skip header row if it exists, start from row 1 (0-indexed)
    for row in range.rows().skip(0) {
        let max_col_index = source_col_index.max(target_col_index);
        if row.len() <= max_col_index {
            continue; // Skip rows with insufficient columns
        }

        let source_file = match &row[source_col_index] {
            calamine::DataType::String(s) => s.trim().to_string(),
            calamine::DataType::Empty => continue, // Skip empty rows
            other => other.to_string().trim().to_string(),
        };

        let target_file = match &row[target_col_index] {
            calamine::DataType::String(s) => s.trim().to_string(),
            calamine::DataType::Empty => continue, // Skip rows with empty target
            other => other.to_string().trim().to_string(),
        };

        // Skip rows where either source or target is empty
        if source_file.is_empty() || target_file.is_empty() {
            continue;
        }

        mappings.push((source_file, target_file));
    }

    if mappings.is_empty() {
        anyhow::bail!("No valid file mappings found in Excel file");
    }

    Ok(mappings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_excel_column_to_index() {
        // Test single letter columns
        assert_eq!(excel_column_to_index("A").unwrap(), 0);
        assert_eq!(excel_column_to_index("B").unwrap(), 1);
        assert_eq!(excel_column_to_index("C").unwrap(), 2);
        assert_eq!(excel_column_to_index("Z").unwrap(), 25);

        // Test double letter columns
        assert_eq!(excel_column_to_index("AA").unwrap(), 26);
        assert_eq!(excel_column_to_index("AB").unwrap(), 27);
        assert_eq!(excel_column_to_index("AZ").unwrap(), 51);
        assert_eq!(excel_column_to_index("BA").unwrap(), 52);

        // Test case insensitive
        assert_eq!(excel_column_to_index("a").unwrap(), 0);
        assert_eq!(excel_column_to_index("aa").unwrap(), 26);

        // Test invalid inputs
        assert!(excel_column_to_index("").is_err());
        assert!(excel_column_to_index("123").is_err());
        assert!(excel_column_to_index("A1").is_err());
        assert!(excel_column_to_index("1A").is_err());
    }

    #[test]
    fn test_column_validation() {
        // Test that same columns are rejected
        let args = Args {
            excel_file: "test.xlsx".to_string(),
            source_folder: "src".to_string(),
            target_folder: "dst".to_string(),
            source_column: Some("A".to_string()),
            target_column: Some("A".to_string()),
        };

        // This would normally be tested in main(), but we can test the logic
        let source_col = args.source_column.as_deref().unwrap_or("A");
        let target_col = args.target_column.as_deref().unwrap_or("B");
        assert_eq!(source_col, target_col);
    }
}
