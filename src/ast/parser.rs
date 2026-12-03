use super::lexer::{Token, TokenType};
use crate::ast::{ASTExpression, ASTStatement};

pub struct Parser {
    tokens: Vec<Token>,
    current_token: usize,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            current_token: 0,
        }
    }

    pub fn from_tokens(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current_token: 0,
        }
    }

    pub fn from_source(source: &str) -> Self {
        let mut lexer = super::lexer::Lexer::new(source);
        let mut tokens = Vec::new();
        while let Some(token) = lexer.next_token() {
            tokens.push(token);
        }

        Self {
            tokens,
            current_token: 0,
        }
    }

    pub fn next_statement(&mut self) -> Option<ASTStatement> {
        return self.parse_statement();
    }

    fn parse_statement(&mut self) -> Option<ASTStatement> {
        let token = self.current()?;
        if token.token_type == TokenType::EOF {
            return None;
        }
        let expr = self.parse_expression()?;
        return Some(ASTStatement::expression(expr));
    }

    fn parse_expression(&mut self) -> Option<ASTExpression> {
        let token = self.consume()?;
        match token.token_type {
            TokenType::Number(number) => {
                return Some(ASTExpression::number(number));
            }
            _ => return None,
        }
    }

    fn peek(&self, offset: isize) -> Option<&Token> {
        self.tokens
            .get((self.current_token as isize + offset) as usize)
    }

    fn current(&self) -> Option<&Token> {
        self.peek(0)
    }

    fn consume(&mut self) -> Option<&Token> {
        self.current_token += 1;
        let token = self.peek(-1);
        token
    }
}
