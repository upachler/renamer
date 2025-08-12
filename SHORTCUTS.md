# Renamer - Keyboard Shortcuts Reference

This document provides a complete reference for all keyboard shortcuts available in both CLI and TUI modes of the Renamer application.

## TUI Mode Keyboard Shortcuts

### Global Navigation
- **↑ (Up Arrow)**: Move to previous field/button or scroll up in output window
- **↓ (Down Arrow)**: Move to next field/button or scroll down in output window
- **Esc**: Exit program from main screen OR close output window
- **q**: Quick quit from main screen (case sensitive)

### Path Fields (Excel File, Source Folder, Target Folder)
*These fields are highlighted in cyan when selected*

#### Excel File Field
- **Enter**: Open native file dialog with Excel file filter (.xlsx, .xls)
- **Backspace**: Clear current file path
- **Typing**: Not allowed - use file dialog only

#### Source Folder Field  
- **Enter**: Open native folder selection dialog for source directory
- **Backspace**: Clear current folder path
- **Typing**: Not allowed - use folder dialog only

#### Target Folder Field
- **Enter**: Open native folder selection dialog for target directory
- **Backspace**: Clear current folder path
- **Typing**: Not allowed - use folder dialog only

### Column Input Fields (Source Column, Target Column)
*These fields are highlighted in yellow when selected*

- **Type any character**: Add character to field value
- **Backspace**: Delete last character from field value
- **Enter**: No special action - moves focus to next field

### Action Buttons

#### Launch Button
- **Enter**: Execute the file renaming process
- **Keyboard Focus**: Highlighted in green when selected

#### Quit Button  
- **Enter**: Exit the application immediately
- **Keyboard Focus**: Highlighted in red when selected

### Output Window (Process Results)
*Appears after pressing Launch button*

- **↑ (Up Arrow)**: Scroll output up (if content exceeds window size)
- **↓ (Down Arrow)**: Scroll output down (if content exceeds window size)
- **Enter**: Close output window and return to main interface
- **Esc**: Close output window and return to main interface

## CLI Mode

### Standard Command Line Interface
```bash
renamer [OPTIONS] [EXCEL_FILE] [SOURCE_FOLDER] [TARGET_FOLDER]
```

#### Available Options
- `--ui`: Launch Terminal User Interface mode
- `-s, --source-column <COLUMN>`: Specify source column (default: A)
- `-t, --target-column <COLUMN>`: Specify target column (default: B)
- `-h, --help`: Display help information

#### Standard Shell Navigation
- **Ctrl+C**: Interrupt/cancel current command
- **Tab**: Command completion (if supported by shell)
- **↑/↓ Arrow Keys**: Command history navigation
- **Ctrl+A**: Move cursor to beginning of line
- **Ctrl+E**: Move cursor to end of line

## Field-Specific Behavior Summary

### Visual Field Indicators
| Field Type | Highlight Color | Enter Action | Backspace Action | Typing Allowed |
|------------|----------------|--------------|------------------|----------------|
| Excel File | Cyan | File Dialog | Clear Path | No |
| Source Folder | Cyan | Folder Dialog | Clear Path | No |
| Target Folder | Cyan | Folder Dialog | Clear Path | No |
| Source Column | Yellow | Next Field | Delete Char | Yes |
| Target Column | Yellow | Next Field | Delete Char | Yes |
| Launch Button | Green | Execute | No Action | No |
| Quit Button | Red | Exit | No Action | No |

### Context-Sensitive Instructions
The bottom of the TUI screen shows different instructions based on the currently selected field:

- **Excel File**: "Excel File: Enter to browse, Backspace to clear | ↑/↓ to navigate, Esc to quit"
- **Source Folder**: "Source Folder: Enter to browse, Backspace to clear | ↑/↓ to navigate, Esc to quit"
- **Target Folder**: "Target Folder: Enter to browse, Backspace to clear | ↑/↓ to navigate, Esc to quit"
- **Other Fields**: "Use ↑/↓ to navigate, Enter to select/browse, Esc to quit"

## Native Dialog Behavior

### File Dialog (Excel File Field)
- **File Types**: Automatically filtered to show Excel files (.xlsx, .xls)
- **Default Location**: Current working directory
- **Navigation**: Uses system's native file browser
- **Selection**: Single file selection only
- **Cancel**: Returns to TUI without changing field value

### Folder Dialog (Source/Target Folder Fields)
- **Selection Type**: Folders/directories only
- **Default Location**: Current working directory  
- **Navigation**: Uses system's native folder browser
- **Creation**: Can create new folders (platform dependent)
- **Cancel**: Returns to TUI without changing field value

## Platform-Specific Shortcuts

### Windows
- **File/Folder Dialogs**: Integrate with Windows Explorer
- **Alt+F4**: Close dialogs (standard Windows behavior)
- **F5**: Refresh folder contents in dialogs

### macOS
- **File/Folder Dialogs**: Integrate with Finder
- **Cmd+W**: Close dialogs (standard macOS behavior)
- **Cmd+Shift+G**: Go to folder in dialogs

### Linux
- **File/Folder Dialogs**: Vary by desktop environment (GNOME, KDE, etc.)
- **Ctrl+H**: Toggle hidden files in dialogs (GTK-based)
- **F5**: Refresh in most dialog types

## Tips and Tricks

### Efficient Navigation
1. **Tab Sequence**: Use ↑/↓ arrows to move through fields in logical order
2. **Quick Exit**: Press 'q' for immediate quit from main screen
3. **Dialog Cancellation**: Always returns safely to TUI interface
4. **Field Clearing**: Use Backspace to quickly clear any path field

### Path Selection Strategy
1. **Excel File First**: Select your mapping file before choosing folders
2. **Source Before Target**: Helps verify source exists before creating target
3. **Absolute Paths**: Dialogs provide full absolute paths automatically
4. **Path Verification**: Paths display in full - long paths may appear truncated but are stored completely

### Error Recovery
1. **Wrong Selection**: Use Backspace to clear and try again
2. **Dialog Issues**: Press Esc to return to TUI safely
3. **Process Errors**: Output window shows all error details with scrolling
4. **Validation Errors**: Clear error messages explain required corrections

### Keyboard vs Mouse
- **TUI Navigation**: Keyboard only (no mouse support in terminal)
- **File/Folder Dialogs**: Full mouse and keyboard support (native OS behavior)
- **Mixed Usage**: Switch seamlessly between keyboard (TUI) and mouse (dialogs)

## Accessibility Notes

### Visual Indicators
- **Color Coding**: Cyan for path fields, yellow for text input, green/red for buttons
- **Text Labels**: All fields have descriptive labels and dynamic instructions
- **State Feedback**: Current selection always clearly indicated

### Keyboard Accessibility
- **No Mouse Required**: Full functionality available via keyboard in TUI mode
- **Consistent Navigation**: Arrow keys work uniformly throughout interface
- **Clear Focus**: Selected element always visually distinguished
- **Escape Routes**: Multiple ways to exit any state (Esc, q, specific buttons)

## Troubleshooting Shortcuts

### Common Issues
1. **Dialog Won't Open**: Check GUI environment, use CLI mode if needed
2. **Can't Type in Field**: Verify you're in a yellow (text input) field
3. **Wrong Field Selected**: Use ↑/↓ to navigate to correct field
4. **Stuck in Output**: Press Enter or Esc to close output window

### Recovery Actions
1. **Reset Field**: Backspace to clear, then re-enter/re-select
2. **Start Over**: Press 'q' to quit and relaunch
3. **CLI Fallback**: Exit TUI and use command-line mode instead
4. **Force Exit**: Ctrl+C as last resort (may not clean up properly)