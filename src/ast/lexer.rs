use std::iter::Peekable;
use std::str::Chars;

pub enum TokenType {
    Number(i64),
    Plus,
    Minus,
    Asterisk,
    Slash,
    Modulo,
    LeftParenthesis,
    RightParenthesis,
}

pub struct TextSpan {
    pub start: usize,
    pub end: usize,
    pub literal: String,
}

impl TextSpan {
    pub fn new(start: usize, end: usize, literal: String) -> Self {
        Self {
            start,
            end,
            literal,
        }
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }
}
pub struct Token {
    pub token_type: TokenType,
    pub text: TextSpan,
}

impl Token {
    pub fn new(token_type: TokenType, text: TextSpan) -> Self {
        Self { token_type, text }
    }
}

pub struct Lexer<'a> {
    source: Peekable<Chars<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source: source.chars().peekable() }
    }

    pub fn next_token(&mut self) -> Option<Token> {
        unimplemented!()
    }

    fn is_number_start(c: &char) -> bool {
        c.is_digit(10)
    }

    fn peek(&mut self) -> Option<&char> {
        self.source.peek()
    }
}