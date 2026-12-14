//! Compose box: text input with formatting toolbar and send button.

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Widget},
};

/// State for the compose box.
#[derive(Default)]
pub struct ComposeState {
    /// Current input text.
    pub input: String,
    /// Cursor position (character offset into `input`).
    pub cursor_pos: usize,
}

impl ComposeState {
    /// Insert a character at the current cursor position.
    pub fn insert_char(&mut self, c: char) {
        let byte_pos = self.char_to_byte(self.cursor_pos);
        self.input.insert(byte_pos, c);
        self.cursor_pos += 1;
    }

    /// Insert a newline at the current cursor position.
    pub fn insert_newline(&mut self) {
        self.insert_char('\n');
    }

    /// Delete the character before the cursor (backspace).
    pub fn backspace(&mut self) {
        if self.cursor_pos > 0 {
            let byte_pos = self.char_to_byte(self.cursor_pos);
            let prev_byte_pos = self.char_to_byte(self.cursor_pos - 1);
            self.input.drain(prev_byte_pos..byte_pos);
            self.cursor_pos -= 1;
        }
    }

    /// Delete the character at the cursor (delete key).
    pub fn delete(&mut self) {
        let char_count = self.input.chars().count();
        if self.cursor_pos < char_count {
            let byte_pos = self.char_to_byte(self.cursor_pos);
            let next_byte_pos = self.char_to_byte(self.cursor_pos + 1);
            self.input.drain(byte_pos..next_byte_pos);
        }
    }

    /// Move cursor left by one character.
    pub fn move_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    /// Move cursor right by one character.
    pub fn move_right(&mut self) {
        let char_count = self.input.chars().count();
        if self.cursor_pos < char_count {
            self.cursor_pos += 1;
        }
    }

    /// Move cursor to the beginning of the input.
    pub fn move_home(&mut self) {
        self.cursor_pos = 0;
    }

    /// Move cursor to the end of the input.
    pub fn move_end(&mut self) {
        self.cursor_pos = self.input.chars().count();
    }

    /// Clear all input text (Ctrl+U).
    pub fn clear(&mut self) {
        self.input.clear();
        self.cursor_pos = 0;
    }

    /// "Send" the message: return the current text and clear the box.
    /// Returns None if the input is empty or whitespace-only.
    pub fn send(&mut self) -> Option<String> {
        let text = self.input.trim().to_string();
        if text.is_empty() {
            return None;
        }
        self.input.clear();
        self.cursor_pos = 0;
        Some(text)
    }

    /// Convert a char-based cursor position to a byte offset.
    fn char_to_byte(&self, char_pos: usize) -> usize {
        self.input
            .char_indices()
            .nth(char_pos)
            .map(|(i, _)| i)
            .unwrap_or(self.input.len())
    }
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

/// Height of the compose box: 1 border + 1 toolbar + 1 input + 1 border = 4 lines.
pub const COMPOSE_HEIGHT: u16 = 4;

/// Render the compose box into the given area.
///
/// The compose box consists of:
///   - Top border
///   - Toolbar line: B  I  U  ~  link  clip  :)  ... >
///   - Input line: placeholder or typed text
///   - Bottom border
///
/// Uses `Frame` directly so we can both write to the buffer and set cursor.
pub fn render(
    area: Rect,
    frame: &mut Frame,
    state: &ComposeState,
    channel_name: &str,
    focused: bool,
) {
    let border_style = if focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let border_type = if focused {
        BorderType::Double
    } else {
        BorderType::Plain
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(border_type)
        .border_style(border_style);

    let inner = block.inner(area);

    // Render the border block.
    frame.render_widget(block, area);

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    // We have 2 inner lines: toolbar (row 0) and input (row 1).
    let toolbar_area = Rect::new(inner.x, inner.y, inner.width, 1);
    render_toolbar(toolbar_area, frame.buffer_mut(), focused);

    if inner.height >= 2 {
        let input_area = Rect::new(inner.x, inner.y + 1, inner.width, 1);

        // Compute cursor position before rendering (need immutable state access).
        let cursor = compute_cursor_position(input_area, state, focused);

        // Render input text into the buffer.
        render_input(input_area, frame.buffer_mut(), state, channel_name);

        // Set cursor position on the frame (separate borrow).
        if let Some((cx, cy)) = cursor {
            frame.set_cursor_position((cx, cy));
        }
    }
}

/// Compute the cursor position if the compose box is focused.
/// Returns Some((x, y)) or None if not focused.
fn compute_cursor_position(
    input_area: Rect,
    state: &ComposeState,
    focused: bool,
) -> Option<(u16, u16)> {
    if !focused {
        return None;
    }

    if state.input.is_empty() {
        // Cursor at the start of the input area (after leading space).
        Some((input_area.x + 1, input_area.y))
    } else {
        let w = input_area.width as usize;
        let display = compose_display_text(&state.input, state.cursor_pos, w);
        let cursor_x = input_area.x + 1 + display.cursor_offset as u16;
        Some((cursor_x, input_area.y))
    }
}

/// Render the toolbar line: only what the compose box can do. The TUI
/// sends plain text, so there are no formatting, attach, emoji, camera or
/// microphone controls; the send arrow with its keys (Enter sends,
/// Ctrl+Enter starts a new line) is all there is.
fn render_toolbar(area: Rect, buf: &mut Buffer, focused: bool) {
    let w = area.width as usize;

    let hint = " Ctrl+Enter: new line";
    let send = "Enter \u{27A4}";

    let hint_style = Style::default().fg(Color::DarkGray);
    let send_style = if focused {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let hint_w = unicode_width::UnicodeWidthStr::width(hint);
    let send_w = unicode_width::UnicodeWidthStr::width(send) + 1; // include trailing space
    // On a narrow box the hint goes first; the send arrow stays.
    let hint = if hint_w + send_w <= w { hint } else { "" };
    let padding = w.saturating_sub(unicode_width::UnicodeWidthStr::width(hint) + send_w);

    let line = Line::from(vec![
        Span::styled(hint, hint_style),
        Span::raw(" ".repeat(padding)),
        Span::styled(send, send_style),
        Span::raw(" "),
    ]);

    Paragraph::new(line).render(area, buf);
}

/// Render the input line (with placeholder or text).
///
/// Cursor positioning is handled separately to avoid borrow conflicts.
fn render_input(area: Rect, buf: &mut Buffer, state: &ComposeState, channel_name: &str) {
    let w = area.width as usize;

    if state.input.is_empty() {
        // Show placeholder text.
        let placeholder = format!(" Type a message to {}...", channel_name);
        let style = Style::default().fg(Color::DarkGray);
        let truncated: String = placeholder.chars().take(w).collect();
        let line = Line::from(Span::styled(truncated, style));
        Paragraph::new(line).render(area, buf);
    } else {
        // Show input text with horizontal scrolling.
        let display = compose_display_text(&state.input, state.cursor_pos, w);
        let line = Line::from(Span::styled(
            format!(" {}", display.visible),
            Style::default().fg(Color::White),
        ));
        Paragraph::new(line).render(area, buf);
    }
}

/// Information about what text to display and where the cursor is.
struct DisplayText {
    /// The visible portion of text to render.
    visible: String,
    /// The cursor offset within the visible text (in columns).
    cursor_offset: usize,
}

/// Compute the visible text and cursor offset for display.
///
/// For multi-line input, newlines are shown as " | " separators on the single
/// display line. Horizontal scrolling keeps the cursor visible.
fn compose_display_text(input: &str, cursor_pos: usize, width: usize) -> DisplayText {
    // Replace newlines with a visual indicator for the single display line.
    let flat: String = input.replace('\n', " | ");

    // Compute cursor offset in the flattened string.
    // Account for newline -> " | " expansion (1 char -> 3 chars).
    let mut flat_cursor: usize = 0;
    for (char_idx, ch) in input.chars().enumerate() {
        if char_idx == cursor_pos {
            break;
        }
        if ch == '\n' {
            flat_cursor += 3; // " | " is 3 chars
        } else {
            flat_cursor += 1;
        }
    }

    // Available display width (1 char margin on the left accounted for by the " " prefix).
    let avail = width.saturating_sub(1);

    if avail == 0 {
        return DisplayText {
            visible: String::new(),
            cursor_offset: 0,
        };
    }

    let flat_chars: Vec<char> = flat.chars().collect();
    let flat_len = flat_chars.len();

    if flat_len <= avail {
        DisplayText {
            visible: flat,
            cursor_offset: flat_cursor,
        }
    } else {
        // Horizontal scrolling to keep cursor visible.
        let scroll_start = if flat_cursor < avail {
            0
        } else {
            flat_cursor - avail + 1
        };
        let end = (scroll_start + avail).min(flat_len);
        let visible: String = flat_chars[scroll_start..end].iter().collect();
        let cursor_offset = flat_cursor - scroll_start;

        DisplayText {
            visible,
            cursor_offset,
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_toolbar_shows_only_working_controls() {
        let area = Rect::new(0, 0, 60, 1);
        let mut buf = Buffer::empty(area);
        render_toolbar(area, &mut buf, true);
        let row: String = (0..60).map(|x| buf[(x, 0)].symbol().to_string()).collect();
        assert!(row.contains("Enter \u{27A4}"), "{row}");
        assert!(row.contains("Ctrl+Enter: new line"), "{row}");
        for gone in [
            "\u{1D401}",
            "\u{1F517}",
            "\u{1F4CE}",
            "\u{1F60A}",
            "\u{1F4F7}",
            "\u{1F3A4}",
        ] {
            assert!(!row.contains(gone), "{gone} is not wired up: {row}");
        }
        // Narrow: just the send arrow.
        let area = Rect::new(0, 0, 12, 1);
        let mut buf = Buffer::empty(area);
        render_toolbar(area, &mut buf, true);
        let row: String = (0..12).map(|x| buf[(x, 0)].symbol().to_string()).collect();
        assert!(row.contains("\u{27A4}") && !row.contains("Ctrl"), "{row}");
    }
}

#[cfg(test)]
#[path = "compose_ui_tests.rs"]
mod ui_tests;
