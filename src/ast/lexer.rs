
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
        TextSpan{start, end, literal}
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }
}
pub struct Token {
 pub token_type: TokenType,
    pub text: TextSpan,
}