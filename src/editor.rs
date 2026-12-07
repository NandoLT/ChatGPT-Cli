use crossterm::event::KeyCode;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Default)]
pub struct Editor {
    text: String,
    cursor: usize,
}

impl Editor {
    pub fn new(text: String) -> Self {
        Self {
            cursor: text.len(),
            text,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn insert(&mut self, text: &str, multiline: bool) {
        let mut clean = String::new();
        for character in text.replace("\r\n", "\n").chars() {
            match character {
                '\r' | '\n' if multiline => clean.push('\n'),
                '\r' | '\n' => clean.push(' '),
                '\t' if multiline => clean.push_str("    "),
                '\t' => clean.push(' '),
                character if !character.is_control() => clean.push(character),
                _ => {}
            }
        }
        self.text.insert_str(self.cursor, &clean);
        self.cursor = self.boundary_at_or_after(self.cursor + clean.len());
    }

    pub fn key(&mut self, code: KeyCode, multiline: bool) {
        match code {
            KeyCode::Char(character) => self.insert(character.encode_utf8(&mut [0; 4]), multiline),
            KeyCode::Enter if multiline => self.insert("\n", true),
            KeyCode::Left => self.cursor = self.previous(),
            KeyCode::Right => self.cursor = self.next(),
            KeyCode::Backspace => {
                let start = self.previous();
                self.text.drain(start..self.cursor);
                self.cursor = self.boundary_at_or_after(start);
            }
            KeyCode::Delete => {
                self.text.drain(self.cursor..self.next());
                self.cursor = self.boundary_at_or_after(self.cursor);
            }
            KeyCode::Home => {
                self.cursor = self.text[..self.cursor].rfind('\n').map_or(0, |i| i + 1);
            }
            KeyCode::End => {
                self.cursor = self.text[self.cursor..]
                    .find('\n')
                    .map_or(self.text.len(), |i| self.cursor + i);
            }
            _ => {}
        }
    }

    fn previous(&self) -> usize {
        self.text[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(position, _)| position)
    }

    fn next(&self) -> usize {
        self.cursor
            + self.text[self.cursor..]
                .graphemes(true)
                .next()
                .map_or(0, str::len)
    }

    fn boundary_at_or_after(&self, position: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .find(|(index, _)| *index >= position)
            .map_or(self.text.len(), |(index, _)| index)
    }

    pub fn layout(&self, width: usize) -> (Vec<String>, (usize, usize)) {
        let mut lines = vec![String::new()];
        let mut column = 0;
        let mut cursor = None;
        for (index, grapheme) in self.text.grapheme_indices(true) {
            if grapheme == "\n" {
                if index == self.cursor {
                    cursor = Some((column.min(width - 1), lines.len() - 1));
                }
                lines.push(String::new());
                column = 0;
                continue;
            }
            let (grapheme, cells) = match grapheme.width() {
                cells if cells <= width => (grapheme, cells),
                _ => ("�", 1),
            };
            if column + cells > width {
                lines.push(String::new());
                column = 0;
            }
            if index == self.cursor {
                cursor = Some((column.min(width - 1), lines.len() - 1));
            }
            lines.last_mut().expect("hay una línea").push_str(grapheme);
            column += cells;
        }
        let cursor = cursor.unwrap_or((column.min(width - 1), lines.len() - 1));
        (lines, cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paste_and_edit_keep_graphemes_and_normalize_line_breaks() {
        let mut editor = Editor::default();
        editor.insert("Prueba\r\n👩‍💻a\u{301}\u{1b}", true);
        editor.key(KeyCode::Left, true);
        editor.key(KeyCode::Backspace, true);
        assert_eq!(editor.text(), "Prueba\na\u{301}");
        let (lines, cursor) = editor.layout(4);
        assert_eq!(lines, ["Prue", "ba", "a\u{301}"]);
        assert_eq!(cursor, (0, 2));
    }
}
