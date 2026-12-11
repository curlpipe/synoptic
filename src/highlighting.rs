//! Rule registration, atom matching, and incremental tokenization.

use crate::tokens::TokOpt;
use nohash_hasher::NoHashHasher;
use regex::Regex;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::ops::Range;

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
    /// Rows outside the highlighted buffer are ignored.
    pub fn edit(&mut self, y: usize, line: &str) {
        if y >= self.atoms.len() {
            return;
        }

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
