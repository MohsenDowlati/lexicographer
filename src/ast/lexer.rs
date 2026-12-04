use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq, Clone)]
pub enum TokenType {
    Number(i64),
    Plus,
    Minus,
    Asterisk,
    Slash,
    Modulo,
    LeftParenthesis,
    RightParenthesis,
    Whitespace,
    Unexpected,
    EOF,
}

impl Display for TokenType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::Number(_) => write!(f, "number"),
            TokenType::Plus => write!(f, "+"),
            TokenType::Minus => write!(f, "-"),
            TokenType::Asterisk => write!(f, "*"),
            TokenType::Slash => write!(f, "/"),
            TokenType::Modulo => write!(f, "%"),
            TokenType::LeftParenthesis => write!(f, "("),
            TokenType::RightParenthesis => write!(f, ")"),
            TokenType::Whitespace => write!(f, "whitespace"),
            TokenType::Unexpected => write!(f, "unexpected"),
            TokenType::EOF => write!(f, "EOF"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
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

    pub fn length(&self) -> usize {
        self.end - self.start
    }
}
#[derive(Debug, PartialEq, Clone)]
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
    source: &'a str,
    current_pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            current_pos: 0,
        }
    }

    pub fn next_token(&mut self) -> Option<Token> {
        if self.current_pos == self.source.len() {
            self.current_pos += 1;
            return Some(Token::new(
                TokenType::EOF,
                TextSpan::new(0, 0, "\0".to_string()),
            ));
        }

        let start = self.current_pos;
        let c = self.current_char();
        return c.map(|c| {
            let mut t_type = TokenType::Unexpected;
            if Self::is_number_start(&c) {
                let num: i64 = self.consume_number();
                t_type = TokenType::Number(num);
            } else if Self::is_whitespace(&c) {
                self.consume();
                t_type = TokenType::Whitespace;
            } else {
                t_type = self.consume_punctuation()
            }
            let end = self.current_pos;
            let literal = self.source[start..end].to_string();
            let span = TextSpan::new(start, end, literal);
            Token::new(t_type, span)
        });
    }

    fn consume_punctuation(&mut self) -> TokenType {
        let c = self.consume().unwrap();
        match c {
            '+' => TokenType::Plus,
            '-' => TokenType::Minus,
            '*' => TokenType::Asterisk,
            '/' => TokenType::Slash,
            '%' => TokenType::Modulo,
            '(' => TokenType::LeftParenthesis,
            ')' => TokenType::RightParenthesis,
            _ => TokenType::Unexpected,
        }
    }

    fn is_number_start(c: &char) -> bool {
        c.is_digit(10)
    }

    fn is_whitespace(c: &char) -> bool {
        c.is_whitespace()
    }

    fn current_char(&self) -> Option<char> {
        self.source.chars().nth(self.current_pos)
    }

    fn consume(&mut self) -> Option<char> {
        let ch = self.current_char()?;
        self.current_pos += 1;
        if self.current_pos > self.source.len() {
            return None;
        }
        Some(ch)
    }

    fn consume_number(&mut self) -> i64 {
        let mut num: i64 = 0;
        while let Some(c) = self.current_char() {
            if c.is_digit(10) {
                self.consume().unwrap();
                num = num* 10 + c.to_digit(10).unwrap() as i64;
            } else {
                break;
            }
        }
        num
    }
}
