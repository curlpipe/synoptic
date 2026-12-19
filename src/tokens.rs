//! Rendered tokens and display-column utilities.

use unicode_width::UnicodeWidthStr;

/// This is an enum for representing tokens.
#[derive(Debug, Clone)]
pub enum TokOpt {
    /// The Some variant represents a token being present in the format Some(TEXT, NAME).
    ///
    /// So for a comment token, you can expect to see Some("/* comment */", "comment")
    /// provided that you defined the comment using either the keyword or bounded function on
    /// [Highlighter](crate::Highlighter)
    Some(String, String),
    /// The None variant represents just plain text.
    None(String),
}

impl TokOpt {
    /// Works out if this token is empty, and thus redundant
    pub fn is_empty(&self) -> bool {
        self.text().is_empty()
    }

    /// Finds the text of a tokopt
    pub fn text(&self) -> &String {
        let (TokOpt::Some(text, _) | TokOpt::None(text)) = self;
        text
    }

    /// Finds the text of a tokopt (mutable)
    pub fn text_mut(&mut self) -> &mut String {
        let (TokOpt::Some(text, _) | TokOpt::None(text)) = self;
        text
    }

    /// Removes the first character and pads any remaining columns it occupied.
    pub fn nibble_front(&mut self, tab_width: usize) -> Option<char> {
        let text = self.text_mut();
        let ch = text.chars().next()?;
        let padding = char_width(ch, tab_width).saturating_sub(1);
        text.replace_range(..ch.len_utf8(), &" ".repeat(padding));
        Some(ch)
    }

    /// Removes the last character and pads any remaining columns it occupied.
    pub fn nibble_back(&mut self, tab_width: usize) -> Option<char> {
        let text = self.text_mut();
        let ch = text.pop()?;
        let padding = char_width(ch, tab_width).saturating_sub(1);
        text.extend(std::iter::repeat_n(' ', padding));
        Some(ch)
    }

    /// Drops leading display columns, padding any partially skipped character.
    pub fn skip(&mut self, idx: usize, tab_width: usize) {
        let text = self.text_mut();
        let (byte, partial) = display_boundary(text, idx, tab_width);
        if partial == 0 {
            text.drain(..byte);
        } else {
            let ch = text[byte..].chars().next().expect("partial character");
            let padding = char_width(ch, tab_width) - partial;
            text.replace_range(..byte + ch.len_utf8(), &" ".repeat(padding));
        }
    }

    /// Keeps leading display columns, padding if the cut splits a character.
    pub fn take(&mut self, idx: usize, tab_width: usize) {
        let text = self.text_mut();
        let (byte, partial) = display_boundary(text, idx, tab_width);
        text.truncate(byte);
        text.extend(std::iter::repeat_n(' ', partial));
    }
}

// Measures one character with the same tab policy as strings.
fn char_width(ch: char, tab_width: usize) -> usize {
    width(ch.encode_utf8(&mut [0; 4]), tab_width)
}

// Returns a byte boundary and the number of columns to keep from the character at it.
fn display_boundary(text: &str, mut columns: usize, tab_width: usize) -> (usize, usize) {
    for (byte, ch) in text.char_indices() {
        if columns == 0 {
            return (byte, 0);
        }
        let width = char_width(ch, tab_width);
        if columns < width {
            return (byte, columns);
        }
        columns -= width;
    }
    (text.len(), 0)
}

/// Utility function to determine the width of a string, with variable tab width
#[must_use]
pub fn width(st: &str, tab_width: usize) -> usize {
    let tabs = st.matches('\t').count();
    (st.width() + tabs * tab_width).saturating_sub(tabs)
}

/// Trims the first `start` display columns using a tab width of four.
pub fn trim(input: &[TokOpt], start: usize) -> Vec<TokOpt> {
    if start == 0 {
        return input.to_vec();
    }
    let Some((index, offset)) = find_tok_index(input, start, 4) else {
        return Vec::new();
    };
    let mut result = input[index..].to_vec();
    result[0].skip(offset, 4);
    result
}

/// Returns a window of display columns, padding with plain spaces as needed.
pub fn trim_fit(input: &[TokOpt], start: usize, length: usize, tab_width: usize) -> Vec<TokOpt> {
    if length == 0 {
        return Vec::new();
    }

    let mut result = Vec::new();
    if let Some((first, offset)) = find_tok_index(input, start, tab_width) {
        let end = find_tok_index(&input[first..], offset.saturating_add(length), tab_width)
            .map(|(index, offset)| (first + index, offset));
        let stop = end.map_or(input.len(), |(index, offset)| {
            index + usize::from(offset != 0)
        });
        result.extend_from_slice(&input[first..stop]);
        result[0].skip(offset, tab_width);
        if let Some((last, end_offset)) = end.filter(|&(_, offset)| offset != 0) {
            let end_offset = if first == last {
                end_offset - offset
            } else {
                end_offset
            };
            result[last - first].take(end_offset, tab_width);
        }
    }

    let actual_width: usize = result
        .iter()
        .map(|token| width(token.text(), tab_width))
        .sum();
    let padding = length.saturating_sub(actual_width);
    if padding > 0 {
        if let Some(TokOpt::None(text)) = result.last_mut() {
            text.extend(std::iter::repeat_n(' ', padding));
        } else {
            result.push(TokOpt::None(" ".repeat(padding)));
        }
    }
    result
}

/// Returns the token index and relative display column at `disp_idx`.
pub fn find_tok_index(
    input: &[TokOpt],
    mut disp_idx: usize,
    tab_width: usize,
) -> Option<(usize, usize)> {
    for (index, token) in input.iter().enumerate() {
        let token_width = width(token.text(), tab_width);
        if disp_idx < token_width {
            return Some((index, disp_idx));
        }
        disp_idx -= token_width;
    }
    None
}
