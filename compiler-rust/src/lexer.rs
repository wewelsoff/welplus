#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Ключевые слова
    Fn,
    Struct,
    Let,
    If,
    Else,
    While,
    For,
    In,
    Return,
    True,
    False,

    // Типы
    TypeInt,
    TypeFloat,
    TypeStr,
    TypeBool,

    // Идентификаторы и литералы
    Ident(String),
    IntLit(i64),
    FloatLit(f64),
    StrLit(String),

    // Операторы и разделители
    Plus,       // +
    Minus,      // -
    Star,       // *
    Slash,      // /
    Assign,     // =
    Eq,         // ==
    NotEq,      // !=
    Lt,         // <
    Gt,         // >
    LtEq,       // <=
    GtEq,       // >=
    Arrow,      // ->
    DotDot,     // ..
    Colon,      // :
    Semicolon,  // ;
    Comma,      // ,
    Dot,        // .
    LParen,     // (
    RParen,     // )
    LBrace,     // {
    RBrace,     // }
    LBracket,   // [
    RBracket,   // ]

    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
}

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.peek() {
            let line = self.line;
            let col = self.col;

            if ch.is_whitespace() {
                self.advance();
                continue;
            }

            if ch == '/' && self.peek_next() == Some('/') {
                while let Some(c) = self.peek() {
                    if c == '\n' {
                        break;
                    }
                    self.advance();
                }
                continue;
            }

            if ch.is_alphabetic() || ch == '_' {
                let mut ident = String::new();
                while let Some(c) = self.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        ident.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }

                let kind = match ident.as_str() {
                    "fn" => TokenKind::Fn,
                    "struct" => TokenKind::Struct,
                    "let" => TokenKind::Let,
                    "if" => TokenKind::If,
                    "else" => TokenKind::Else,
                    "while" => TokenKind::While,
                    "for" => TokenKind::For,
                    "in" => TokenKind::In,
                    "return" => TokenKind::Return,
                    "true" => TokenKind::True,
                    "false" => TokenKind::False,
                    "int" => TokenKind::TypeInt,
                    "float" => TokenKind::TypeFloat,
                    "str" => TokenKind::TypeStr,
                    "bool" => TokenKind::TypeBool,
                    _ => TokenKind::Ident(ident),
                };

                tokens.push(Token { kind, line, col });
                continue;
            }

            if ch.is_ascii_digit() {
                let mut num_str = String::new();
                let mut is_float = false;

                while let Some(c) = self.peek() {
                    if c.is_ascii_digit() {
                        num_str.push(c);
                        self.advance();
                    } else if c == '.' && self.peek_next() != Some('.') && !is_float {
                        is_float = true;
                        num_str.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }

                let kind = if is_float {
                    let val: f64 = num_str
                        .parse()
                        .map_err(|_| format!("Ошибка числа на {}:{}", line, col))?;
                    TokenKind::FloatLit(val)
                } else {
                    let val: i64 = num_str
                        .parse()
                        .map_err(|_| format!("Ошибка числа на {}:{}", line, col))?;
                    TokenKind::IntLit(val)
                };

                tokens.push(Token { kind, line, col });
                continue;
            }

            if ch == '"' {
                self.advance();
                let mut s = String::new();
                let mut closed = false;

                while let Some(c) = self.peek() {
                    if c == '"' {
                        self.advance();
                        closed = true;
                        break;
                    }
                    s.push(c);
                    self.advance();
                }

                if !closed {
                    return Err(format!("Незакрытая строка на {}:{}", line, col));
                }

                tokens.push(Token {
                    kind: TokenKind::StrLit(s),
                    line,
                    col,
                });
                continue;
            }

            self.advance();
            let kind = match ch {
                '+' => TokenKind::Plus,
                '-' => {
                    if self.peek() == Some('>') {
                        self.advance();
                        TokenKind::Arrow
                    } else {
                        TokenKind::Minus
                    }
                }
                '*' => TokenKind::Star,
                '/' => TokenKind::Slash,
                '=' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::Eq
                    } else {
                        TokenKind::Assign
                    }
                }
                '!' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::NotEq
                    } else {
                        return Err(format!("Неожиданный символ '!' на {}:{}", line, col));
                    }
                }
                '<' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::LtEq
                    } else {
                        TokenKind::Lt
                    }
                }
                '>' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::GtEq
                    } else {
                        TokenKind::Gt
                    }
                }
                '.' => {
                    if self.peek() == Some('.') {
                        self.advance();
                        TokenKind::DotDot
                    } else {
                        TokenKind::Dot
                    }
                }
                ':' => TokenKind::Colon,
                ';' => TokenKind::Semicolon,
                ',' => TokenKind::Comma,
                '(' => TokenKind::LParen,
                ')' => TokenKind::RParen,
                '{' => TokenKind::LBrace,
                '}' => TokenKind::RBrace,
                '[' => TokenKind::LBracket,
                ']' => TokenKind::RBracket,
                _ => return Err(format!("Неизвестный символ '{}' на {}:{}", ch, line, col)),
            };

            tokens.push(Token { kind, line, col });
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            line: self.line,
            col: self.col,
        });

        Ok(tokens)
    }
}
