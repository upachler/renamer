use anyhow::{Context, Result};
use calamine::{open_workbook, Reader, Xlsx};
use clap::Parser;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame, Terminal,
};
use ratatui_explorer::{FileExplorer, Theme};
use std::fs;
use std::io::{self, Stdout};
use std::path::Path;

#[derive(Parser)]
#[command(name = "renamer")]
#[command(about = "Copy and rename files based on Excel mapping")]
struct Args {
    /// Launch with Terminal UI
    #[arg(long = "ui")]
    ui: bool,

    /// Path to the Excel file containing the file mappings
    excel_file: Option<String>,

    /// Path to the source folder
    source_folder: Option<String>,

    /// Path to the target folder
    target_folder: Option<String>,

    /// Source column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to A
    #[arg(short = 's', long = "source-column")]
    source_column: Option<String>,

    /// Target column designation (e.g., A, B, C, ..., AA, AB, etc.). Defaults to B
    #[arg(short = 't', long = "target-column")]
    target_column: Option<String>,
}

#[derive(Default)]
struct AppState {
    excel_file: String,
    source_folder: String,
    target_folder: String,
    source_column: String,
    target_column: String,
    selected_field: usize,
    output_lines: Vec<String>,
    show_output: bool,
    output_scroll: usize,
    file_explorer: Option<FileExplorer>,
    explorer_mode: ExplorerMode,
}

#[derive(Default)]
enum ExplorerMode {
    #[default]
    None,
    ExcelFile,
    SourceFolder,
    TargetFolder,
}



impl AppState {
    fn new(args: &Args) -> Self {
        Self {
            excel_file: args.excel_file.clone().unwrap_or_default(),
            source_folder: args.source_folder.clone().unwrap_or_default(),
            target_folder: args.target_folder.clone().unwrap_or_default(),
            source_column: args.source_column.clone().unwrap_or_else(|| "A".to_string()),
            target_column: args.target_column.clone().unwrap_or_else(|| "B".to_string()),
            selected_field: 0,
            output_lines: Vec::new(),
            show_output: false,
            output_scroll: 0,
            file_explorer: None,
            explorer_mode: ExplorerMode::None,
        }
    }

    fn get_current_field_value(&self) -> &str {
        match self.selected_field {
            0 => &self.excel_file,
            1 => &self.source_folder,
            2 => &self.target_folder,
            3 => &self.source_column,
            4 => &self.target_column,
            _ => "",
        }
    }

    fn set_current_field_value(&mut self, value: String) {
        match self.selected_field {
            0 => self.excel_file = value,
            1 => self.source_folder = value,
            2 => self.target_folder = value,
            3 => self.source_column = value,
            4 => self.target_column = value,
            _ => {}
        }
    }

    fn execute_renaming(&mut self) -> Result<()> {
        self.output_lines.clear();
        self.show_output = true;
        self.output_scroll = 0;

        // Validate inputs
        if self.excel_file.is_empty() {
            self.output_lines.push("Error: Excel file path is required".to_string());
            return Ok(());
        }
        if self.source_folder.is_empty() {
            self.output_lines.push("Error: Source folder path is required".to_string());
            return Ok(());
        }
        if self.target_folder.is_empty() {
            self.output_lines.push("Error: Target folder path is required".to_string());
            return Ok(());
        }

        // Execute the core renaming logic
        match run_renaming_process(
            &self.excel_file,
            &self.source_folder,
            &self.target_folder,
            &self.source_column,
            &self.target_column,
        ) {
            Ok(messages) => {
                self.output_lines.extend(messages);
                self.output_lines.push("Process completed successfully!".to_string());
            }
            Err(e) => {
                self.output_lines.push(format!("Error: {}", e));
            }
        }

        Ok(())
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.ui {
        run_tui(args)?;
    } else {
        run_cli(args)?;
    }

    Ok(())
}

fn run_cli(args: Args) -> Result<()> {
    // Validate required arguments for CLI mode
    let excel_file = args.excel_file.ok_or_else(|| anyhow::anyhow!("Excel file path is required"))?;
    let source_folder = args.source_folder.ok_or_else(|| anyhow::anyhow!("Source folder path is required"))?;
    let target_folder = args.target_folder.ok_or_else(|| anyhow::anyhow!("Target folder path is required"))?;
    let source_column = args.source_column.unwrap_or_else(|| "A".to_string());
    let target_column = args.target_column.unwrap_or_else(|| "B".to_string());

    let messages = run_renaming_process(&excel_file, &source_folder, &target_folder, &source_column, &target_column)?;

    for message in messages {
        println!("{}", message);
    }

    Ok(())
}

fn run_renaming_process(
    excel_file: &str,
    source_folder: &str,
    target_folder: &str,
    source_column: &str,
    target_column: &str,
) -> Result<Vec<String>> {
    let mut messages = Vec::new();

    // Validate column arguments
    if source_column == target_column {
        anyhow::bail!("Source and target columns cannot be the same: {}", source_column);
    }

    let source_col_index = excel_column_to_index(source_column)
        .with_context(|| format!("Invalid source column designation: {}", source_column))?;
    let target_col_index = excel_column_to_index(target_column)
        .with_context(|| format!("Invalid target column designation: {}", target_column))?;

    // Validate input paths
    let excel_path = Path::new(excel_file);
    let source_path = Path::new(source_folder);
    let target_path = Path::new(target_folder);

    if !excel_path.exists() {
        anyhow::bail!("Excel file does not exist: {}", excel_file);
    }

    if !source_path.exists() {
        anyhow::bail!("Source folder does not exist: {}", source_folder);
    }

    if !source_path.is_dir() {
        anyhow::bail!("Source path is not a directory: {}", source_folder);
    }

    // Create target directory if it doesn't exist
    if !target_path.exists() {
        fs::create_dir_all(target_path)
            .with_context(|| format!("Failed to create target directory: {}", target_folder))?;
        messages.push(format!("Created target directory: {}", target_folder));
    }

    // Read the Excel file
    let file_mappings = read_excel_mappings(excel_file, source_col_index, target_col_index)?;
    messages.push(format!("Found {} file mappings in Excel file", file_mappings.len()));

    // Process each file mapping
    for (source_file, target_file) in file_mappings {
        let source_full_path = source_path.join(&source_file);
        let target_full_path = target_path.join(&target_file);

        if !source_full_path.exists() {
            messages.push(format!("Error: Source file not found: {}", source_file));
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
            Ok(_) => messages.push(format!("Copied: {} -> {}", source_file, target_file)),
            Err(e) => messages.push(format!("Error copying {} to {}: {}", source_file, target_file, e)),
        }
    }

    Ok(messages)
}

fn run_tui(args: Args) -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = AppState::new(&args);
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut AppState) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        let event = event::read()?;
        if let Event::Key(key) = &event {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Esc => {
                        if app.show_output {
                            app.show_output = false;
                        } else if app.file_explorer.is_some() {
                            app.file_explorer = None;
                            app.explorer_mode = ExplorerMode::None;
                        } else {
                            return Ok(());
                        }
                    }
                    KeyCode::Up => {
                        if app.show_output {
                            if app.output_scroll > 0 {
                                app.output_scroll -= 1;
                            }
                        } else if let Some(explorer) = &mut app.file_explorer {
                            let _ = explorer.handle(&event);
                        } else if app.selected_field > 0 {
                            app.selected_field -= 1;
                        }
                    }
                    KeyCode::Down => {
                        if app.show_output {
                            app.output_scroll += 1;
                        } else if let Some(explorer) = &mut app.file_explorer {
                            let _ = explorer.handle(&event);
                        } else if app.selected_field < 6 {
                            app.selected_field += 1;
                        }
                    }
                    KeyCode::Enter => {
                        if app.show_output {
                            app.show_output = false;
                        } else if app.file_explorer.is_some() {
                            // Handle explorer selection
                            if let Some(explorer) = &app.file_explorer {
                                let current_path = explorer.current();
                                match app.explorer_mode {
                                    ExplorerMode::ExcelFile => {
                                        if current_path.is_file() &&
                                           (current_path.path().extension().map_or(false, |ext| ext == "xlsx") ||
                                            current_path.path().extension().map_or(false, |ext| ext == "xls")) {
                                            app.excel_file = current_path.path().to_string_lossy().to_string();
                                        }
                                    }
                                    ExplorerMode::SourceFolder => {
                                        if current_path.is_dir() {
                                            app.source_folder = current_path.path().to_string_lossy().to_string();
                                        }
                                    }
                                    ExplorerMode::TargetFolder => {
                                        if current_path.is_dir() {
                                            app.target_folder = current_path.path().to_string_lossy().to_string();
                                        }
                                    }
                                    ExplorerMode::None => {}
                                }
                            }
                            app.file_explorer = None;
                            app.explorer_mode = ExplorerMode::None;
                        } else {
                            match app.selected_field {
                                0 => { // Excel File field - open file explorer
                                    app.file_explorer = Some(FileExplorer::with_theme(Theme::default()).unwrap());
                                    app.explorer_mode = ExplorerMode::ExcelFile;
                                }
                                1 => { // Source Folder field - open folder explorer
                                    app.file_explorer = Some(FileExplorer::with_theme(Theme::default()).unwrap());
                                    app.explorer_mode = ExplorerMode::SourceFolder;
                                }
                                2 => { // Target Folder field - open folder explorer
                                    app.file_explorer = Some(FileExplorer::with_theme(Theme::default()).unwrap());
                                    app.explorer_mode = ExplorerMode::TargetFolder;
                                }
                                5 => { // Launch button
                                    if let Err(e) = app.execute_renaming() {
                                        app.output_lines.clear();
                                        app.output_lines.push(format!("Error: {}", e));
                                        app.show_output = true;
                                    }
                                }
                                6 => return Ok(()), // Quit button
                                _ => {} // Input fields - handled by character input
                            }
                        }
                    }
                    KeyCode::Backspace => {
                        if !app.show_output && app.selected_field < 5 && app.selected_field > 2 {
                            // Allow backspace in column fields only (fields 3 and 4)
                            let mut value = app.get_current_field_value().to_string();
                            value.pop();
                            app.set_current_field_value(value);
                        } else if !app.show_output && app.selected_field <= 2 {
                            // For file/folder fields, clear the field on backspace
                            match app.selected_field {
                                0 => app.excel_file.clear(),
                                1 => app.source_folder.clear(),
                                2 => app.target_folder.clear(),
                                _ => {}
                            }
                        }
                    }
                    KeyCode::Char(c) => {
                        if let Some(explorer) = &mut app.file_explorer {
                            let _ = explorer.handle(&event);
                        } else if !app.show_output && app.selected_field < 5 && app.selected_field > 2 {
                            // Allow typing in column fields only (fields 3 and 4)
                            let mut value = app.get_current_field_value().to_string();
                            value.push(c);
                            app.set_current_field_value(value);
                        }
                    }
                    _ => {
                        if let Some(explorer) = &mut app.file_explorer {
                            let _ = explorer.handle(&event);
                        }
                    }
                }
            }
        }
    }
}

fn ui(f: &mut Frame, app: &AppState) {
    if app.show_output {
        draw_output_window(f, app);
    } else if app.file_explorer.is_some() {
        draw_explorer_window(f, app);
    } else {
        draw_main_window(f, app);
    }
}

fn draw_main_window(f: &mut Frame, app: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(f.area());

    let fields = [
        ("Excel File:", &app.excel_file),
        ("Source Folder:", &app.source_folder),
        ("Target Folder:", &app.target_folder),
        ("Source Column:", &app.source_column),
        ("Target Column:", &app.target_column),
    ];

    for (i, (label, value)) in fields.iter().enumerate() {
        let style = if app.selected_field == i {
            if i <= 2 {
                // Special styling for file/folder selector fields
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            }
        } else {
            Style::default()
        };

        let title = if i <= 2 {
            // File/folder selector fields
            if value.is_empty() {
                format!("{} (Press Enter to browse)", label)
            } else {
                format!("{} (Enter: browse, Backspace: clear)", label)
            }
        } else {
            label.to_string()
        };

        let input = Paragraph::new(value.as_str())
            .block(Block::default().borders(Borders::ALL).title(title))
            .style(style);

        f.render_widget(input, chunks[i]);
    }

    // Buttons layout
    let button_chunk = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[5]);

    // Launch button
    let launch_style = if app.selected_field == 5 {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let launch_button = Paragraph::new("Launch")
        .block(Block::default().borders(Borders::ALL))
        .alignment(Alignment::Center)
        .style(launch_style);

    f.render_widget(launch_button, button_chunk[0]);

    // Quit button
    let quit_style = if app.selected_field == 6 {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let quit_button = Paragraph::new("Quit")
        .block(Block::default().borders(Borders::ALL))
        .alignment(Alignment::Center)
        .style(quit_style);

    f.render_widget(quit_button, button_chunk[1]);

    // Instructions
    let instructions_text = match app.selected_field {
        0 => "Excel File: Enter to browse, Backspace to clear | ↑/↓ to navigate, Esc to quit",
        1 => "Source Folder: Enter to browse, Backspace to clear | ↑/↓ to navigate, Esc to quit",
        2 => "Target Folder: Enter to browse, Backspace to clear | ↑/↓ to navigate, Esc to quit",
        _ => "Use ↑/↓ to navigate, Enter to select/browse, Esc to quit",
    };

    let instructions = Paragraph::new(instructions_text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Gray));

    f.render_widget(instructions, chunks[6]);
}

fn draw_output_window(f: &mut Frame, app: &AppState) {
    let area = f.area();

    // Clear the background
    f.render_widget(Clear, area);

    // Create a centered popup
    let popup_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(area)[1];

    let popup_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(popup_area)[1];

    let output_lines: Vec<ListItem> = app.output_lines
        .iter()
        .skip(app.output_scroll)
        .map(|line| ListItem::new(Line::from(line.as_str())))
        .collect();

    let output_list = List::new(output_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Process Output")
        )
        .style(Style::default().fg(Color::White));

    f.render_widget(output_list, popup_area);

    // Instructions
    let instructions_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(popup_area)[1];

    let instructions = Paragraph::new("Press Enter or Esc to close, ↑/↓ to scroll")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Gray));

    f.render_widget(instructions, instructions_area);
}

fn draw_explorer_window(f: &mut Frame, app: &AppState) {
    if let Some(explorer) = &app.file_explorer {
        let area = f.area();

        // Create a title based on the explorer mode
        let title = match app.explorer_mode {
            ExplorerMode::ExcelFile => "Select Excel File (.xlsx/.xls)",
            ExplorerMode::SourceFolder => "Select Source Folder",
            ExplorerMode::TargetFolder => "Select Target Folder",
            ExplorerMode::None => "File Explorer",
        };

        f.render_widget(Clear, area);

        let block = Block::default()
            .title(title)
            .borders(Borders::ALL);

        f.render_widget(&block, area);
        let inner_area = block.inner(area);
        f.render_widget(&explorer.widget(), inner_area);

        // Instructions
        let instructions_area = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(area)[1];

        let instructions = Paragraph::new("Enter: select, Esc: cancel, ↑/↓: navigate")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));

        f.render_widget(instructions, instructions_area);
    }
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
}
