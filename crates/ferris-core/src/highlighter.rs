//! Zero-dependency Rust syntax tokenizer for crisp code rendering in any UI.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Keyword,
    Type,
    Macro,
    String,
    Comment,
    Number,
    Lifetime,
    Attribute,
    Punctuation,
    Blank,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokenKind,
    pub text: &'a str,
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "gen"
            | "raw"
            | "safe"
    )
}

fn is_known_type(word: &str) -> bool {
    matches!(
        word,
        "bool"
            | "char"
            | "str"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "f32"
            | "f64"
            | "String"
            | "Vec"
            | "Option"
            | "Result"
            | "Box"
            | "Rc"
            | "Arc"
            | "RefCell"
            | "Mutex"
            | "RwLock"
            | "OnceLock"
            | "HashMap"
            | "HashSet"
            | "BTreeMap"
            | "BTreeSet"
            | "Cow"
            | "Pin"
            | "Future"
            | "Iterator"
            | "Send"
            | "Sync"
            | "Copy"
            | "Clone"
            | "Debug"
            | "Display"
            | "Default"
            | "Drop"
            | "From"
            | "Into"
            | "Sized"
            | "PhantomData"
            | "MaybeUninit"
            | "NonNull"
            | "Ordering"
            | "Path"
            | "PathBuf"
            | "File"
            | "Duration"
            | "Instant"
            | "JoinHandle"
            | "ExitCode"
            | "Some"
            | "None"
            | "Ok"
            | "Err"
    )
}

/// Tokenizes a Rust snippet (single or multi-line) into styled spans.
/// Recognizes `___` as `TokenKind::Blank` for fill-in-the-blank exercises.
pub fn tokenize(src: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::with_capacity(src.len() / 4 + 4);
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        let b = bytes[i];

        // Blank marker for FillBlank / CodeType exercises
        if src[i..].starts_with("___") {
            tokens.push(Token {
                kind: TokenKind::Blank,
                text: &src[i..i + 3],
            });
            i += 3;
            continue;
        }

        // Line comment
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Comment,
                text: &src[start..i],
            });
            continue;
        }

        // Nested block comment /* ... /* ... */ ... */
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            let mut depth = 1usize;
            while i + 1 < len && depth > 0 {
                if bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if depth > 0 {
                i = len;
            }
            tokens.push(Token {
                kind: TokenKind::Comment,
                text: &src[start..i],
            });
            continue;
        }

        // Attributes `#[...]` or `#![...]`
        if b == b'#'
            && i + 1 < len
            && (bytes[i + 1] == b'[' || (bytes[i + 1] == b'!' && i + 2 < len && bytes[i + 2] == b'['))
        {
            let start = i;
            let mut depth = 0i32;
            while i < len {
                if bytes[i] == b'[' {
                    depth += 1;
                } else if bytes[i] == b']' {
                    depth -= 1;
                    if depth == 0 {
                        i += 1;
                        break;
                    }
                } else if bytes[i] == b'\n' && depth <= 0 {
                    break;
                }
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Attribute,
                text: &src[start..i],
            });
            continue;
        }

        // String literal
        if b == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::String,
                text: &src[start..i],
            });
            continue;
        }

        // Char literal (escaped, ASCII, or multi-byte UTF-8) or lifetime `'a`
        if b == b'\'' {
            let start = i;
            // Escaped char literal: '\n', '\'', '\\', etc.
            if i + 3 < len && bytes[i + 1] == b'\\' && bytes[i + 3] == b'\'' {
                i += 4;
                tokens.push(Token {
                    kind: TokenKind::String,
                    text: &src[start..i],
                });
                continue;
            }
            // Single UTF-8 scalar char literal: 'a', '🦀'
            if let Some(ch) = src[i + 1..].chars().next() {
                let after = i + 1 + ch.len_utf8();
                if after < len && bytes[after] == b'\'' && ch != '\'' {
                    i = after + 1;
                    tokens.push(Token {
                        kind: TokenKind::String,
                        text: &src[start..i],
                    });
                    continue;
                }
            }
            // Lifetime
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            if i > start + 1 {
                tokens.push(Token {
                    kind: TokenKind::Lifetime,
                    text: &src[start..i],
                });
            } else {
                tokens.push(Token {
                    kind: TokenKind::Punctuation,
                    text: &src[start..i],
                });
            }
            continue;
        }

        // Numeric literal
        if b.is_ascii_digit() {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || bytes[i] == b'_'
                    || (bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit()))
            {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Number,
                text: &src[start..i],
            });
            continue;
        }

        // Identifier / keyword / type / macro
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &src[start..i];
            if i < len && bytes[i] == b'!' && !is_keyword(word) {
                i += 1;
                tokens.push(Token {
                    kind: TokenKind::Macro,
                    text: &src[start..i],
                });
            } else if is_keyword(word) {
                tokens.push(Token {
                    kind: TokenKind::Keyword,
                    text: word,
                });
            } else if is_known_type(word) {
                tokens.push(Token {
                    kind: TokenKind::Type,
                    text: word,
                });
            } else {
                tokens.push(Token {
                    kind: TokenKind::Plain,
                    text: word,
                });
            }
            continue;
        }

        // Whitespace
        if b.is_ascii_whitespace() {
            let start = i;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Plain,
                text: &src[start..i],
            });
            continue;
        }

        // UTF-8 safe single character punctuation
        let ch = src[i..].chars().next().unwrap();
        let next = i + ch.len_utf8();
        tokens.push(Token {
            kind: TokenKind::Punctuation,
            text: &src[i..next],
        });
        i = next;
    }

    tokens
}
