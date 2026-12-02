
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
}

impl TextSpan {
    pub fn new(start: usize, end: usize) -> Self {
        TextSpan{start, end}
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }
}
pub struct Token {
 pub token_type: TokenType,
}