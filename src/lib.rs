pub use regex::Regex;
use std::collections::HashMap;
use std::ops::Range;
use unicode_width::UnicodeWidthStr;

use nohash_hasher::NoHashHasher;
use std::hash::BuildHasherDefault;
use std::sync::OnceLock;

/// Represents a point in a 2d space
#[derive(Debug, Clone, PartialEq)]
pub struct Loc {
    y: usize,
    x: usize,
}

/// A definition of an Atom
/// See [Atom] for more information
#[derive(Debug, Clone)]
pub struct AtomDef {
    /// Name of the atom
    name: String,
    /// The kind of atom
    kind: AtomKind,
    /// The corresponding bounded token definition
    tok: Option<usize>,
    /// The regex expression that defines this atom
    exp: Regex,
}

/// The kind of atom being represented
#[derive(Debug, Clone, PartialEq)]
pub enum AtomKind {
    /// This is the start atom of a token, for example /* for a multiline comment
    Start,
    /// This is the end atom of a token, for example */ for a multiline comment
    End,
    /// Sometimes bounded tokens have the same start and end atom, e.g. a string having a " to
    /// start and an " to end, a hybrid token allows atoms to be used to start and end a token in
    /// cases where due to having the same start and end atom definitions, their kind is ambiguous
    Hybrid,
    /// This is just a normal keyword
    Keyword,
    /// This is a start marker for interpolation
    InterpolateStart,
    /// This is an end marker for interpolation
    InterpolateEnd,
}

/// An atom is a portion of text within a document that is significant.
/// An atom only covers one line.
/// Atoms cover keywords as well as start and end indicators for bounded tokens
/// E.g., in a string, the atoms would be the starting " and the ending "
#[derive(Debug, Clone, PartialEq)]
pub struct Atom {
    /// Name of the atom
    name: String,
    /// The kind of atom
    kind: AtomKind,
    /// The corresponding token
    tok: Option<usize>,
    /// The range covered by the atom
    x: Range<usize>,
    /// Whether or not there is a preceding backslash
    backslashed: bool,
}

/// Definition for a bounded token, these are tokens that can cover multiple lines.
/// Things like multiline comments and strings are examples of this.
/// They work well for buffering files where you are unaware of where the end indicator may be as
/// it occurs further down in the file.
#[derive(Debug, Clone)]
pub struct BoundedDef {
    /// Whether or not this token can be escaped
    escapable: bool,
}

/// This is a TokenRef, which contains detailed information on what a token is
#[derive(Debug, Clone, PartialEq)]
pub enum TokenRef {
    /// Keyword tokens
    Keyword {
        /// The name of the bounded token
        name: String,
        /// A reference to the keyword atom
        atom: Loc,
    },
    /// Bounded tokens
    Bounded {
        /// The name of the bounded token
        name: String,
        /// A reference to the start atom
        start: Loc,
        /// A reference to the end atom
        end: Option<Loc>,
    },
}

/// This is an enum for representing tokens.
#[derive(Debug, Clone)]
pub enum TokOpt {
    /// The Some variant represents a token being present in the format Some(TEXT, NAME).
    ///
    /// So for a comment token, you can expect to see Some("/* comment */", "comment")
    /// provided that you defined the comment using either the keyword or bounded function on
    /// [Highlighter]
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

#[derive(Debug, Clone, Copy, PartialEq)]
enum TokenizeState {
    Plain,
    Bounded(usize),
    Interpolation(usize),
}

#[derive(Debug, Clone, Copy)]
struct LineStart {
    state: TokenizeState,
    tokens: usize,
}

/// This is the main struct that will highlight your document
#[derive(Debug, Clone)]
pub struct Highlighter {
    /// The list of atoms, encapsulated within an inner vector for atoms on the same line
    pub atoms: Vec<Vec<Atom>>,
    /// The list of atom definitions to be used at atomization
    pub atom_def: Vec<AtomDef>,
    /// The list of bounded definitions to be used at tokenization
    pub bounded_def: Vec<BoundedDef>,
    /// A reference to what tokens lie on which line numbers
    pub line_ref: Vec<Vec<usize>>,
    /// A list of the resulting tokens generated from run and append
    pub tokens: Vec<TokenRef>,
    /// How many spaces a tab character should be
    pub tab_width: usize,
    tokenize_state: TokenizeState,
    line_starts: Vec<LineStart>,
    edit_atoms: Vec<Atom>,
}

impl Highlighter {
    /// Creates a new highlighter
    pub fn new(tab_width: usize) -> Self {
        Self {
            atoms: vec![],
            atom_def: vec![],
            bounded_def: vec![],
            line_ref: vec![],
            tokens: vec![],
            tab_width,
            tokenize_state: TokenizeState::Plain,
            line_starts: Vec::new(),
            edit_atoms: Vec::new(),
        }
    }

    /// Register a new keyword token, provide its name and regex
    pub fn keyword<S: Into<String>>(&mut self, name: S, exp: &str) {
        let name = name.into();
        let exp = Regex::new(exp).expect("Invalid regex!");
        self.atom_def.push(AtomDef {
            name,
            exp,
            kind: AtomKind::Keyword,
            tok: None,
        });
    }

    /// Register a new bounded token, with a start and end,
    /// e.g. a multiline comment having starting /* and an ending */ to delimit it
    /// The last argument is a boolean
    /// when true, tokens can be escaped with a backslash e.g. "\"" would be a string of a quote
    pub fn bounded<S: Into<String>>(&mut self, name: S, start: S, end: S, escapable: bool) {
        let (name, start, end) = (name.into(), start.into(), end.into());
        self.register_bounded(name, &start, &end, None, escapable);
    }

    /// Registers a bounded token that can contain interpolated expressions.
    /// When escapable, a backslash can escape its delimiters.
    pub fn bounded_interp<S: Into<String>>(
        &mut self,
        name: S,
        start: S,
        end: S,
        i_start: S,
        i_end: S,
        escapable: bool,
    ) {
        let (name, start, end, i_start, i_end) = (
            name.into(),
            start.into(),
            end.into(),
            i_start.into(),
            i_end.into(),
        );
        assert!(
            i_start != i_end,
            "start and end markers for interpolation must not be equal"
        );
        self.register_bounded(name, &start, &end, Some((&i_start, &i_end)), escapable);
    }

    // Compiles all delimiters before registering the rule and its atoms.
    fn register_bounded(
        &mut self,
        name: String,
        start: &str,
        end: &str,
        interpolation: Option<(&str, &str)>,
        escapable: bool,
    ) {
        let start_exp = Regex::new(start).expect("Invalid start regex");
        let end_exp = (start != end).then(|| Regex::new(end).expect("Invalid end regex"));
        let interpolation = interpolation.map(|(start, end)| {
            (
                Regex::new(start).expect("Invalid interpolation start regex"),
                Regex::new(end).expect("Invalid interpolation end regex"),
            )
        });

        let id = self.bounded_def.len();
        self.bounded_def.push(BoundedDef { escapable });
        let mut register = |kind, exp| {
            self.atom_def.push(AtomDef {
                name: name.clone(),
                kind,
                tok: Some(id),
                exp,
            });
        };
        if let Some(end_exp) = end_exp {
            register(AtomKind::Start, start_exp);
            register(AtomKind::End, end_exp);
        } else {
            register(AtomKind::Hybrid, start_exp);
        }
        if let Some((start, end)) = interpolation {
            register(AtomKind::InterpolateStart, start);
            register(AtomKind::InterpolateEnd, end);
        }
    }

    /// Do an initial pass on a vector of lines.
    ///
    /// Note that this will overwrite any existing information,
    /// use append to add extra lines to the document.
    pub fn run(&mut self, lines: &[String]) {
        self.atoms.resize_with(lines.len(), Vec::new);
        let mut mapping = Vec::new();
        for (line, atoms) in lines.iter().zip(&mut self.atoms) {
            Self::atomize_into(&self.atom_def, self.tab_width, line, atoms, &mut mapping);
        }
        self.tokenize();
    }

    /// Appends a line to the highlighter.
    pub fn append(&mut self, line: &str) {
        // Atomize this line
        self.atoms.push(self.atomize(line));
        self.line_ref.push(vec![]);
        let mut used = self.tokens.len();
        self.tokenize_line(self.atoms.len() - 1, &mut used);
    }

    /// Once you have called the run or append methods, you can use this function
    /// to retrieve individual lines by providing the original line text and the y index.
    ///
    /// # Example
    /// ```
    /// use synoptic::Highlighter;
    /// let mut highlighter = Highlighter::new(4); // Tab ('\t') has a display width of 4
    /// highlighter.keyword("kw", "keyword"); // All occurances of "keyword" will be classed as a token of "kw"
    /// highlighter.run(&[
    ///     "this is a keyword".to_string(),
    ///     "second line!".to_string()
    /// ]);
    /// // Get the TokOpt for the first line
    /// highlighter.line(0, "this is a keyword");
    /// // Get the TokOpt for the second line
    /// highlighter.line(1, "second line!");
    /// ```
    pub fn line(&self, y: usize, line: &str) -> Vec<TokOpt> {
        let expanded;
        let line = if line.contains('\t') {
            const SPACES: &str = "                ";
            let padding;
            let spaces = if let Some(spaces) = SPACES.get(..self.tab_width) {
                spaces
            } else {
                padding = " ".repeat(self.tab_width);
                &padding
            };
            expanded = line.replace('\t', spaces);
            &expanded
        } else {
            line
        };
        let references = &self.line_ref[y];
        if references.is_empty() {
            return if line.is_empty() {
                Vec::new()
            } else {
                vec![TokOpt::None(line.to_owned())]
            };
        }
        // Each highlighted span can have an unhighlighted span before it.
        let mut result = Vec::with_capacity(references.len() * 2 + 1);
        let ascii = line.is_ascii();
        let mut remaining = line;
        let mut cursor = 0;

        for &token in references {
            let (name, start, end) = match &self.tokens[token] {
                TokenRef::Keyword { name, atom } => {
                    let range = &self.atoms[atom.y][atom.x].x;
                    (name, range.start, range.end)
                }
                TokenRef::Bounded { name, start, end } => {
                    let start = if start.y == y {
                        self.atoms[y][start.x].x.start
                    } else {
                        0
                    };
                    let end = end
                        .as_ref()
                        .filter(|end| end.y == y)
                        .map_or(usize::MAX, |end| self.atoms[y][end.x].x.end);
                    (name, start, end)
                }
            };
            if start > cursor {
                let plain = take_prefix(&mut remaining, start - cursor, ascii);
                if !plain.is_empty() {
                    result.push(TokOpt::None(plain.to_owned()));
                }
            }
            let text = take_prefix(&mut remaining, end - start, ascii);
            if !text.is_empty() {
                result.push(TokOpt::Some(text.to_owned(), name.clone()));
            }
            cursor = end;
        }
        if !remaining.is_empty() {
            result.push(TokOpt::None(remaining.to_owned()));
        }
        result
    }

    /// Whenever a character is deleted or inserted on a line,
    /// call this function to update any tokens.
    pub fn edit(&mut self, y: usize, line: &str) {
        Self::atomize_into(
            &self.atom_def,
            self.tab_width,
            line,
            &mut self.edit_atoms,
            &mut Vec::new(),
        );
        std::mem::swap(&mut self.atoms[y], &mut self.edit_atoms);
        let old_atoms = &self.edit_atoms;
        let new_atoms = &self.atoms[y];

        // Token references survive shifts as long as the same atoms are selected.
        let mut moved = false;
        let same_atoms = old_atoms.len() == new_atoms.len()
            && old_atoms.iter().zip(new_atoms).all(|(old, new)| {
                moved |= old.x != new.x;
                old.kind == new.kind
                    && old.tok == new.tok
                    && old.backslashed == new.backslashed
                    && old.name == new.name
            });
        let changed =
            !same_atoms || (moved && (has_overlaps(old_atoms) || has_overlaps(new_atoms)));
        // Keep the allocation for the next edit, without retaining the old line's atoms.
        self.edit_atoms.clear();
        if changed {
            self.retokenize_edit(y);
        }
    }

    /// Whenever a line is inserted into the document,
    /// call this function to update any tokens.
    pub fn insert_line(&mut self, y: usize, line: &str) {
        self.atoms.insert(y, self.atomize(line));
        self.tokenize();
    }

    /// Whenever a line is removed from a document,
    /// call this function to update any tokens.
    pub fn remove_line(&mut self, y: usize) {
        self.atoms.remove(y);
        self.tokenize();
    }

    /// This process will turn a line into a vector of atoms
    fn atomize(&self, line: &str) -> Vec<Atom> {
        let mut atoms = Vec::new();
        Self::atomize_into(
            &self.atom_def,
            self.tab_width,
            line,
            &mut atoms,
            &mut Vec::new(),
        );
        atoms
    }

    // Reuses the output and offset buffers while applying rules in registration order.
    fn atomize_into(
        definitions: &[AtomDef],
        tab_width: usize,
        line: &str,
        atoms: &mut Vec<Atom>,
        mapping: &mut Vec<usize>,
    ) {
        if line.is_empty() {
            atoms.clear();
            return;
        }
        let direct_offsets = line.is_ascii() && (tab_width == 1 || !line.contains('\t'));
        let mut mapped = false;
        let mut used = 0;
        for def in definitions {
            let add = |matched: regex::Match<'_>| {
                if matched.is_empty() {
                    return;
                }
                let x = if direct_offsets {
                    matched.range()
                } else {
                    if !mapped {
                        fill_byte_columns(line, tab_width, mapping);
                        mapped = true;
                    }
                    mapping[matched.start()]..mapping[matched.end()]
                };
                if x.is_empty() {
                    return;
                }
                // Escape detection uses source bytes, before tab expansion.
                let backslashes = line.as_bytes()[..matched.start()]
                    .iter()
                    .rev()
                    .take_while(|&&byte| byte == b'\\')
                    .count();
                let backslashed = backslashes % 2 != 0;
                // A repeated full pass can reuse both the atom slot and its name buffer.
                if let Some(atom) = atoms.get_mut(used) {
                    atom.name.clone_from(&def.name);
                    atom.kind = def.kind.clone();
                    atom.tok = def.tok;
                    atom.x = x;
                    atom.backslashed = backslashed;
                } else {
                    atoms.push(Atom {
                        name: def.name.clone(),
                        kind: def.kind.clone(),
                        tok: def.tok,
                        x,
                        backslashed,
                    });
                }
                used += 1;
            };
            if def.exp.captures_len() == 1 {
                def.exp.find_iter(line).for_each(add);
            } else {
                regex_matches(&def.exp, line).for_each(add);
            }
        }
        atoms.truncate(used);
        // Keep registration order for matches starting at the same position.
        atoms.sort_by_key(|atom| atom.x.start);
    }

    // Rebuilds token indices and line checkpoints after a full run or a line splice.
    fn tokenize(&mut self) {
        self.line_starts.clear();
        self.line_starts.reserve(self.atoms.len());
        self.tokenize_state = TokenizeState::Plain;
        self.line_ref.resize_with(self.atoms.len(), Vec::new);
        let mut used = 0;
        for y in 0..self.atoms.len() {
            self.tokenize_line(y, &mut used);
        }
        self.tokens.truncate(used);
    }

    // Rebuilds from the edited line and keeps any suffix with an unchanged incoming state.
    fn retokenize_edit(&mut self, y: usize) {
        let start = self.line_starts[y];
        let mut state = start.state;
        let mut tokens = Vec::new();
        let mut first_token = start.tokens;
        if matches!(state, TokenizeState::Bounded(_)) {
            // Include the open segment so its end can move without invalidating earlier references.
            first_token -= 1;
            let mut open = self.tokens[first_token].clone();
            if let TokenRef::Bounded { end, .. } = &mut open {
                *end = None;
            }
            tokens.push(open);
        }

        let mut used = tokens.len();
        let mut next = y;
        while next < self.atoms.len() {
            self.line_starts[next] = LineStart {
                state,
                tokens: first_token + tokens.len(),
            };
            let references = &mut self.line_ref[next];
            tokenize_atoms(
                next,
                &self.atoms[next],
                &self.bounded_def,
                &mut state,
                &mut tokens,
                &mut used,
                references,
            );
            references.iter_mut().for_each(|id| *id += first_token);
            next += 1;

            if let Some(boundary) = self
                .line_starts
                .get(next)
                .filter(|start| start.state == state)
            {
                // The retained suffix closes the new open segment at the same delimiter.
                if matches!(state, TokenizeState::Bounded(_)) {
                    let TokenRef::Bounded { end: old_end, .. } = &self.tokens[boundary.tokens - 1]
                    else {
                        unreachable!("the old bounded state must have an open segment");
                    };
                    let TokenRef::Bounded { end, .. } = &mut tokens[used - 1] else {
                        unreachable!("the new bounded state must have an open segment");
                    };
                    end.clone_from(old_end);
                }
                break;
            }
        }

        let end_token = self
            .line_starts
            .get(next)
            .map_or(self.tokens.len(), |end| end.tokens);
        if next == self.atoms.len() {
            self.tokenize_state = state;
        }
        let old_count = end_token - first_token;
        let new_count = tokens.len();
        self.tokens.splice(first_token..end_token, tokens);
        // Token indices in retained lines shift only when the replacement changes the count.
        if new_count != old_count {
            // A retained bounded segment can be referenced one slot before the boundary.
            // Apply the signed shift in one step so that this index cannot underflow.
            let shift = new_count.wrapping_sub(old_count);
            for references in &mut self.line_ref[next..] {
                for id in references {
                    *id = id.wrapping_add(shift);
                }
            }
            for start in &mut self.line_starts[next..] {
                start.tokens = start.tokens.wrapping_add(shift);
            }
        }
    }

    // Records the incoming state, then updates tokens and references for this line.
    fn tokenize_line(&mut self, y: usize, used: &mut usize) {
        self.line_starts.push(LineStart {
            state: self.tokenize_state,
            tokens: *used,
        });
        tokenize_atoms(
            y,
            &self.atoms[y],
            &self.bounded_def,
            &mut self.tokenize_state,
            &mut self.tokens,
            used,
            &mut self.line_ref[y],
        );
    }
}

// Resolves overlaps and advances the bounded-token state across a line of sorted atoms.
fn tokenize_atoms(
    y: usize,
    atoms: &[Atom],
    bounded_def: &[BoundedDef],
    state: &mut TokenizeState,
    tokens: &mut Vec<TokenRef>,
    used: &mut usize,
    line_ref: &mut Vec<usize>,
) {
    use AtomKind::*;
    use TokenizeState::*;

    line_ref.clear();
    if matches!(*state, Bounded(_)) {
        line_ref.push(*used - 1);
    }

    let mut at_x = 0;
    for (x, atom) in atoms.iter().enumerate() {
        if atom.x.start < at_x
            || (atom.backslashed && atom.tok.is_some_and(|id| bounded_def[id].escapable))
        {
            continue;
        }
        let loc = Loc { y, x };
        let token = match (*state, &atom.kind, atom.tok) {
            (Plain | Interpolation(_), Keyword, _) => TokenRef::Keyword {
                name: take_token_name(tokens.get_mut(*used), &atom.name),
                atom: loc,
            },
            (Plain, Start | Hybrid, Some(id)) | (Interpolation(id), InterpolateEnd, Some(_))
                if atom.tok == Some(id) =>
            {
                *state = Bounded(id);
                TokenRef::Bounded {
                    name: take_token_name(tokens.get_mut(*used), &atom.name),
                    start: loc,
                    end: None,
                }
            }
            (Bounded(id), End | Hybrid | InterpolateStart, Some(delimiter)) if id == delimiter => {
                let Some(TokenRef::Bounded { end, .. }) = tokens.get_mut(*used - 1) else {
                    unreachable!("an active bounded token must have an open segment");
                };
                *end = Some(loc);
                *state = if atom.kind == InterpolateStart {
                    Interpolation(id)
                } else {
                    Plain
                };
                at_x = atom.x.end;
                continue;
            }
            _ => continue,
        };
        line_ref.push(*used);
        if let Some(slot) = tokens.get_mut(*used) {
            *slot = token;
        } else {
            tokens.push(token);
        }
        *used += 1;
        at_x = atom.x.end;
    }
}

// Takes the old name buffer when a full pass replaces an existing token slot.
fn take_token_name(slot: Option<&mut TokenRef>, name: &str) -> String {
    let Some(TokenRef::Keyword { name: buffer, .. } | TokenRef::Bounded { name: buffer, .. }) =
        slot
    else {
        return name.to_owned();
    };
    buffer.clear();
    buffer.push_str(name);
    std::mem::take(buffer)
}
// Maps UTF-8 character boundaries to offsets in the tab-expanded line.
fn fill_byte_columns(line: &str, tab_width: usize, offsets: &mut Vec<usize>) {
    offsets.resize(line.len() + 1, 0);
    let mut column = 0;
    for (byte, ch) in line.char_indices() {
        offsets[byte] = column;
        column += if ch == '\t' { tab_width } else { 1 };
    }
    offsets[line.len()] = column;
}

// Move through the original UTF-8 by character count, copying each span as a slice.
fn take_prefix<'a>(text: &mut &'a str, count: usize, ascii: bool) -> &'a str {
    let byte = if ascii || count >= text.len() {
        count.min(text.len())
    } else {
        text.char_indices()
            .nth(count)
            .map_or(text.len(), |(byte, _)| byte)
    };
    let (prefix, rest) = text.split_at(byte);
    *text = rest;
    prefix
}

// Sorted starts make adjacent pairs sufficient to detect an overlap.
fn has_overlaps(atoms: &[Atom]) -> bool {
    atoms.windows(2).any(|pair| pair[0].x.end > pair[1].x.start)
}

/// Finds regex matches and returns their character ranges after tab expansion.
/// Uses the last participating capture group, or the whole match.
pub fn find_all(exp: &Regex, target: &str, tab_width: usize) -> Vec<Range<usize>> {
    let direct_offsets = target.is_ascii() && (tab_width == 1 || !target.contains('\t'));
    let mut mapping = Vec::new();
    let range = |matched: regex::Match<'_>| {
        if direct_offsets {
            matched.range()
        } else {
            if mapping.is_empty() {
                fill_byte_columns(target, tab_width, &mut mapping);
            }
            mapping[matched.start()]..mapping[matched.end()]
        }
    };
    if exp.captures_len() == 1 {
        exp.find_iter(target).map(range).collect()
    } else {
        regex_matches(exp, target).map(range).collect()
    }
}

// Uses the highest-numbered participating capture, falling back to the whole match.
fn regex_matches<'a>(exp: &'a Regex, target: &'a str) -> impl Iterator<Item = regex::Match<'a>> {
    exp.captures_iter(target).filter_map(|captures| {
        (0..captures.len())
            .rev()
            .find_map(|group| captures.get(group))
    })
}

/// Maps UTF-8 byte offsets to character offsets after tab expansion.
pub fn create_mapping(
    target: &str,
    tab_width: usize,
) -> HashMap<usize, usize, BuildHasherDefault<NoHashHasher<usize>>> {
    let mut result: HashMap<usize, usize, BuildHasherDefault<NoHashHasher<usize>>> =
        HashMap::with_capacity_and_hasher(target.len(), BuildHasherDefault::default());
    result.insert(0, 0);
    let mut acc_byte = 0;
    let mut acc_char = 0;
    for c in target.chars() {
        acc_byte += c.len_utf8();
        acc_char += if c == '\t' { tab_width } else { 1 };
        result.insert(acc_byte, acc_char);
    }
    result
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

/// Creates a highlighter for a case-insensitive file extension.
/// Unknown extensions get a highlighter with no rules.
pub fn from_extension(ext: &str, tab_width: usize) -> Option<Highlighter> {
    let mut result = match ext.to_lowercase().as_str() {
        "rs" => rust_syntax_highlighter().to_owned(),
        "asm" | "s" => asm_syntax_highlighter().to_owned(),
        "py" | "pyw" => python_syntax_highlighter().to_owned(),
        "rb" | "ruby" => ruby_syntax_highlighter().to_owned(),
        "cgi" | "pm" => cgi_syntax_highlighter().to_owned(),
        "lua" => lua_syntax_highlighter().to_owned(),
        "r" | "rproj" => r_syntax_highlighter().to_owned(),
        "go" => go_syntax_highlighter().to_owned(),
        "js" => js_syntax_highlighter().to_owned(),
        "ts" | "tsx" => ts_syntax_highlighter().to_owned(),
        "dart" => dart_syntax_highlighter().to_owned(),
        "c" | "h" => c_syntax_highlighter().to_owned(),
        "cpp" | "hpp" | "c++" | "cxx" | "cc" => cpp_syntax_highlighter().to_owned(),
        "cs" | "csproj" => cs_syntax_highlighter().to_owned(),
        "swift" => swift_syntax_highlighter().to_owned(),
        "json" => json_syntax_highlighter().to_owned(),
        "kt" => kotlin_syntax_highlighter().to_owned(),
        "class" | "java" => java_syntax_highlighter().to_owned(),
        "vb" => vb_syntax_highlighter().to_owned(),
        "m" => m_syntax_highlighter().to_owned(),
        "php" => php_syntax_highlighter().to_owned(),
        "scala" => scala_syntax_highlighter().to_owned(),
        "pl" | "prolog" => prolog_syntax_highlighter().to_owned(),
        "hs" => haskell_syntax_highlighter().to_owned(),
        "css" => css_syntax_highlighter().to_owned(),
        "html" | "htm" | "xhtml" => html_syntax_highlighter().to_owned(),
        "md" | "markdown" => markdown_syntax_highlighter().to_owned(),
        "toml" => toml_syntax_highlighter().to_owned(),
        "yaml" | "yml" => yaml_syntax_highlighter().to_owned(),
        "csv" => csv_syntax_highlighter().to_owned(),
        "sh" | "bash" | "bash_profile" | "bashrc" => shell_syntax_highlighter().to_owned(),
        "sql" | "sqlproj" => sql_syntax_highlighter().to_owned(),
        "xml" => xml_syntax_highlighter().to_owned(),
        "nu" => nushell_syntax_highlighter().to_owned(),
        "tex" => tex_syntax_highlighter().to_owned(),
        "diff" => diff_syntax_highlighter().to_owned(),
        _ => Highlighter::new(tab_width),
    };
    result.tab_width = tab_width;
    Some(result)
}

// Highlights the tag name without its opening markup.
fn add_html_keywords(h: &mut Highlighter, kw: &[&str]) {
    h.keyword("keyword", &format!(r"(?:<|</|<!)({})\b", kw.join("|")));
}

// Registers keyword alternatives that can match inside longer text.
fn add_keywords_no_boundary(h: &mut Highlighter, kw: &[&str]) {
    h.keyword("keyword", &format!(r"(?:{})", kw.join("|")));
}

// Registers keyword alternatives with word boundaries.
fn add_keywords(h: &mut Highlighter, kw: &[&str]) {
    h.keyword("keyword", &format!(r"\b(?:{})\b", kw.join("|")));
}

// Registers the supplied forms and their uppercase equivalents.
fn add_keywords_case_indep(h: &mut Highlighter, kw: &[&str]) {
    h.keyword("keyword", &format!(r"\b(?:{})\b", kw.join("|")));
    h.keyword(
        "keyword",
        &format!(
            r"\b(?:{})\b",
            kw.iter()
                .map(|x| x.to_uppercase())
                .collect::<Vec<_>>()
                .join("|")
        ),
    );
}

// Combines rules of one kind while preserving alternative priority.
fn bulk_add(h: &mut Highlighter, name: &str, kw: &[&str]) {
    h.keyword(name, &format!(r"(?:{})", kw.join("|")));
}

// Built-in rule sets compile on first use and share compiled regexes across clones.
fn rust_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "r#\"", "\"#", true);
        result.bounded("string", "r\"", "\"", true);
        result.bounded("string", "#\"", "\"#", true);
        result.bounded("string", "\"", "\"", true);
        result.bounded("attribute", r"\#\[", r"\]", false);
        result.bounded("attribute", r"\#!\[", r"\]", false);
        result.keyword("namespace", "([a-z_][A-Za-z0-9_]*)::");
        add_keywords(&mut result, &[
            "as", "break", "const", "continue", "char", "crate", "else", "enum", "extern",
            "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
            "pub", "ref", "return", "self", "static", "struct", "super", "trait", "type",
            "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become",
            "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual",
            "yield", "try", "'static", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16",
            "i32", "i64", "i128", "isize", "f32", "f64", "String", "Vec", "str", "Some",
            "bool", "None", "Box", "Result", "Option", "Ok", "Err", "Self", "std",
        ]);
        bulk_add(&mut result, "operator", &[
            "&&", r"\|\|", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=",
            "\\-=", "\\*=", "\\\\=", "==", "!=", "\\?", ">=", "<=", "<", ">", "!",
        ]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "digit", &["\\b(\\d+.\\d+|\\d+)", "\\b(\\d+.\\d+(?:f32|f64))"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "fn\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "fn\\s+([a-z_][A-Za-z0-9_]*)\\s*<.*>\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "struct", &[
            "(?:trait|enum|struct|impl)\\s+([A-Z][A-Za-z0-9_]*)\\s*",
            "impl(?:<.*?>|)\\s+([A-Z][A-Za-z0-9_]*)",
            "([A-Z][A-Za-z0-9_]*)::",
            "([A-Z][A-Za-z0-9_]*)\\s*\\(",
            "impl.*for\\s+([A-Z][A-Za-z0-9_]*)",
            "::\\s*([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "macro", &["\\b([a-z_][a-zA-Z0-9_]*!)", "(\\$[a-z_][A-Za-z0-9_]*)"]);
        bulk_add(&mut result, "reference", &[
            "&", "&str", "&mut", "&self", "&i8", "&i16", "&i32", "&i64", "&i128", "&isize",
            "&u8", "&u16", "&u32", "&u64", "&u128", "&usize", "&f32", "&f64",
        ]);
        result
    })
}

fn asm_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("function", "([a-zA-Z_]+)\\:$");
        result.keyword("comment", "(;.*)$");
        result.keyword("digit", "\\b((?:0x)?\\d+.\\d+|\\d+)");
        result.bounded("string", "\"", "\"", true);
        add_keywords_case_indep(
            &mut result,
            &[
                "mov", "add", "sub", "jmp", "call", "ret", "bss", "data", "text", "section",
                "globl", "extern", "db", "eax", "ebx", "ecx", "edx", "esp", "ebp", "int", "xor",
                "imul", "inc", "jle", "cmp", "global", "section", "resb",
            ],
        );
        result
    })
}

fn python_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "(#.*)$");
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded("string", "\'\'\'", "\'\'\'", true);
        result.bounded("string", "b\"", "\"", true);
        result.bounded("string", "r\"", "\"", true);
        result.bounded_interp("string", "f\"", "\"", "\\{", "\\}", true);
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "b\'", "\'", true);
        result.bounded("string", "r\'", "\'", true);
        result.bounded_interp("string", "f\'", "\'", "\\{", "\\}", true);
        result.bounded("string", "\'", "\'", true);
        add_keywords(&mut result, &[
            "and", "as", "assert", "break", "class", "continue", "def", "del", "elif", "else", "except",
            "exec", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "not",
            "or", "pass", "print", "raise", "return", "try", "while", "with", "yield", "str", "bool",
            "int", "tuple", "list", "dict", "tuple", "len", "None", "input", "type", "set", "range",
            "enumerate", "open", "iter", "min", "max", "dir", "self", "isinstance", "help", "next",
            "super", "match", "case",
        ]);
        result.keyword("attribute", "@.*$");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(\s//\s)", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)",
        ]);
        bulk_add(&mut result, "boolean", &["\\b(True)\\b", "\\b(False)\\b"]);
        bulk_add(&mut result, "function", &[
            "def\\s+([a-z_][A-Za-z0-9_]*)",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn ruby_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "(#.*)$");
        result.bounded("comment", "=begin", "=end", false);
        result.bounded_interp("string", "\"", "\"", "#\\{", "\\}", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("string", r"(\:[a-zA-Z_]+)");
        add_keywords(&mut result, &[
            "__ENCODING__", "__LINE__", "__FILE__", "BEGIN", "END", "alias", "and", "begin", "break",
            "case", "class", "def", "defined?", "do", "else", "elsif", "end", "ensure", "for", "if",
            "in", "module", "next", "nil", "not", "or", "redo", "rescue", "retry", "return", "self",
            "super", "then", "undef", "unless", "until", "when", "while", "yield", "extend", "include",
            "attr_reader", "attr_writer", "attr_accessor",
        ]);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "operator", &[
            "!!", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=",
            "==", "!=", "\\?", ">=", "<=", "<", ">", "&&", "\\|\\|", "!", "&", "\\|", "\\^",
            "%",
        ]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "def\\s+([a-z_][A-Za-z0-9_]*)",
            "^\\s*([a-z_][A-Za-z0-9_]*)\\s+[^=]",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn cgi_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "(#.*)$");
        result.bounded_interp("string", "\"", "\"", "#\\{", "\\}", true);
        result.bounded("string", "(?:m|s)/", "/", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("string", r"(\:[a-zA-Z_]+)");
        add_keywords(&mut result, &[
            "if", "else", "elsif", "unless", "while", "for", "foreach", "until", "do", "next",
            "last", "goto", "return", "sub", "my", "local", "our", "package", "use", "require",
            "import", "undef", "and", "or", "not", "eq", "ne", "lt", "le", "gt", "ge", "cmp",
            "qw", "scalar", "array", "hash", "undef", "undef", "ref", "bless", "glob", "filehandle",
            "code", "regexp", "integer", "float", "string", "boolean", "reference", "die",
        ]);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)");
        bulk_add(&mut result, "operator", &[
            "!!", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=",
            "==", "!=", "\\?", ">=", "<=", "<", ">", "\\$","&&", "\\|\\|", "!", "&", "\\|",
            "\\^", "(?:\\\\)?%", "\\\\@",
        ]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "sub\\s+([a-z_][A-Za-z0-9_]*)",
            "^\\s*([a-z_][A-Za-z0-9_]*)\\s+[^=]",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn lua_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"--\[\[", r"\]\]--", false);
        result.keyword("comment", "(--.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.bounded("string", "\\[\\[", "\\]\\]", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)",
            r"(\+=)", r"(\-=)", r"(\*=)", r"(\\=)", r"(\.\.)", r"(==)", r"(~=)",
            r"(>=)", r"(<=)", r"(<)", r"(>)", r"(#)", r"(<<)", r"(>>)", r"\b(and)\b",
            r"\b(or)\b", r"\b(not)\b",
        ]);
        add_keywords(&mut result, &[
            "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
            "local", "nil", "repeat", "return", "then", "true", "until", "while", "self",
        ]);
        result
    })
}

fn r_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "(#.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        bulk_add(&mut result, "boolean", &["\\b(FALSE)\\b", "\\b(TRUE)\\b"]);
        add_keywords(&mut result, &[
            "if", "else", "repeat", "while", "function", "for", "in", "next", "break", "TRUE",
            "FALSE", "NULL", "Inf", "NaN", "NA", "NA_integer_", "NA_real_", "NA_complex_",
            "NA_character_", r"\.\.\.",
        ]);
        result.keyword("attribute", "@.*$");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "operator", &[
            r"<-", r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(\s//\s)", r"(&)", r"(%)",
            r"(\+=)", r"(\-=)", r"(\*=)", r"(\\=)", r"(\$)", r"(|)", r"(==)", r"(!=)", r"(>=)",
            r"(<=)", r"(<)", r"(>)", r"(\?)",
        ]);
        bulk_add(&mut result, "function", &[
            "def\\s+([a-z_][A-Za-z0-9_]*)",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn go_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "`", "`", true);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        add_keywords(&mut result, &[
            "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough",
            "for", "func", "go", "goto", "if", "import", "interface", "map", "package", "range",
            "return", "select", "struct", "switch", "type", "var", "bool", "byte", "complex64", "complex128",
            "error", "float32", "float64", "int", "int8", "int16", "int32", "int64", "rune", "string",
        ]);
        bulk_add(&mut result, "operator", &[
            ":=", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=",
            "==", "!=", "\\?", ">=", "<=", "<", ">",
        ]);
        bulk_add(&mut result, "digit", &["\\b(\\d+.\\d+|\\d+)", "\\b(\\d+.\\d+(?:f32|f64))"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "func\\s+([A-Za-z0-9_]+)\\s*\\(",
            "\\.([A-Za-z0-9_]+)\\s*\\(",
            "([A-Za-z0-9_]+)\\s*\\(",
        ]);
        bulk_add(&mut result, "reference", &["&"]);
        result
    })
}

fn js_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "//.*$");
        result.bounded("string", "r\"", "\"", true);
        result.bounded("string", "f\"", "\"", true);
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "r\'", "\'", true);
        result.bounded("string", "f\'", "\'", true);
        result.bounded("string", "\'", "\'", true);
        result.bounded_interp("string", "r`", "`", "\\$\\{", "\\}", true);
        result.bounded_interp("string", "f`", "`", "\\$\\{", "\\}", true);
        result.bounded_interp("string", "`", "`", "\\$\\{", "\\}", true);
        result.bounded("string", "/", "/", true);
        add_keywords(&mut result, &[
            "abstract", "arguments", "await", "boolean", "break", "byte", "case", "catch", "char",
            "class", "const", "continue", "debugger", "default", "delete", "do", "double", "else",
            "enum", "eval", "export", "extends", "final", "finally", "float", "for", "of", "function",
            "goto", "if", "implements", "import", "in", "instanceof", "int", "interface", "let", "long",
            "native", "new", "null", "package", "private", "protected", "public", "return", "short",
            "static", "super", "switch", "synchronized", "this", "throw", "throws", "transient", "try",
            "typeof", "var", "void", "volatile", "console", "while", "with", "yield", "undefined", "NaN",
            "-Infinity", "Infinity",
        ]);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "function\\s+([a-z_][A-Za-z0-9_]*)",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)",
            r"(>)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        result
    })
}

fn ts_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "//.*$");
        result.bounded("string", "r\"", "\"", true);
        result.bounded("string", "f\"", "\"", true);
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "r\'", "\'", true);
        result.bounded("string", "f\'", "\'", true);
        result.bounded("string", "\'", "\'", true);
        result.bounded_interp("string", "r`", "`", "\\$\\{", "\\}", true);
        result.bounded_interp("string", "f`", "`", "\\$\\{", "\\}", true);
        result.bounded_interp("string", "`", "`", "\\$\\{", "\\}", true);
        result.bounded("string", "/", "/", true);
        add_keywords(&mut result, &[
            "abstract", "any", "as", "asserts", "boolean", "break", "case", "catch", "class", "const", "constructor",
            "continue", "debugger", "declare", "default", "delete", "do", "else", "enum", "export", "extends", "false",
            "finally", "for", "from", "function", "get", "if", "implements", "import", "in", "infer", "instanceof",
            "interface", "is", "keyof", "let", "module", "namespace", "never", "new", "null", "number", "object", "package",
            "private", "protected", "public", "readonly", "require", "global", "return", "set", "static", "string",
            "super", "switch", "symbol", "this", "throw", "true", "try", "type", "typeof", "undefined", "unique", "unknown",
            "var", "void", "while", "with", "yield",
        ]);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "function\\s+([a-z_][A-Za-z0-9_]*)",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        result
    })
}

fn dart_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "//.*$");
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded("string", "\'\'\'", "\'\'\'", true);
        result.bounded_interp("string", "\"", "\"", "\\$\\{", "\\}", true);
        result.bounded("string", "\'", "\'", true);
        add_keywords(&mut result, &[
            "abstract", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "covariant", "default",
            "deferred", "do", "dynamic", "else", "enum", "export", "extends", "extension", "external", "factory", "false", "final", "finally",
            "for", "Function", "get", "hide", "if", "implements", "import", "in", "inout", "interface", "is", "late", "library", "mixin",
            "new", "null", "on", "operator", "out", "part", "required", "rethrow", "return", "set", "show", "static", "super", "switch",
            "sync", "this", "throw", "true", "try", "typedef", "var", "void", "while", "with", "yield", "int", "double", "num", "string",
        ]);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]+)");
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "\\b([a-z_][A-Za-z0-9_]*)(?:<[A-Za-z_]*>)?\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", "~/", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)",
            r"(>)", "\\?", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", "\\?\\?",
        ]);
        result
    })
}

fn c_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        add_keywords(&mut result, &[
            "auto", "break", "case", "char", "const", "continue", "default", "do", "double",
            "else", "enum", "extern", "float", "for", "goto", "if", "int", "long", "register",
            "return", "short", "signed", "sizeof", "static", "struct", "switch", "typedef",
            "union", "unsigned", "void", "volatile", "while", "printf", "fscanf", "scanf",
            "fputsf", "exit", "stderr", "malloc", "calloc", "bool", "realloc", "free",
            "strlen", "size_t",
        ]);
        result.keyword("struct", "\\}\\s+([A-Za-z0-9_]+)\\s*");
        result.keyword("attribute", "^\\s*(#.*?)\\s");
        result.keyword("header", "(<.*?>)");
        bulk_add(&mut result, "digit", &["\\b(\\d+.\\d+|\\d+)", "\\b(\\d+.\\d+(?:f|))"]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "(int|bool|void|char|double|long|short|size_t)\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)",
            r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        result
    })
}

fn cpp_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        add_keywords(&mut result, &[
            "alignas", "alignof", "and", "and_eq", "asm", "auto", "bitand", "bitor", "bool", "break", "case",
            "catch", "char", "char8_t", "char16_t", "char32_t", "class", "compl", "concept", "const", "consteval", "constexpr",
            "constinit", "const_cast", "continue", "co_await", "co_return", "co_yield", "decltype", "default",
            "delete", "do", "double", "dynamic_cast", "else", "enum", "explicit", "export", "extern", "false", "float",
            "for", "friend", "goto", "if", "inline", "int", "long", "mutable", "namespace", "new", "noexcept", "not", "not_eq",
            "nullptr", "operator", "or", "or_eq", "private", "protected", "public", "register", "reinterpret_cast", "requires", "return",
            "short", "signed", "sizeof", "static", "static_assert", "static_cast", "struct", "switch", "template", "this",
            "thread_local", "throw", "true", "try", "typedef", "typeid", "typename", "union", "unsigned", "using", "virtual",
            "void", "volatile", "wchar_t", "while", "xor", "xor_eq", "std", "string",
        ]);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)");
        result.keyword("attribute", "^\\s*(#[a-zA-Z_]+)\\s*");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)",
            r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(|)", r"(&)", r"(^)", r"(~)",
        ]);
        result.keyword("header", "(<.*?>)");
        bulk_add(&mut result, "digit", &["\\b(\\d+.\\d+|\\d+)", "\\b(\\d+.\\d+(?:f|))"]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "(int|bool|void|char|double|long|short|size_t)\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        result
    })
}

fn cs_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        add_keywords(&mut result, &[
            "abstract", "as", "base", "bool", "break", "byte", "case", "catch", "char", "checked",
            "class", "const", "continue", "decimal", "default", "delegate", "do", "double", "else",
            "enum", "event", "explicit", "extern", "false", "finally", "fixed", "float", "for",
            "foreach", "goto", "if", "implicit", "in", "int", "interface", "internal", "is", "lock",
            "long", "namespace", "new", "null", "object", "operator", "out", "override", "params",
            "private", "protected", "public", "readonly", "ref", "return", "sbyte", "sealed",
            "short", "sizeof", "stackalloc", "static", "string", "struct", "switch", "this", "throw",
            "true", "try", "typeof", "uint", "ulong", "unchecked", "unsafe", "ushort", "using",
            "using", "static", "virtual", "void", "volatile", "while", "add", "alias", "ascending", "async",
            "await", "by", "descending", "dynamic", "equals", "from", "get", "global", "group",
            "into", "join", "let", "nameof", "on", "orderby", "partial", "remove", "select", "set",
            "unmanaged", "value", "var", "when", "where", "with", "yield",
        ]);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)",
            r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(|)", r"(&)", r"(^)", r"(~)",
        ]);
        bulk_add(&mut result, "digit", &["\\b(\\d+.\\d+|\\d+)", "\\b(\\d+.\\d+(?:f|m|))"]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "(int|bool|void|char|double|long|short|size_t)\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        result
    })
}

fn swift_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded_interp("string", "#\"", "\"#", "\\\\#?\\(", "\\)", true);
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded_interp("string", "\"", "\"", "\\\\\\(", "\\)", true);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        add_keywords(&mut result, &[
            "associatedtype", "class", "deinit", "enum", "extension", "fileprivate", "func",
            "import", "init", "inout", "internal", "let", "open", "operator", "private",
            "protocol", "public", "static", "struct", "subscript", "typealias", "var", "break",
            "case", "continue", "default", "defer", "do", "else", "fallthrough", "for", "guard",
            "if", "in", "repeat", "return", "switch", "where", "while", "as", "catch", "throw",
            "try", "Any", "false", "is", "nil", "super", "self", "Self", "true", "associativity",
            "convenience", "dynamic", "didSet", "final", "get", "infix", "indirect", "lazy", "left",
            "mutating", "none", "nonmutating", "optional", "override", "postfix", "precedence", "prefix",
            "Protocol", "required", "right", "set", "Type", "unowned", "weak", "willSet", "Int",
            "String", "Double", "Optional", "endif",
        ]);
        bulk_add(&mut result, "operator", &[
            "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=", "==",
            "!=", "\\?", ">=", "<=", "<", ">", "!",
        ]);
        bulk_add(&mut result, "digit", &["\\b(\\d+.\\d+|\\d+)", "\\b(\\d+.\\d+(?:f32|f64))"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "func\\s+([a-z_][A-Za-z0-9_]*)\\s*(?:\\(|<)",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        result
    })
}

fn json_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"", "\"", true);
        result.keyword("keyword", r"\b(null)\b");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("boolean", "\\b(true|false)\\b");
        result
    })
}

fn kotlin_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded("string", "\"", "\"", true);
        result.keyword("attribute", r"@\w+");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "abstract", "actual", "annotation", "companion", "constructor", "enum", "external", "expect",
            "final", "fun", "inline", "inner", "interface", "internal", "private", "protected", "public",
            "sealed", "suspend", "tailrec", "vararg", "as", "break", "class", "continue", "do", "else",
            "false", "for", "if", "in", "is", "null", "object", "infix", "package", "return", "super", "this",
            "throw", "true", "try", "data", "typealias", "typeof", "val", "when", "while", "var", "operator",
            "override",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\{",
        ]);
        result
    })
}

fn java_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        result.keyword("attribute", r"@\w+");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const", "continue",
            "default", "do", "double", "else", "enum", "extends", "final", "finally", "float", "for", "if", "goto",
            "implements", "import", "instanceof", "int", "interface", "long", "native", "new", "package", "private",
            "protected", "public", "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this",
            "throw", "throws", "transient", "try", "var", "void", "volatile", "while", "null",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn vb_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "('.*)$");
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "function", &["\\b([A-Za-z0-9_\\?!]*)\\s*\\("]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "AddHandler", "AddressOf", "Alias", "And", "AndAlso", "Ansi", "As", "Assembly", "Auto", "Boolean",
            "ByRef", "Byte", "ByVal", "Call", "Case", "Catch", "CBool", "CByte", "CChar", "CDate", "CDec", "CDbl",
            "Char", "CInt", "Class", "CLng", "CObj", "Const", "CShort", "CSng", "CStr", "CType", "Date", "Decimal",
            "Declare", "Default", "Delegate", "Dim", "DirectCast", "Do", "Double", "Each", "Else", "ElseIf", "End",
            "Enum", "Erase", "Error", "Event", "Exit", "False", "Finally", "For", "Friend", "Function", "Get", "GetType",
            "GoSub", "GoTo", "Handles", "If", "Implements", "Imports", "In", "Inherits", "Integer", "Interface",
            "Is", "IsNot", "Let", "Lib", "Like", "Long", "Loop", "Me", "Mod", "Module", "MustInherit", "MustOverride",
            "MyBase", "MyClass", "Namespace", "Narrowing", "New", "Next", "Not", "Nothing", "NotInheritable",
            "NotOverridable", "Object", "Of", "On", "Operator", "Option", "Optional", "Or", "OrElse", "Out", "Overloads",
            "Overridable", "Overrides", "ParamArray", "Partial", "Private", "Property", "Protected", "Public", "RaiseEvent",
            "ReadOnly", "ReDim", "REM", "RemoveHandler", "Resume", "Return", "SByte", "Select", "Set", "Shadows", "Shared",
            "Short", "Single", "Static", "Step", "Stop", "String", "Structure", "Sub", "SyncLock", "Then", "Throw", "To",
            "True", "Try", "TryCast", "TypeOf", "UInteger", "ULong", "UShort", "Using", "Variant", "Wend", "When", "While",
            "Widening", "With", "WithEvents", "WriteOnly", "Xor", "Console",
        ]);
        result
    })
}

fn m_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", "%\\{", "%\\}", true);
        result.keyword("comment", "(%.*)$");
        result.bounded("string", "\'", "\'", true);
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "break", "case", "catch", "classdef", "continue", "else", "elseif", "end", "for", "function",
            "global", "if", "otherwise", "parfor", "persistent", "return", "spmd", "switch", "try", "while",
            "inf", "nan", "int8", "int16", "int32", "int64", "uint8", "uint16", "uint32", "uint64", "single",
            "double", "char", "string", "cell", "struct", "table", "datetime", "properties", "NaN", "max",
            "min", "length", "sort", "sum", "prod", "mode", "median", "mean", "std", "pi", "randi", "randn",
            "rand", "clf", "shg", "close", "path", "addpath", "rmpath", "cd", "grid", "on", "axis", "square",
            "equal", "off", "hold", "help", "doc", "lookfor", "profile", "viewer", "clc", "diary", "ctrl-c", "who",
            "whos", "clear", "load", "format", "short", "long", "bank",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn php_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.keyword("comment", "(#.*)$");
        result.bounded_interp("string", "\"", "\"", "\\{", "\\}", true);
        result.bounded_interp("string", "\"", "\"", "\\$\\{", "\\}", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("boolean", "\\b(true|false|TRUE|FALSE)\\b");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        add_keywords(&mut result, &[
            "__halt_compiler", "abstract", "and", "array", "as", "break", "callable", "case",
            "catch", "class", "clone", "const", "continue", "declare", "default", "die", "do",
            "echo", "else", "elseif", "empty", "enddeclare", "endfor", "endforeach", "endif", 
            "endswitch", "endwhile", "eval", "exit", "extends", "final", "finally", "for", 
            "foreach", "function", "global", "goto", "if", "implements", "include", "include_once",
            "instanceof", "insteadof", "interface", "isset", "list", "namespace", "new", "or",
            "print", "private", "protected", "public", "require", "require_once", "return", "static",
            "switch", "throw", "trait", "try", "unset", "use", "var", "while", "xor",
            "__CLASS__", "__DIR__", "__FILE__", "__FUNCTION__", "__LINE__", "__METHOD__",
            "__NAMESPACE__", "__TRAIT__", "null",
        ]);
        result.keyword("keyword", r"<\?php");
        result.keyword("keyword", r"\?>");
        bulk_add(&mut result, "operator", &[
            r"(->)", r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(\?)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)",
            r"(>)", r"(\$)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(\.)",
        ]);
        result
    })
}

fn scala_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded_interp("string", "f\"", "\"", "\\$\\{", "\\}", true);
        result.bounded_interp("string", "s\"", "\"", "\\$\\{", "\\}", true);
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded("string", "raw\"", "\"", true);
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        result.keyword("boolean", "\\b(true|false)\\b");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)", r"(\*=)", r"(\\=)",
            r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "abstract", "case", "catch", "class", "def", "do", "else", "extends", "false", "final", "finally",
            "for", "forSome", "if", "implicit", "import", "lazy", "macro", "match", "new", "null", "object",
            "override", "package", "private", "protected", "return", "sealed", "super", "this", "throw", "trait",
            "try", "true", "type", "val", "var", "while", "with", "yield", "Boolean", "Byte", "Char", "Double",
            "Float", "Int", "Long", "Short", "String", "Unit", "Any", "AnyVal", "AnyRef", "Nothing", "Null",
            "foreach", "map", "println", "to", "by",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        result
    })
}

fn prolog_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "(\\%.*)$");
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        add_keywords_no_boundary(&mut result, &[
            ":-", "\\,", "\\.", ";", "\\->", "\\+", "=", "is", "not", "fail", "!", "repeat", "call", "cut",
            "assert", "asserta", "assertz", "retract", "abolish", "dynamic", "consult", "listing", "op",
            "assertions", "clauses", "predicate", "query", "rule", "fact", "variable", "atom", "number",
            "list", "compound", "ground", "callable", "atom", "number", "integer", "float", "variable",
            "list", "compound",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(<)", r"(>)",
        ]);
        bulk_add(&mut result, "function", &["\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\("]);
        result
    })
}

fn haskell_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "(\\-\\-.*)$");
        result.bounded("comment", "\\{-", "-\\}", true);
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("boolean", "\\b(True|False)\\b");
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "operator", &[
            "->", "\\$", "`.*`", "<-", "<", ">", "&&", "\\|\\|", "\\\\", "\\:",
            "=", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(/=)", "!", "\\.", "\\|", r"(==)", r"(!=)", r"(>=)",
            r"(<=)", "_", r"(<<)", r"(>>)", r"(!)\S", "\\band\\b", "\\bor\\b", "\\bnot\\b",
        ]);
        add_keywords(&mut result, &[
            "module", "import", "as", "qualified", "hiding", "do", "case", "of", "let", "in", "if", "then", "else",
            "data", "type", "newtype", "deriving", "class", "instance", "where", "foreign", "export", "ccall",
            "stdcall", "capi", "prim", "safe", "unsafe", "otherwise", "head", "tail", "last", "init", "null",
            "length", "return", "map", "filter", "foldl", "foldr", "zip", "zipWith", "take", "drop", "reverse",
            "concat", "concatMap", "maximum", "minimum", "elem", "notElem", "sum", "array", "product", "scanl",
            "scanr", "replicate", "cycle", "repeat", "iterate", "fst", "snd", "id", "Maybe", "Either", "Bool",
            "Char", "String", "putStrLn", "getLine", "Just", "Nothing", "for", "Int", "Integer", "Float",
            "Double", "Ordering", "IO", "Functor", "Applicative", "Monad",
        ]);
        result.keyword("function", "^[a-z][a-zA-Z0-9]*");
        result
    })
}

fn css_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.bounded("string", "\"", "\"", true);
        add_keywords(&mut result, &["from", "to", "rotate", "none"]);
        result.keyword("digit", r"\#[0-9a-fA-F]+");
        result.keyword("digit", "((?:\\d+.\\d+|\\d+)(?:%|deg|px|em|rem)?)");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("attribute", r"\.[a-zA-Z0-9\-]*");
        result.keyword("attribute", r"\:[a-zA-Z0-9\-]*");
        result.keyword("attribute", r"\::[a-zA-Z0-9\-]*");
        result.keyword("attribute", r"@\w+");
        add_keywords(&mut result, &[
            "a", "abbr", "address", "area", "article", "aside", "audio", "b", "base", "bdi", "bdo", "blockquote",
            "body", "br", "button", "canvas", "caption", "cite", "code", "col", "colgroup", "data", "datalist",
            "dd", "del", "details", "dfn", "dialog", "div", "dl", "dt", "em", "embed", "fieldset", "figcaption",
            "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hgroup", "hr",
            "html", "i", "iframe", "img", "input", "ins", "kbd", "label", "legend", "li", "link", "main", "map",
            "mark", "meta", "meter", "nav", "noscript", "object", "ol", "optgroup", "option", "output", "p",
            "param", "picture", "pre", "progress", "q", "rb", "rp", "rt", "rtc", "ruby", "s", "samp", "script",
            "section", "select", "slot", "small", "source", "span", "strong", "style", "sub", "summary", "sup", 
            "table", "tbody", "td", "template", "textarea", "tfoot", "th", "thead", "time", "title", "tr", "track",
            "u", "ul", "var", "video", "wbr", "svg",
        ]);
        add_keywords(&mut result, &[
            "-webkit-touch-callout", "-webkit-user-select", "-moz-user-select", "-ms-user-select",
            "user-select", "transform", "border-radius", "border-right", "border-left", "border-top",
            "border-bottom", "border", "content", "display", "height", "width", "margin-top", "margin-bottom",
            "margin-left", "margin-right", "margin", "pointer-events", "position", "top", "transform-origin",
            "-moz-appearance", "-webkit-appearance", "cursor", "flex-grow", "flex-shrink", "font-size",
            "max-height", "max-width", "min-height", "min-width", "outline", "vertical-align", "background-color", 
            "background-image", "background-position", "background-repeat", "background-size", "background",
            "animation", "border-(?:left|right|top|bottom)-color", "border-(?:left|right|top|bottom)-radius",
            "border-(?:left|right|top|bottom)-width", "border-(?:left|right|top|bottom)-style", "align-items",
            "box-shadow", "justify-content", "line-height", "padding", "padding-(?:left|bottom|right|top)", "font-weight",
            "list-style", "box-sizing", "text-align", "bottom", "overflow-x", "overflow-y", "text-rendering",
            "-moz-osx-font-smoothing", "-webkit-font-smoothing", "text-size-adjust", "font-family", "color",
            "text-decoration", "font-style", "word-wrap", "white-space", "-webkit-overflow-scrolling",
            "clear", "float", "overflow", "!important", "text-transform", "clip", "visibility", "border-color",
            "opacity", "flex-wrap", "border-(?:top|bottom)-(?:left|right)-radius", "z-index", "word-break", "letter-spacing",
            "text-transform", "resize", "flex-direction", "order", "border-style", "border-width", "text-overflow",
            "flex-basis", "-ms-overflow-y", "-ms-overflow-x", "transition-duration", "transition-property", 
            "transition-timing-function", "(flex)[^-]", "-webkit-text-decoration-style", "-apple-system", "sans-serif",
            "left", "right", "bottom", "top", "font", "tab-size", "text-shadow",
        ]);
        result
    })
}

fn html_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", "<!--", "-->", false);
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("operator", "=");
        bulk_add(&mut result, "tag", &["</", "/>", ">", "<!", "<"]);
        add_html_keywords(&mut result, &[
            "a", "abbr", "address", "area", "article", "aside", "audio", "b", "base", "bdi", "bdo", "blockquote",
            "body", "br", "button", "canvas", "caption", "cite", "code", "col", "colgroup", "data", "datalist",
            "dd", "del", "details", "dfn", "dialog", "div", "dl", "dt", "em", "embed", "fieldset", "figcaption", 
            "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hgroup", "hr", "html",
            "i", "iframe", "img", "input", "ins", "kbd", "label", "legend", "li", "link", "main", "map", "mark",
            "meta", "meter", "nav", "noscript", "object", "ol", "optgroup", "option", "output", "p", "param", "picture",
            "pre", "progress", "q", "rb", "rp", "rt", "rtc", "ruby", "s", "samp", "script", "section", "select", "slot",
            "small", "source", "span", "strong", "style", "sub", "summary", "sup", "table", "tbody", "td", "template",
            "textarea", "tfoot", "th", "thead", "time", "title", "tr", "track", "u", "ul", "var", "video", "wbr", "svg",
        ]);
        bulk_add(&mut result, "attribute", &[
            r"([A-Za-z0-9-]+)=", r"(class)\s*=", r"(id)\s*=", r"(style)\s*=", r"(src)\s*=", r"(rel)\s*=",
            r"(type)\s*=", r"(charset)\s*=", r"(data-target)\s*=", r"(name)\s*=", r"(href)\s*=", r"(content)\s*=",
            r"(width)\s*=", r"(height)\s*=", r"(aria-label)\s*=", r"(role)\s*=", r"(aria-hidden)\s*=",
            r"(aria-expanded)\s*=", r"\s*defer\s*",
        ]);
        result
    })
}

fn markdown_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", "<!--", "-->", false);
        result.keyword("heading", "(#.*)$");
        result.keyword("quote", "^(>.*)$");
        result.bounded("bold", "\\*\\*", "\\*\\*", true);
        result.bounded("italic", "\\*", "\\*", true);
        result.bounded("strikethrough", "~~", "~~", true);
        result.bounded("image", "!\\[", "\\]", true);
        result.bounded("link", "\\[", "\\]", true);
        result.bounded("math", "\\$\\$", "\\$\\$", false);
        result.bounded("math", "\\$", "\\$", false);
        result.bounded("block", "```", "```", false);
        result.bounded("block", "`", "`", true);
        result.keyword("link", r"\b(?:https?://|www\.)\S+\b");
        result.keyword("linebreak", "^\\s*-{3}");
        result.keyword("list", "[0-9]+\\.");
        result.keyword("list", "^\\s*-");
        result.keyword("list", "^\\s*\\+");
        result
    })
}

fn toml_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("table", r"^(\[.*\])");
        bulk_add(&mut result, "digit", &[
            r"(?:=|\[|,)\s*(0x[a-fA-F]+)",
            r"(?:=|\[|,)\s*(0o[0-7]+)",
            r"(?:=|\[|,)\s*(0b[0-1]+)",
            r"(?:=|\[|,)\s*((?:\+|-)?[0-9]+(?:\.[0-9]+)?(?:e|E)(?:\+|-)?[0-9]+)",
            r"(?:=|\[|,)\s*((?:\+|-)?[0-9_]+(?:\.[0-9]+)?)",
        ]);
        add_keywords(&mut result, &["inf", "nan"]);
        result
    })
}

fn yaml_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("key", r"^\s*[ \.a-zA-Z_-]+:");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("tag", "!!(?:bool|int|float|str|timestamp|null|binary)");
        add_keywords(&mut result, &["No", "Yes", "no", "yes", "true", "false", "null"]);
        result
    })
}

fn csv_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("keyword", ",");
        result
    })
}

fn shell_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded_interp("string", "\"", "\"", "\\$\\(", "\\)", true);
        result.bounded("string", "\'", "\'", true);
        result.bounded("string", "EOF", "EOF", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)", r"(\*=)",
            r"(\\=)", r"(\{)", r"(\})", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(\$)", r"(\.\.)",
            r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(\.)", r"(&)",
        ]);
        add_keywords(&mut result, &[
            "if", "then", "else", "elif", "fi", "case", "esac", "for", "while", "until", "do", "done",
            "in", "function", "select", "continue", "break", "return", "exit", "source", "declare", "readonly",
            "local", "export", "ls", "cd", "pwd", "cp", "mv", "rm", "mkdir", "rmdir", "touch", "chmod",
            "chown", "grep", "awk", "sed", "cat", "head", "tail", "sort", "uniq", "wc", "cut", "paste",
            "find", "tar", "gzip", "gunzip", "zip", "unzip", "ssh", "scp", "rsync", "curl", "wget", "ping",
            "traceroute", "netstat", "ps", "kill", "top", "df", "du", "date", "cal", "history", "alias",
            "source", "source", "exec", "exit", "help", "man", "info", "echo", "fgrep", "apropos", 
            "whoami", "python", "bg", "fg", "sleep", "jobs", "read", "trap", "clear", "sh", "bash",
        ]);
        bulk_add(&mut result, "function", &["\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\("]);
        result
    })
}

fn sql_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", "(--.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"\+", "-", r"\*", "/", "%", "=", "<>", "!=", "<", ">", "<=", ">=", "&", "|", "^",
            "~", "||", "=",
        ]);
        add_keywords(&mut result, &[
            "ADD", "ALL", "ALTER", "AND", "AS", "ASC", "BETWEEN", "BY", "CASE", "CHECK",
            "COLUMN", "CONSTRAINT", "CREATE", "DATABASE", "DEFAULT", "DELETE", "DESC",
            "DISTINCT", "DROP", "ELSE", "END", "EXISTS", "FOREIGN", "FROM", "FULL", "GROUP",
            "HAVING", "IN", "INDEX", "INNER", "INSERT", "INTO", "IS", "JOIN", "LEFT", "LIKE",
            "LIMIT", "NOT", "NULL", "ON", "OR", "ORDER", "OUTER", "PRIMARY", "REFERENCES",
            "RIGHT", "SELECT", "SET", "TABLE", "TOP", "TRUNCATE", "UNION", "UNIQUE", "UPDATE",
            "VALUES", "VIEW", "WHERE", "SHOW", "USE", "VARCHAR"
        ]);
        result
    })
}

fn xml_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", "<!--", "-->", false);
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("operator", "=");
        bulk_add(&mut result, "tag", &["<[A-Za-z0-9_]+>?", "</[A-Za-z0-9_]+>", "</", "/>", ">", "<!", "<"]);
        bulk_add(&mut result, "attribute", &[r"([A-Za-z0-9-]+)="]);
        result
    })
}

fn nushell_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "'", "'", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(\{)", r"(\})", r"(==)", r"(!=)", r"(>=)",
            r"(<=)", r"(<)", r"(>)", r"(\$)", r"(\.\.)", r"(<<)", r"(>>)", r"(\&\&)", 
            r"(\|\|)", r"(!)\S", r"(\.)", r"(&)", r"(\|)"
        ]);
        add_keywords(&mut result, &[
            "alias", "append", "build-string", "cd", "config", "cp", "debug", "def", "do",
            "each", "echo", "else", "empty?", "enter", "every", "exit", "export", "filter",
            "first", "flatten", "for", "format", "from", "get", "group-by", "help", "history",
            "if", "insert", "keep", "last", "let", "ls", "math", "merge", "metadata", "move",
            "mut", "open", "parse", "pivot", "plugin", "post", "pre", "prune", "reduce", "reject",
            "rename", "rm", "save", "select", "skip", "sort-by", "source", "split", "str", "table",
            "to", "touch", "uniq", "update", "url", "use", "where", "with-env", "drop", "complete",
            "load-env", "exec", "mkdir", "du", "glob", "mktemp", "mv", "ps", "run-external", "start",
            "sys", "uname", "watch", "which", "nu-check", "nu-highlight", "print", "decode", "char",
            "encode", "detect", "url", "dexit", "shells", "random", "gstat", "ansi", "input",
            "keybindings", "kill", "sleep", "term", "ulimit", "whoami", "is-terminal", "clear", "path",
            "http", "query", "port", "tutor", "math", "polars", "hash", "cal", "generate", "seq",
            "columns", "collect", "compact", "flatten", "group", "headers", "transpose", "enumerate",
            "catch", "try", "find", "upsert", "string", "pattern", "fill",
        ]);
        result
    })
}

fn tex_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\\$", "\\$", true);
        result.keyword("comment", r"([^\\]%.*)$");
        result.keyword("comment", r"^(%.*)$");
        result.keyword("digit", "\\b(\\d+.\\d+|\\d+)");
        bulk_add(&mut result, "keyword", &[
            r"\\addbibresource\b", r"\\author\b", r"\\begin\b", r"\\caption\b",
            r"\\centering\b", r"\\date\b", r"\\end\b", r"\\geometry\b", r"\\hline\b",
            r"\\includegraphics\b", r"\\item\b", r"\\label\b", r"\\maketitle\b", r"\\paragraph\b",
            r"\\parindent\b", r"\\parskip\b", r"\\printbibliography\b", r"\\section\b", r"\\setlength\b",
            r"\\subsection\b", r"\\tableofcontents\b", r"\\textbf\b", r"\\textit\b", r"\\texttt\b",
            r"\\title\b", r"\\today\b", r"\\underline\b", r"\\usepackage\b", r"\\ref\b",
            r"\\cite\b", r"\\pageref\b", r"\\include\b", r"\\input\b", r"\\bibliographystyle\b",
            r"\\newcommand\b", r"\\renewcommand\b", r"\\renewenvironment\b", r"\\newenvironment\b", 
            r"\\footnote\b", r"\\hline\b", r"\\vspace\b", r"\\hspace\b", r"\\newline\b", r"\\frac\b", 
            r"\\textbackslash\b", r"\\documentclass\b",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(#)", r"(\+=)", r"(\-=)", 
            r"(\*=)", r"(\\=)", r"(\^)", r"(%)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)",
            r"(\$)", r"(\.\.)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(&)", r"(\|)",
        ]);
        result
    })
}

fn diff_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("insertion", r"^(\+(?:[^+]|$).*)$");
        result.keyword("deletion", r"^\-(?:[^-]|$).*$");
        result.keyword("comment", r"@@.*@@");
        result
    })
}