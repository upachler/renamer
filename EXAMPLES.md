# Renamer - Examples and Use Cases

This document provides detailed examples of using the Renamer tool in both CLI and TUI modes, with special focus on the file selector functionality.

## File and Folder Selector Features in TUI Mode

The TUI mode includes integrated file and folder browsers for all path fields, making file and directory selection easy and error-free.

### How the Selectors Work

1. **Launch TUI Mode**:
   ```bash
   cargo run -- --ui
   ```

2. **Navigate to Path Fields**: 
   - Use ↑/↓ arrow keys to select any of the first three fields
   - Fields will be highlighted in cyan and show "(Press Enter to browse)"
   - **Excel File Field**: File selector for .xlsx/.xls files
   - **Source Folder Field**: Folder selector for source directory
   - **Target Folder Field**: Folder selector for target directory

3. **Open Browser**:
   - Press `Enter` to open the appropriate native dialog
   - **File Dialog**: Filters to show Excel files (.xlsx, .xls) by default
   - **Folder Dialog**: Shows directory tree for folder selection
   - Navigate using your system's standard file/folder browser

4. **Make Selection**:
   - For files: Choose your Excel file and click "Open"
   - For folders: Choose your directory and click "Select Folder"
   - The full path appears automatically in the selected field

5. **Alternative Actions**:
   - Press `Backspace` to clear the current path
   - Path fields cannot be edited by typing (browser only)
   - Column fields can still be typed in normally

### Visual Indicators

- **Empty path fields**: Show "Field Name: (Press Enter to browse)"
- **Filled path fields**: Show "Field Name: (Enter: browse, Backspace: clear)"
- **Selected path fields**: Highlighted in cyan (different from column fields)
- **Column fields**: Highlighted in yellow when selected (can be typed in)
- **Instructions update**: Context-sensitive help at bottom of screen for each field type

## Complete Workflow Examples

### Example 1: Document Renaming Project

**Scenario**: You have a folder of scanned documents with cryptic names that need to be renamed to meaningful titles.

**Setup**:
1. Create Excel file `document_mapping.xlsx`:
   ```
   A: Source File          | B: Target File
   scan_001.pdf           | invoice_january_2024.pdf
   scan_002.pdf           | contract_supplier_abc.pdf
   doc_temp_003.pdf       | meeting_notes_q1_review.pdf
   ```

**Using TUI Mode**:
1. Launch TUI:
   ```bash
   ./target/release/renamer --ui
   ```

2. Path Selection Process:
   - Navigate to Excel File field (highlighted in cyan)
   - Press Enter → file dialog opens with Excel filter
   - Browse to and select `document_mapping.xlsx`
   - Path automatically fills in: `/home/user/documents/document_mapping.xlsx`
   
   - Navigate to Source Folder field (highlighted in cyan)
   - Press Enter → folder dialog opens
   - Browse to and select source directory
   - Path fills in: `/home/user/scanned_docs`
   
   - Navigate to Target Folder field (highlighted in cyan)
   - Press Enter → folder dialog opens
   - Browse to and select target directory
   - Path fills in: `/home/user/organized_docs`

3. Complete column fields:
   - Source Column: `A` (default, can type to change)
   - Target Column: `B` (default, can type to change)

4. Execute:
   - Navigate to "Launch" button and press Enter
   - Watch real-time progress in output window
   - Press Enter to close output window when complete

**Result**: Three files copied with meaningful names to organized_docs folder.

### Example 2: Photo Gallery Organization

**Scenario**: Organize vacation photos from camera names to descriptive names.

**Setup**:
1. Excel file `photo_mapping.xlsx` with custom columns:
   ```
   A: Date     | B: Location  | C: Original File    | D: Gallery Name
   2024-01-15  | Paris        | IMG_1234.jpg       | paris_eiffel_tower_sunset.jpg
   2024-01-16  | Paris        | IMG_1235.jpg       | paris_louvre_museum_visit.jpg
   2024-01-17  | London       | IMG_1236.jpg       | london_big_ben_morning.jpg
   ```

**Using TUI Mode with Custom Columns**:
1. Launch with pre-filled columns:
   ```bash
   ./target/release/renamer --ui -s C -t D
   ```

2. Interface shows:
   - Excel File: (Press Enter to browse)
   - Source Folder: (empty)
   - Target Folder: (empty)
   - Source Column: `C` (pre-filled)
   - Target Column: `D` (pre-filled)

3. Use path selectors:
   - Navigate to Excel File field
   - Press Enter → file browser opens with .xlsx filter
   - Select `photo_mapping.xlsx`
   
   - Navigate to Source Folder field  
   - Press Enter → folder browser opens
   - Select `/home/user/camera_uploads`
   
   - Navigate to Target Folder field
   - Press Enter → folder browser opens
   - Select or create `/home/user/gallery/vacation_2024`

5. Launch process and review output

### Example 3: Mixed File Types Project

**Scenario**: Organizing project files from development to production structure.

**Excel Setup** (`project_reorganization.xlsx`):
```
AA: Dev File Path                    | AB: Production Path
src/temp/draft_proposal.docx         | documents/final/project_proposal.docx
assets/img_temp_001.png             | images/ui/login_background.png
data/test_dataset.xlsx               | datasets/production/customer_data.xlsx
docs/notes_meeting_raw.txt           | documentation/meeting_notes_2024q1.txt
```

**TUI Workflow**:
1. Launch with multi-letter columns:
   ```bash
   ./target/release/renamer --ui -s AA -t AB
   ```

2. Path selector process:
   - Excel File field highlighted in cyan
   - Press Enter → native file dialog
   - Filter shows "Excel Files (*.xlsx, *.xls)" by default
   - Can switch to "All Files (*)" if needed
   - Navigate to project folder and select `project_reorganization.xlsx`
   
   - Source Folder field highlighted in cyan
   - Press Enter → native folder dialog
   - Navigate to `/home/user/projects/myapp/development` and select
   
   - Target Folder field highlighted in cyan  
   - Press Enter → native folder dialog
   - Navigate to `/home/user/projects/myapp/production` and select

3. Path verification:
   - All paths display full absolute paths
   - If wrong selection made, press Backspace to clear and try again

4. Complete setup:
   - Source Column: `AA` (pre-filled, can edit by typing)
   - Target Column: `AB` (pre-filled, can edit by typing)

## Error Handling Examples

### Selector Error Recovery

**Problem**: Selected wrong file or folder

**Solution**:
1. Navigate back to the appropriate field (Excel File, Source Folder, or Target Folder)
2. Press `Backspace` to clear the field
3. Press `Enter` to open browser again
4. Select correct file or folder

**Problem**: File/folder dialog doesn't open

**Solution**:
1. Press `Esc` to exit TUI
2. Check if you're in a terminal environment that supports native dialogs
3. If on remote SSH without X11 forwarding, use CLI mode instead:
   ```bash
   ./target/release/renamer /path/to/file.xlsx /source /target
   ```

**Problem**: Need to create new target directory

**Solution**:
1. Navigate to Target Folder field
2. Press Enter to open folder dialog
3. Navigate to parent directory
4. Create new folder using your system's folder dialog options
5. Select the newly created folder

### Field Validation in TUI

**Missing Paths**:
- Launch button pressed with empty path fields
- Output window shows specific error: "Error: Excel file path is required", "Error: Source folder path is required", etc.

**Invalid Paths**:
- Selected file/folder that doesn't exist or can't be read
- Output window shows detailed error message with full path

**Permission Issues**:
- Selected folders without proper read/write permissions
- Output window shows permission-related error messages

**Same Source/Target Columns**:
- Both column fields set to same value (e.g., both "A")
- Output window shows: "Error: Source and target columns cannot be the same: A"

## Performance Tips

### Large File Sets
- Use file and folder selectors to avoid typing long paths
- TUI mode provides better feedback for large operations  
- Output window scrolls automatically for long file lists

### Network Paths
- File and folder selectors can browse network drives (on Windows/macOS)
- Full UNC paths work: `\\server\share\mapping.xlsx`, `\\server\share\source\`
- Consider copying files locally for better performance
- Some remote folder operations may be slower through dialogs

## Keyboard Shortcuts Summary

### Path Fields (Cyan highlight)
- **Excel File Field**:
  - `Enter`: Open file browser with Excel filter
  - `Backspace`: Clear current file path
- **Source/Target Folder Fields**:
  - `Enter`: Open folder browser
  - `Backspace`: Clear current folder path
- **All Path Fields**:
  - `↑/↓`: Navigate to other fields
  - Cannot type directly (browser only)

### Column Fields (Yellow highlight when selected)
- `Type`: Add characters
- `Backspace`: Delete characters
- `Enter`: No special action (moves to buttons)

### Buttons
- `Enter`: Execute action (Launch/Quit)
- `↑/↓`: Navigate between buttons and fields

### Global Shortcuts
- `Esc`: Exit program or close output window
- `q`: Quick quit from main screen

## Platform-Specific Notes

### Windows
- File and folder dialogs integrate with Windows Explorer
- Network drives accessible through standard UNC paths
- Excel files filter works with .xlsx, .xls extensions
- Folder creation supported through native dialogs

### macOS
- File and folder dialogs use native macOS pickers
- Full integration with Finder
- Supports all standard Excel file types
- Folder permissions handled automatically

### Linux
- Uses system dialogs (varies by desktop environment)
- GTK-based dialogs on GNOME
- KDE dialogs on Plasma desktop
- Folder creation depends on desktop environment capabilities
- Fallback to CLI mode if no GUI available

## Troubleshooting Selectors

### Dialogs Won't Open
1. Ensure you're in a GUI environment (not pure SSH terminal)
2. Check if display forwarding is enabled for remote sessions
3. Verify desktop environment supports native dialogs
4. Use CLI mode as fallback for headless environments

### Selected Files/Folders Not Working
1. **For Excel files**:
   - Verify file permissions (read access required)
   - Check file extension (.xlsx or .xls)
   - Ensure file isn't corrupted or password-protected
   - Try opening file in Excel to verify it's valid

2. **For folders**:
   - Verify folder exists and has proper permissions
   - Check read access for source folders
   - Check write access for target folders
   - Ensure no special characters in folder names

### Path Display Issues
1. Very long paths may be truncated in display
2. Full paths are stored correctly internally
3. Use Backspace to clear and reselect if needed
4. Hover or navigate to other fields to see if path is complete

### Performance Issues
1. Network paths may be slower to browse
2. Large directories may take time to load in folder dialogs
3. Consider using local paths when possible
4. Use CLI mode for batch operations with known paths