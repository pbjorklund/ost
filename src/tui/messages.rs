//! Messages pane: displays channel messages with reactions, replies, and attachments.

use jiff::civil::{Date as NaiveDate, Weekday};

use crate::clock;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Widget},
};

use crate::api;

/// Default header shown when no channel is selected.
const DEFAULT_HEADER: &str = "Select a channel or chat";

// ---------------------------------------------------------------------------
// Data model
// ---------------------------------------------------------------------------

/// A reaction on a message (e.g., thumbs-up x3).
#[derive(Clone)]
pub struct Reaction {
    /// ASCII-safe label: "+1", "<3", "eyes", etc.
    pub label: String,
    /// How many people reacted with this.
    pub count: u32,
}

/// A file attachment on a message.
#[derive(Clone)]
pub struct Attachment {
    /// Display filename.
    pub name: String,
}

/// A single chat message.
#[derive(Clone)]
pub struct Message {
    /// Sender display name.
    pub sender: String,
    /// Timestamp string (e.g., "9:15 AM today").
    pub timestamp: String,
    /// Message body lines.
    pub content: String,
    /// A channel post's subject, shown bold above the text ("" for none).
    pub subject: String,
    /// Its formatted lines (headings, quotes, code, styles); empty for plain
    /// text rows, which show `content`.
    pub rich: Vec<super::rich::RichLine>,
    /// Reactions below the message.
    pub reactions: Vec<Reaction>,
    /// Number of thread replies (0 = no thread).
    pub reply_count: u32,
    /// Inline thread replies (shown when expanded).
    pub replies: Vec<Message>,
    /// File attachments.
    pub attachments: Vec<Attachment>,
}

/// State for the messages pane.
pub struct MessagesState {
    /// Channel header text (e.g., "Engineering Team > #general").
    pub channel_header: String,
    /// All messages in the channel.
    pub messages: Vec<Message>,
    /// Vertical scroll offset (in rendered lines, 0 = top).
    pub scroll_offset: usize,
    /// Index of the currently selected message (for highlighting).
    pub selected: usize,
    /// Which message indices have their thread expanded.
    pub expanded_threads: Vec<bool>,
    /// Whether messages are being loaded.
    pub loading: bool,
    /// How many messages to load (grows as you scroll up for older ones).
    pub limit: usize,
    /// An older page was asked for: keep the selection on the message that
    /// was at the top, and notice when nothing older came.
    pub loading_older: bool,
    /// Everything there is has been loaded.
    pub all_loaded: bool,
    /// How many messages there were before the last load.
    pub loaded_before: usize,
    /// The load under way is a pushed update of the open conversation:
    /// keep the selection where it was (or on the newest message, if it
    /// was there).
    pub live_reload: bool,
    /// A push came while a load was under way: reload once it's done.
    pub reload_pending: bool,
}

/// Messages loaded at first, and how many more each scroll past the top
/// asks for.
pub const PAGE: usize = 50;

impl Default for MessagesState {
    fn default() -> Self {
        Self {
            channel_header: DEFAULT_HEADER.to_string(),
            messages: Vec::new(),
            expanded_threads: Vec::new(),
            scroll_offset: 0,
            selected: 0,
            loading: false,
            limit: PAGE,
            loading_older: false,
            all_loaded: false,
            loaded_before: 0,
            live_reload: false,
            reload_pending: false,
        }
    }
}

impl MessagesState {
    /// Update messages from API response.
    pub fn update_messages(&mut self, header: &str, api_messages: Vec<api::MessageInfo>) {
        // A pushed update: remember what was selected, and whether it was
        // the newest message.
        let live = std::mem::take(&mut self.live_reload) && !self.loading_older;
        let at_newest = self.selected + 1 >= self.messages.len();
        let key = self
            .messages
            .get(self.selected)
            .map(|m| (m.sender.clone(), m.timestamp.clone(), m.content.clone()));
        self.channel_header = header.to_string();
        self.messages = api_messages
            .into_iter()
            .map(|m| Message {
                sender: m.sender,
                timestamp: m.timestamp,
                rich: super::rich::message_lines(&m.html, &m.flow, &m.files),
                content: m.content,
                subject: m.subject,
                reactions: Vec::new(),
                reply_count: 0,
                replies: Vec::new(),
                attachments: Vec::new(),
            })
            .collect();
        let count = self.messages.len();
        self.expanded_threads = vec![true; count];
        self.scroll_offset = 0;
        if live {
            // New messages came in below: follow them from the newest one,
            // else stay on the message you were reading.
            self.selected = if at_newest {
                count.saturating_sub(1)
            } else {
                key.and_then(|(s, t, c)| {
                    self.messages
                        .iter()
                        .rposition(|m| m.sender == s && m.timestamp == t && m.content == c)
                })
                .unwrap_or(self.selected)
                .min(count.saturating_sub(1))
            };
        } else if std::mem::take(&mut self.loading_older) {
            // Older messages came in above: stay on the one that was at the
            // top (nothing new means there's nothing older).
            let added = count.saturating_sub(self.loaded_before);
            self.all_loaded = added == 0;
            self.selected = added.saturating_sub(1).min(count.saturating_sub(1));
        } else {
            // Select the last (newest) message so the view starts at the bottom.
            self.selected = count.saturating_sub(1);
            self.all_loaded = count < self.limit;
        }
        self.loaded_before = count;
        self.loading = false;
    }

    /// Up on the oldest message: whether to load older ones (and the new
    /// limit to ask for).
    pub fn wants_older(&mut self) -> Option<usize> {
        if self.selected > 0 || self.all_loaded || self.loading || self.messages.is_empty() {
            return None;
        }
        self.limit += PAGE;
        self.loading_older = true;
        self.loading = true;
        Some(self.limit)
    }

    /// A different conversation: start again from its newest page.
    pub fn reset_paging(&mut self) {
        self.limit = PAGE;
        self.loading_older = false;
        self.all_loaded = false;
        self.loaded_before = 0;
        self.live_reload = false;
        self.reload_pending = false;
    }

    /// Move selection up by one message.
    pub fn select_previous(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    /// Move selection down by one message.
    pub fn select_next(&mut self) {
        if self.selected + 1 < self.messages.len() {
            self.selected += 1;
        }
    }

    /// Toggle thread expansion for the selected message.
    pub fn toggle_thread(&mut self) {
        if self.selected < self.expanded_threads.len()
            && !self.messages[self.selected].replies.is_empty()
        {
            self.expanded_threads[self.selected] = !self.expanded_threads[self.selected];
        }
    }
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

/// Render the messages pane into the given area.
pub fn render(area: Rect, buf: &mut Buffer, state: &MessagesState, focused: bool, user_name: &str) {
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
    block.render(area, buf);

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    // Reserve the first line for the channel header.
    let header_area = Rect::new(inner.x, inner.y, inner.width, 1);
    render_channel_header(header_area, buf, &state.channel_header);

    // Remaining space for messages.
    let messages_area = Rect::new(
        inner.x,
        inner.y + 1,
        inner.width,
        inner.height.saturating_sub(1),
    );

    if messages_area.height == 0 {
        return;
    }

    // Show loading indicator (older messages load with the list still shown).
    if state.loading && state.messages.is_empty() {
        let loading_area = Rect::new(messages_area.x, messages_area.y, messages_area.width, 1);
        let line = Line::from(Span::styled(
            " Loading messages...",
            Style::default().fg(Color::DarkGray),
        ));
        Paragraph::new(line).render(loading_area, buf);
        return;
    }

    // Show empty state.
    if state.messages.is_empty() {
        let empty_area = Rect::new(messages_area.x, messages_area.y, messages_area.width, 1);
        let text = if state.channel_header == DEFAULT_HEADER {
            " Select a channel or chat to view messages"
        } else {
            " No messages yet"
        };
        let line = Line::from(Span::styled(text, Style::default().fg(Color::DarkGray)));
        Paragraph::new(line).render(empty_area, buf);
        return;
    }

    // The last column is the scroll indicators' gutter: text and timestamps
    // stop short of it, so an arrow never covers a character.
    let text_width = messages_area.width.saturating_sub(1);

    // Pre-render all messages into a line buffer (single pass produces lines + ranges).
    let (all_lines, msg_line_ranges) = build_message_lines(state, text_width as usize, user_name);
    let total_lines = all_lines.len();
    let visible_height = messages_area.height as usize;

    // Auto-scroll to keep selected message visible.
    let scroll = compute_auto_scroll(
        state.scroll_offset,
        state.selected,
        &msg_line_ranges,
        visible_height,
        total_lines,
    );

    // Render visible lines.
    for (row, line_idx) in (scroll..total_lines).take(visible_height).enumerate() {
        let y = messages_area.y + row as u16;
        if y >= messages_area.y + messages_area.height {
            break;
        }
        let line_area = Rect::new(messages_area.x, y, text_width, 1);
        Paragraph::new(all_lines[line_idx].clone()).render(line_area, buf);
    }

    // Render scroll indicators.
    if total_lines > visible_height {
        let indicator_x = messages_area.x + messages_area.width.saturating_sub(1);
        if scroll > 0 {
            // Up arrow at top-right.
            let cell = &mut buf[(indicator_x, messages_area.y)];
            cell.set_char('^');
            cell.set_style(Style::default().fg(Color::DarkGray));
        }
        if scroll + visible_height < total_lines {
            // Down arrow at bottom-right.
            let bottom_y = messages_area.y + messages_area.height.saturating_sub(1);
            let cell = &mut buf[(indicator_x, bottom_y)];
            cell.set_char('v');
            cell.set_style(Style::default().fg(Color::DarkGray));
        }
    }
}

/// Render the channel header line.
fn render_channel_header(area: Rect, buf: &mut Buffer, header: &str) {
    let line = Line::from(vec![Span::styled(
        format!(" {} ", header),
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )]);
    Paragraph::new(line)
        .style(Style::default().bg(Color::DarkGray))
        .render(area, buf);
}

/// Build the flat line buffer and per-message line ranges in a single pass.
fn build_message_lines(
    state: &MessagesState,
    width: usize,
    user_name: &str,
) -> (Vec<Line<'static>>, Vec<(usize, usize)>) {
    let today = clock::local_now().date();
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut ranges: Vec<(usize, usize)> = Vec::new();

    for (msg_idx, msg) in state.messages.iter().enumerate() {
        let start = lines.len();
        let is_selected = msg_idx == state.selected;
        let thread_expanded = state
            .expanded_threads
            .get(msg_idx)
            .copied()
            .unwrap_or(false);

        // Render main message card.
        render_message_card(
            &mut lines,
            msg,
            &CardLayout {
                width,
                is_selected,
                is_reply: false,
                indent: 0,
                msg_idx,
                today,
                user_name,
            },
        );

        // Render thread replies if expanded.
        if thread_expanded && !msg.replies.is_empty() {
            for reply in &msg.replies {
                render_message_card(
                    &mut lines,
                    reply,
                    &CardLayout {
                        width,
                        is_selected: false,
                        is_reply: true,
                        indent: 4,
                        msg_idx,
                        today,
                        user_name,
                    },
                );
            }
        } else if msg.reply_count > 0 && !thread_expanded {
            // Show collapsed thread indicator.
            let indent = "     ";
            lines.push(Line::from(vec![
                Span::raw(indent.to_string()),
                Span::styled(
                    format!(">> {} replies (Enter to expand)", msg.reply_count),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::DIM),
                ),
            ]));
        }

        // Blank line between top-level messages.
        lines.push(Line::from(""));

        ranges.push((start, lines.len()));
    }

    (lines, ranges)
}

/// Render a single message card (either top-level or reply) into the line buffer.
///
/// Uses colored backgrounds instead of ASCII borders. Even/odd `msg_idx`
/// alternates between two subtle background shades for visual separation.
/// How a message card is laid out.
struct CardLayout<'a> {
    width: usize,
    is_selected: bool,
    is_reply: bool,
    indent: usize,
    msg_idx: usize,
    today: NaiveDate,
    user_name: &'a str,
}

fn render_message_card(lines: &mut Vec<Line<'static>>, msg: &Message, layout: &CardLayout<'_>) {
    let CardLayout {
        width,
        is_selected,
        is_reply,
        indent,
        msg_idx,
        today,
        user_name,
    } = *layout;
    let is_own = msg.sender == user_name;
    let indent_str: String = " ".repeat(indent);
    let reply_prefix = if is_reply { " -> " } else { "" };

    // Own (non-reply) messages use 75% width and right-align.
    let (effective_width, left_margin) = if is_own && !is_reply {
        let ew = (width * 3 / 4).max(40).min(width);
        (ew, width.saturating_sub(ew))
    } else {
        (width, 0)
    };

    // Usable content width after indent, reply prefix, and small margins.
    let prefix_len = indent + reply_prefix.len();
    let content_width = effective_width.saturating_sub(prefix_len).saturating_sub(2);

    if content_width < 10 {
        return;
    }

    // Background color: own messages get a subtle blue tint.
    let bg = if is_selected {
        if is_own {
            Color::Rgb(45, 55, 70)
        } else {
            Color::Rgb(55, 55, 70)
        }
    } else if is_reply {
        Color::Rgb(30, 30, 38)
    } else if is_own {
        Color::Rgb(30, 38, 50)
    } else if msg_idx.is_multiple_of(2) {
        Color::Rgb(35, 35, 45)
    } else {
        Color::Rgb(42, 42, 52)
    };

    let selection_indicator = if is_selected && !is_reply { "> " } else { "  " };

    let sender_color = username_to_color(&msg.sender);
    let sender_style = Style::default()
        .fg(sender_color)
        .bg(bg)
        .add_modifier(Modifier::BOLD);

    let timestamp_style = Style::default().fg(Color::DarkGray).bg(bg);
    let text_style = Style::default().fg(Color::White).bg(bg);
    let bg_style = Style::default().bg(bg);

    let formatted_ts = format_timestamp(&msg.timestamp, today);

    // Helper: build a line padded to effective_width, with optional left margin
    // for right-aligned own messages.
    let make_bg_line = |spans: Vec<Span<'static>>, used_chars: usize| -> Line<'static> {
        let pad = effective_width.saturating_sub(used_chars);
        let mut all_spans = Vec::new();
        if left_margin > 0 {
            all_spans.push(Span::raw(" ".repeat(left_margin)));
        }
        all_spans.extend(spans);
        all_spans.push(Span::styled(" ".repeat(pad), bg_style));
        Line::from(all_spans)
    };

    // Sender + timestamp line.
    let prefix = format!("{}{}{}", indent_str, reply_prefix, selection_indicator);
    let ts_gap = content_width
        .saturating_sub(msg.sender.len())
        .saturating_sub(formatted_ts.len());
    let used = prefix.len() + msg.sender.len() + ts_gap + formatted_ts.len();
    lines.push(make_bg_line(
        vec![
            Span::styled(prefix.clone(), bg_style),
            Span::styled(msg.sender.clone(), sender_style),
            Span::styled(" ".repeat(ts_gap), bg_style),
            Span::styled(formatted_ts, timestamp_style),
        ],
        used,
    ));

    // Content lines (word-wrapped).
    let wrap_width = content_width;
    let content_lines = wrap_text(&msg.content, wrap_width);
    let content_prefix = format!(
        "{}{}",
        indent_str,
        if is_reply {
            "        " // align with reply content after " -> > "
        } else {
            "    " // align with sender name after selection indicator "  "
        }
    );
    // A post's subject, bold, above its text (Teams' heading).
    for sl in wrap_text(&msg.subject, wrap_width) {
        if sl.trim().is_empty() {
            continue;
        }
        let used = content_prefix.len() + sl.len();
        lines.push(make_bg_line(
            vec![
                Span::styled(content_prefix.clone(), bg_style),
                Span::styled(sl.clone(), text_style.add_modifier(Modifier::BOLD)),
            ],
            used,
        ));
    }
    if msg.rich.is_empty() {
        for cl in &content_lines {
            let used = content_prefix.len() + cl.len();
            lines.push(make_bg_line(
                vec![
                    Span::styled(content_prefix.clone(), bg_style),
                    Span::styled(cl.clone(), text_style),
                ],
                used,
            ));
        }
    } else {
        // The message's formatting (headings, quotes, code, styles).
        for rl in &msg.rich {
            let (mark, mark_style) = match &rl.kind {
                super::rich::Kind::Quote => (
                    "│ ".to_string(),
                    Style::default().fg(Color::DarkGray).bg(bg),
                ),
                super::rich::Kind::Code => (
                    "▏ ".to_string(),
                    Style::default().fg(Color::DarkGray).bg(bg),
                ),
                super::rich::Kind::Item(b) => (b.clone(), text_style),
                _ => (String::new(), text_style),
            };
            let mark_w = unicode_width::UnicodeWidthStr::width(mark.as_str());
            let base = match rl.kind {
                super::rich::Kind::Heading(1) => {
                    text_style.add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
                }
                super::rich::Kind::Heading(_) => text_style.add_modifier(Modifier::BOLD),
                super::rich::Kind::Quote => Style::default().fg(Color::Gray).bg(bg),
                super::rich::Kind::Code => Style::default().fg(Color::LightCyan).bg(bg),
                _ => text_style,
            };
            for (n, row) in wrap_spans(
                &rl.spans,
                wrap_width.saturating_sub(mark_w),
                rl.kind == super::rich::Kind::Code,
            )
            .into_iter()
            .enumerate()
            {
                let mut spans = vec![Span::styled(content_prefix.clone(), bg_style)];
                // List bullets on the first row only; bars on every row.
                let lead = if matches!(rl.kind, super::rich::Kind::Item(_)) && n > 0 {
                    " ".repeat(mark_w)
                } else {
                    mark.clone()
                };
                spans.push(Span::styled(lead, mark_style));
                let mut used = content_prefix.len() + mark_w;
                for (t, f) in row {
                    used += unicode_width::UnicodeWidthStr::width(t.as_str());
                    spans.push(Span::styled(t, span_style(base, f)));
                }
                lines.push(make_bg_line(spans, used));
            }
        }
    }

    // Attachments.
    for att in &msg.attachments {
        let att_text = format!("[file] {}", att.name);
        let used = content_prefix.len() + att_text.len();
        lines.push(make_bg_line(
            vec![
                Span::styled(content_prefix.clone(), bg_style),
                Span::styled(
                    att_text,
                    Style::default()
                        .fg(Color::Cyan)
                        .bg(bg)
                        .add_modifier(Modifier::DIM),
                ),
            ],
            used,
        ));
    }

    // Reactions and reply count.
    if !msg.reactions.is_empty() || msg.reply_count > 0 {
        let mut spans: Vec<Span<'static>> = Vec::new();
        spans.push(Span::styled(content_prefix.clone(), bg_style));
        let mut used = content_prefix.len();

        for (i, r) in msg.reactions.iter().enumerate() {
            let r_text = format!("{} {}", r.label, r.count);
            used += r_text.len();
            spans.push(Span::styled(
                r_text,
                Style::default().fg(Color::Yellow).bg(bg),
            ));
            if i + 1 < msg.reactions.len() || msg.reply_count > 0 {
                spans.push(Span::styled("   ", bg_style));
                used += 3;
            }
        }

        if msg.reply_count > 0 {
            let reply_text = format!(">> {} replies", msg.reply_count);
            used += reply_text.len();
            spans.push(Span::styled(
                reply_text,
                Style::default().fg(Color::Cyan).bg(bg),
            ));
        }

        lines.push(make_bg_line(spans, used));
    }
}

/// Format an ISO 8601 timestamp string into a human-readable form.
///
/// - Today: "14:34"
/// - Within the last 7 days: "Mon 14:34"
/// - Older: "Jan 29"
///
/// `today` should be precomputed once per render pass to avoid redundant
/// syscalls and midnight-boundary inconsistencies.
///
/// Falls back to returning the original string if parsing fails.
fn format_timestamp(raw: &str, today: NaiveDate) -> String {
    let trimmed = raw.trim();
    let is_utc = trimmed.ends_with('Z');
    let stripped = trimmed.trim_end_matches('Z');

    let parsed = clock::parse_naive(stripped, "%Y-%m-%dT%H:%M:%S%.f")
        .or_else(|| clock::parse_naive(stripped, "%Y-%m-%dT%H:%M:%S"));
    let Some(naive) = parsed else {
        return raw.to_string();
    };

    // Convert UTC timestamps to local time.
    let local_dt = if is_utc {
        match clock::as_utc(naive) {
            Some(t) => clock::local(t).datetime(),
            None => return raw.to_string(),
        }
    } else {
        naive
    };

    let ts_date = local_dt.date();

    if ts_date == today {
        format!("{:02}:{:02}", local_dt.hour(), local_dt.minute())
    } else {
        let days_ago = clock::days_between(ts_date, today);
        if days_ago > 0 && days_ago < 7 {
            let weekday = match ts_date.weekday() {
                Weekday::Monday => "Mon",
                Weekday::Tuesday => "Tue",
                Weekday::Wednesday => "Wed",
                Weekday::Thursday => "Thu",
                Weekday::Friday => "Fri",
                Weekday::Saturday => "Sat",
                Weekday::Sunday => "Sun",
            };
            format!(
                "{} {:02}:{:02}",
                weekday,
                local_dt.hour(),
                local_dt.minute()
            )
        } else {
            let month = match ts_date.month() {
                1 => "Jan",
                2 => "Feb",
                3 => "Mar",
                4 => "Apr",
                5 => "May",
                6 => "Jun",
                7 => "Jul",
                8 => "Aug",
                9 => "Sep",
                10 => "Oct",
                11 => "Nov",
                12 => "Dec",
                _ => "???",
            };
            format!("{} {}", month, ts_date.day())
        }
    }
}

/// Simple word-wrapping: split content by newlines first, then wrap long lines.
/// A span's terminal style on top of its line's.
fn span_style(base: Style, f: super::rich::Fmt) -> Style {
    let mut st = base;
    if f.code {
        st = st.fg(Color::LightYellow);
    }
    if f.media {
        st = st.fg(Color::Magenta).add_modifier(Modifier::ITALIC);
    }
    if f.bold {
        st = st.add_modifier(Modifier::BOLD);
    }
    if f.italic {
        st = st.add_modifier(Modifier::ITALIC);
    }
    if f.underline {
        st = st.add_modifier(Modifier::UNDERLINED);
    }
    if f.strike {
        st = st.add_modifier(Modifier::CROSSED_OUT);
    }
    st
}

/// Wrap styled spans to `width` columns, keeping each piece's style:
/// at spaces (long words are cut), or anywhere for `hard` (code).
fn wrap_spans(
    spans: &[(String, super::rich::Fmt)],
    width: usize,
    hard: bool,
) -> Vec<Vec<(String, super::rich::Fmt)>> {
    use unicode_width::UnicodeWidthChar;
    let width = width.max(1);
    let mut rows: Vec<Vec<(String, super::rich::Fmt)>> = vec![Vec::new()];
    let mut col = 0usize;
    let push = |rows: &mut Vec<Vec<(String, super::rich::Fmt)>>, c: char, f: super::rich::Fmt| {
        let row = rows.last_mut().expect("a row");
        match row.last_mut() {
            Some((t, lf)) if *lf == f => t.push(c),
            _ => row.push((c.to_string(), f)),
        }
    };
    // Words with their style, spaces kept with the word before them.
    let mut words: Vec<Vec<(char, super::rich::Fmt)>> = Vec::new();
    let mut word: Vec<(char, super::rich::Fmt)> = Vec::new();
    for (text, f) in spans {
        for c in text.chars() {
            word.push((c, *f));
            if c == ' ' && !hard {
                words.push(std::mem::take(&mut word));
            }
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    for w in words {
        let w_width: usize = w
            .iter()
            .filter(|(c, _)| *c != ' ')
            .map(|(c, _)| c.width().unwrap_or(0))
            .sum();
        if !hard && col > 0 && col + w_width > width {
            rows.push(Vec::new());
            col = 0;
        }
        for (c, f) in w {
            let cw = c.width().unwrap_or(0);
            if col + cw > width {
                if c == ' ' {
                    continue;
                }
                rows.push(Vec::new());
                col = 0;
            }
            if col == 0 && c == ' ' && !hard {
                continue;
            }
            push(&mut rows, c, f);
            col += cw;
        }
    }
    rows
}

fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
    if max_width == 0 {
        return vec![];
    }
    let mut result = Vec::new();
    for line in text.lines() {
        if line.len() <= max_width {
            result.push(line.to_string());
        } else {
            // Word wrap.
            let words: Vec<&str> = line.split_whitespace().collect();
            let mut current = String::new();
            for word in words {
                if current.is_empty() {
                    current = word.to_string();
                } else if current.len() + 1 + word.len() <= max_width {
                    current.push(' ');
                    current.push_str(word);
                } else {
                    result.push(current);
                    current = word.to_string();
                }
            }
            if !current.is_empty() {
                result.push(current);
            }
        }
    }
    result
}

/// Derive a deterministic RGB color from a username.
///
/// Hash all bytes, truncate to u8, scale to 0..359 HSV hue, convert
/// HSV(hue, 0.7, 0.9) to RGB for a vivid but readable sender-name color.
fn username_to_color(name: &str) -> Color {
    let hash: u8 = name.bytes().fold(0u8, |acc, b| acc.wrapping_add(b));
    let hue = (hash as f32 / 255.0) * 359.0;
    hsv_to_rgb(hue, 0.7, 0.9)
}

/// Convert HSV to ratatui RGB Color. h in [0,360), s and v in [0,1].
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
    let c = v * s;
    let hp = h / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = if hp < 1.0 {
        (c, x, 0.0)
    } else if hp < 2.0 {
        (x, c, 0.0)
    } else if hp < 3.0 {
        (0.0, c, x)
    } else if hp < 4.0 {
        (0.0, x, c)
    } else if hp < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color::Rgb(
        ((r1 + m) * 255.0) as u8,
        ((g1 + m) * 255.0) as u8,
        ((b1 + m) * 255.0) as u8,
    )
}

/// Compute scroll offset that keeps the selected message visible.
fn compute_auto_scroll(
    current_scroll: usize,
    selected: usize,
    ranges: &[(usize, usize)],
    visible_height: usize,
    total_lines: usize,
) -> usize {
    if ranges.is_empty() || total_lines <= visible_height {
        return 0;
    }

    let (sel_start, sel_end) = if selected < ranges.len() {
        ranges[selected]
    } else {
        return current_scroll;
    };

    let mut scroll = current_scroll;

    // If the message is taller than the viewport, always show its start.
    let msg_height = sel_end.saturating_sub(sel_start);
    if msg_height >= visible_height {
        scroll = sel_start;
    } else {
        // If selected message starts above the viewport, scroll up to show it.
        if sel_start < scroll {
            scroll = sel_start;
        }

        // If selected message ends below the viewport, scroll down.
        if sel_end > scroll + visible_height {
            scroll = sel_end.saturating_sub(visible_height);
        }
    }

    // Clamp.
    let max_scroll = total_lines.saturating_sub(visible_height);
    scroll.min(max_scroll)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn scrolling_past_the_top_asks_for_older_messages() {
        let msg = |i: usize| api::MessageInfo {
            sender: "A".into(),
            timestamp: String::new(),
            content: format!("m{i}"),
            ..Default::default()
        };
        let mut st = MessagesState::default();
        st.update_messages("h", (0..50).map(msg).collect());
        assert_eq!(st.selected, 49);
        assert_eq!(st.wants_older(), None, "not at the top yet");
        st.selected = 0;
        assert_eq!(st.wants_older(), Some(100));
        // Twenty older ones came in above: the old top message stays selected.
        st.update_messages("h", (0..70).map(msg).collect());
        assert_eq!(st.selected, 19);
        assert!(!st.all_loaded);
        // Nothing more: no further requests.
        st.selected = 0;
        assert_eq!(st.wants_older(), Some(150));
        st.update_messages("h", (0..70).map(msg).collect());
        assert!(st.all_loaded);
        st.selected = 0;
        assert_eq!(st.wants_older(), None);
    }

    #[test]
    fn scroll_arrows_never_cover_timestamps() {
        let msg = |i: usize| api::MessageInfo {
            sender: "Someone".into(),
            timestamp: "2026-11-10T12:24:00Z".into(),
            content: format!("message {i}"),
            ..Default::default()
        };
        let mut st = MessagesState::default();
        st.update_messages("h", (0..30).map(msg).collect());
        st.selected = 15; // arrows at both ends
        let area = Rect::new(0, 0, 60, 20);
        let mut buf = Buffer::empty(area);
        render(area, &mut buf, &st, true, "Me");
        // Inner area is 1..59; its last column (58) is the gutter.
        let gutter: String = (2..19).map(|y| buf[(58, y)].symbol().to_string()).collect();
        assert!(
            gutter.chars().all(|c| c == ' ' || c == '^' || c == 'v'),
            "text in the gutter: {gutter:?}"
        );
        assert!(gutter.contains('^') && gutter.contains('v'));
    }

    #[test]
    fn subjects_show_bold_above_the_text() {
        let mut st = MessagesState::default();
        st.update_messages(
            "h",
            vec![api::MessageInfo {
                sender: "A".into(),
                content: "OST TEST 88 body".into(),
                subject: "OST TEST 88 subject".into(),
                ..Default::default()
            }],
        );
        let (lines, _) = build_message_lines(&st, 60, "Me");
        let text: Vec<String> = lines
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.to_string())
                    .collect::<String>()
            })
            .collect();
        let s = text
            .iter()
            .position(|l| l.contains("OST TEST 88 subject"))
            .expect("subject shown");
        let b = text
            .iter()
            .position(|l| l.contains("OST TEST 88 body"))
            .unwrap();
        assert!(s < b);
        assert!(
            lines[s]
                .spans
                .iter()
                .any(|sp| sp.content.contains("subject")
                    && sp.style.add_modifier.contains(Modifier::BOLD))
        );
    }

    #[test]
    fn formatting_shows_in_the_terminal() {
        let mut st = MessagesState::default();
        st.update_messages("h", vec![api::MessageInfo {
            sender: "A".into(),
            content: "plain".into(),
            html: "<h1>Title</h1><p>a <b>bold</b> word and <code>x</code></p><blockquote><p>quoted</p></blockquote>".into(),
            ..Default::default()
        }]);
        let (lines, _) = build_message_lines(&st, 60, "Me");
        let find = |t: &str| {
            lines
                .iter()
                .find(|l| l.spans.iter().any(|s| s.content.contains(t)))
                .expect(t)
        };
        let span = |t: &str| {
            find(t)
                .spans
                .iter()
                .find(|s| s.content.contains(t))
                .unwrap()
                .style
        };
        assert!(
            span("Title")
                .add_modifier
                .contains(Modifier::BOLD | Modifier::UNDERLINED)
        );
        assert!(span("bold").add_modifier.contains(Modifier::BOLD));
        assert_eq!(span("x").fg, Some(Color::LightYellow));
        assert!(find("quoted").spans.iter().any(|s| s.content.contains('│')));
    }

    #[test]
    fn styled_text_wraps_at_spaces() {
        let f = super::super::rich::Fmt::default();
        let b = super::super::rich::Fmt { bold: true, ..f };
        let rows = wrap_spans(
            &[
                ("one two ".into(), f),
                ("three".into(), b),
                (" four".into(), f),
            ],
            9,
            false,
        );
        let text: Vec<String> = rows
            .iter()
            .map(|r| r.iter().map(|(t, _)| t.as_str()).collect())
            .collect();
        assert_eq!(text, ["one two ", "three ", "four"]);
        assert!(rows[1].iter().any(|(t, f)| t == "three" && f.bold));
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod time_tests {
    use super::*;

    #[test]
    fn timestamps_read_by_age() {
        // A Friday.
        let today = jiff::civil::date(2026, 11, 20);
        let f = |s: &str| format_timestamp(s, today);
        assert_eq!(f("2026-11-20T09:05:00"), "09:05");
        assert_eq!(f("2026-11-20T09:05:00.1234567"), "09:05");
        assert_eq!(f(" 2026-11-20T23:59:59.999 "), "23:59");
        assert_eq!(f("2026-11-19T00:00:00"), "Thu 00:00");
        assert_eq!(f("2026-11-14T13:30:00"), "Sat 13:30");
        assert_eq!(f("2026-11-13T10:00:00"), "Nov 13");
        assert_eq!(f("2026-11-21T10:00:00"), "Nov 21");
        assert_eq!(f("2025-01-05T10:00:00"), "Jan 5");
        assert_eq!(f("yesterday"), "yesterday");
        assert_eq!(f("2026-11-20 09:05:00"), "2026-11-20 09:05:00");
        // A UTC time is read in local time.
        assert_ne!(f("2026-11-20T12:00:00Z"), "2026-11-20T12:00:00Z");
        assert_ne!(f("2026-11-20T12:00:00.123Z"), "2026-11-20T12:00:00.123Z");
    }
}

#[cfg(test)]
#[path = "messages_ui_tests.rs"]
mod ui_tests;
