//! Reading: from the text a tree of leaves and nodes, each with its line and its place
//! (`docs/spec/10-reading.md`, READ-01 to READ-21).
//!
//! The reader knows no form and no name. It keeps the whole tree in one list, in reading order, so
//! that no text, however deeply its brackets nest, makes it recurse.

/// The three kinds of brackets (READ-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bracket {
    /// `( … )`, a call.
    Round,
    /// `[ … ]`, a vector.
    Square,
    /// `{ … }`, a map.
    Curly,
}

impl Bracket {
    fn opening(c: char) -> Option<Self> {
        match c {
            '(' => Some(Bracket::Round),
            '[' => Some(Bracket::Square),
            '{' => Some(Bracket::Curly),
            _ => None,
        }
    }

    fn closing(c: char) -> Option<Self> {
        match c {
            ')' => Some(Bracket::Round),
            ']' => Some(Bracket::Square),
            '}' => Some(Bracket::Curly),
            _ => None,
        }
    }
}

/// What a node of the tree is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item<'a> {
    /// A leaf: a piece of the text. `leaf::Kind` says what it is.
    Leaf(&'a str),
    /// A bracket with what stands in it.
    Seq {
        /// Which bracket.
        bracket: Bracket,
        /// The nodes in it, in their order, as numbers of nodes of the tree.
        children: Vec<usize>,
    },
}

/// A leaf or a bracket of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node<'a> {
    /// The line the node begins in, counted from 1.
    pub line: u32,
    /// The node it stands in; none for a node on the top level.
    parent: Option<usize>,
    /// Its number among the nodes of its parent, or among those on the top level.
    number: usize,
    /// Where its text begins.
    from: usize,
    /// Its text, from its first character to its last.
    written: &'a str,
    /// What it is.
    pub item: Item<'a>,
}

impl<'a> Node<'a> {
    /// The node as it is written, from its first character to its last.
    pub fn written(&self) -> &'a str {
        self.written
    }
}

/// The tree of a text. Its nodes are numbered in reading order: a bracket before what stands in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree<'a> {
    nodes: Vec<Node<'a>>,
    tops: Vec<usize>,
    depth: usize,
}

impl<'a> Tree<'a> {
    /// Every node, in reading order.
    pub fn nodes(&self) -> &[Node<'a>] {
        &self.nodes
    }

    /// The nodes on the top level, in their order.
    pub fn tops(&self) -> &[usize] {
        &self.tops
    }

    /// The place of a node: the way from the root, the numbers of the children through which one
    /// comes to it. Within one version of a program it is the identity of the node.
    pub fn place(&self, node: usize) -> Vec<usize> {
        let mut way = Vec::new();
        let mut at = Some(node);
        while let Some(k) = at {
            way.push(self.nodes[k].number);
            at = self.nodes[k].parent;
        }
        way.reverse();
        way
    }

    /// The counter of the size of the tree: how many leaves and brackets it has (ADR-0053
    /// sentence 5). Nothing is bounded by it.
    pub fn size(&self) -> usize {
        self.nodes.len()
    }

    /// The counter of the depth of the tree: the length of its longest place (ADR-0053
    /// sentence 5). Nothing is bounded by it.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Adds a node after all others, as the next one in the innermost open bracket.
    fn add(&mut self, open: &[usize], line: u32, from: usize, item: Item<'a>) -> usize {
        let id = self.nodes.len();
        let parent = open.last().copied();
        let siblings = match parent {
            Some(p) => match &mut self.nodes[p].item {
                Item::Seq { children, .. } => children,
                Item::Leaf(_) => unreachable!("only a bracket is open"),
            },
            None => &mut self.tops,
        };
        let number = siblings.len();
        siblings.push(id);
        self.depth = self.depth.max(open.len() + 1);
        self.nodes.push(Node {
            line,
            parent,
            number,
            from,
            written: match item {
                Item::Leaf(text) => text,
                Item::Seq { .. } => "",
            },
            item,
        });
        id
    }
}

/// Why a text has no tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The text cannot be read, for the first time in this line: `E-READ-01`.
    Error {
        /// The line of the error.
        line: u32,
    },
    /// The text cannot be read, and the first error the reading meets touches two lines, between
    /// which no rule chooses: a bracket closed by another kind in a later line (READ-04), brackets
    /// of several lines that never close, a string that begins in one line and never ends
    /// (READ-05), a backslash at the end of the text in a string that began in an earlier line
    /// (READ-10). Where only one line is touched, the error is `Error` in that line.
    Unplaced,
    /// The text has more lines than the engine counts (ADR-0053 sentence 5, "Grenzen als Zähler").
    Lines,
}

impl Failure {
    /// The error in this line, or `Unplaced` where the error touches another line too.
    fn placed(line: u32, other: u32) -> Failure {
        if line == other {
            Failure::Error { line }
        } else {
            Failure::Unplaced
        }
    }
}

/// Whether a character is white space: the four that separate leaves (READ-16) and the 25 others
/// that READ-17 makes an error, as NR-53 lists them.
pub(crate) fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '\u{B}'
            | '\u{C}'
            | '\u{1C}'..='\u{1F}'
            | '\u{85}'
            | '\u{A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

/// Where the reader stands in the text.
struct Cursor<'a> {
    text: &'a str,
    at: usize,
    line: u32,
    /// Whether the text had more lines than `line` counts.
    beyond: bool,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }

    /// Goes over one character; a U+000A begins the next line.
    fn step(&mut self, c: char) {
        self.at += c.len_utf8();
        if c == '\n' {
            match self.line.checked_add(1) {
                Some(next) => self.line = next,
                None => self.beyond = true,
            }
        }
    }

    fn error(&self) -> Failure {
        Failure::Error { line: self.line }
    }

    /// Goes over one character that stands in a comment, a string or between leaves, where a
    /// U+000D without U+000A after it is an error (READ-19).
    fn pass(&mut self, c: char) -> Result<(), Failure> {
        if c == '\r' && !self.text[self.at + 1..].starts_with('\n') {
            return Err(self.error());
        }
        self.step(c);
        Ok(())
    }

    /// A comment reaches to the end of its line (READ-02).
    fn comment(&mut self) -> Result<(), Failure> {
        while let Some(c) = self.peek().filter(|&c| c != '\n') {
            self.pass(c)?;
        }
        Ok(())
    }

    /// Goes over a string that begins here (READ-05, READ-10). One that is never closed is an error
    /// where it begins and at the end of the text: in one line only if both are in it.
    fn string(&mut self) -> Result<(), Failure> {
        let begun = self.line;
        self.step('"');
        while let Some(c) = self.peek() {
            match c {
                '"' => {
                    self.step(c);
                    return Ok(());
                }
                '\\' => {
                    self.step(c);
                    match self.peek() {
                        Some(next @ ('"' | '\\' | 'n' | 'r' | 't')) => self.step(next),
                        Some(_) => return Err(self.error()),
                        None => break,
                    }
                }
                _ => self.pass(c)?,
            }
        }
        Err(Failure::placed(begun, self.line))
    }

    /// Goes over a leaf that is no string: up to white space, a bracket, a quote or a comment.
    fn atom(&mut self) {
        while let Some(c) = self.peek() {
            if is_space(c) || matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | '"' | ';') {
                break;
            }
            self.step(c);
        }
    }
}

/// Reads a text into its tree, or says why it has none. The first error the reading meets counts.
pub fn read(text: &str) -> Result<Tree<'_>, Failure> {
    let mut cursor = Cursor {
        text,
        at: 0,
        line: 1,
        beyond: false,
    };
    let tree = walk(&mut cursor);
    if cursor.beyond {
        return Err(Failure::Lines);
    }
    tree
}

fn walk<'a>(cursor: &mut Cursor<'a>) -> Result<Tree<'a>, Failure> {
    let text = cursor.text;
    let mut tree = Tree::default();
    let mut open: Vec<usize> = Vec::new();
    while let Some(c) = cursor.peek() {
        if is_space(c) {
            // READ-16, READ-17: only these separate, every other white space is an error.
            if !matches!(c, ' ' | '\t' | '\n' | '\r') {
                return Err(cursor.error());
            }
            cursor.pass(c)?;
        } else if c == ';' {
            cursor.comment()?;
        } else if let Some(bracket) = Bracket::opening(c) {
            let item = Item::Seq {
                bracket,
                children: Vec::new(),
            };
            let id = tree.add(&open, cursor.line, cursor.at, item);
            open.push(id);
            cursor.step(c);
        } else if let Some(closed) = Bracket::closing(c) {
            // READ-04: every bracket is closed by its own kind.
            match open.pop().map(|k| &mut tree.nodes[k]) {
                Some(node) if matches!(node.item, Item::Seq { bracket, .. } if bracket == closed) =>
                {
                    cursor.step(c);
                    node.written = &text[node.from..cursor.at];
                }
                // A bracket of another kind: the error touches its line and this one.
                Some(node) => return Err(Failure::placed(node.line, cursor.line)),
                None => return Err(cursor.error()),
            }
        } else {
            let (from, line) = (cursor.at, cursor.line);
            if c == '"' {
                cursor.string()?;
            } else {
                cursor.atom();
            }
            tree.add(&open, line, from, Item::Leaf(&text[from..cursor.at]));
        }
    }
    // Brackets that never close: the error touches the line of each.
    if let Some(&k) = open.last() {
        let line = tree.nodes[k].line;
        if open.iter().all(|&o| tree.nodes[o].line == line) {
            return Err(Failure::Error { line });
        }
        return Err(Failure::Unplaced);
    }
    Ok(tree)
}
