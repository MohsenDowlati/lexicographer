use std::cell::Cell;
use super::lexer::{Token, TokenType};
use crate::ast::{ASTBinaryOperator, ASTBinaryOperatorKind, ASTExpression, ASTStatement};
use crate::diagnostics::{DiagnosticCollector, DiagnosticCollectorCell};

pub struct Counter {
    val: Cell<usize>,
}

impl Counter {
    pub fn new() -> Self {
        Self {val: Cell::new(0)}
    }

    pub fn increase(&self) {
        let current = self.get();
        self.val.set(current + 1);
    }

    pub fn get(&self) -> usize {
        self.val.get()
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    current_token: Counter,
    diagnostic_collector: DiagnosticCollectorCell,
}

impl Parser {
    pub fn new(tokens: Vec<Token>, diagnostic_collector: DiagnosticCollectorCell) -> Self {
        Self {
            tokens: tokens
                .iter()
                .filter(|t| t.token_type != TokenType::Whitespace)
                .map(|t| t.clone())
                .collect(),
            current_token: Counter::new(),
            diagnostic_collector

        }
    }

    pub fn next_statement(&mut self) -> Option<ASTStatement> {
        if self.is_finished() { return None; }
        Some (self.parse_statement())
    }

    fn is_finished(&self) -> bool {
        self.current().token_type == TokenType::EOF
    }
    fn parse_statement(&mut self) -> ASTStatement {
        let expr = self.parse_expression();
        return ASTStatement::expression(expr);
    }

    fn parse_expression(&mut self) -> ASTExpression {
        return self.parse_binary_expression(0);
    }

    fn parse_binary_expression(&mut self, precedence: u8) -> ASTExpression {
        let mut left = self.parse_primary_expression();
        while let Some(operator) = self.parse_binary_operator() {
            self.consume();
            let operator_precedence = operator.precedence();
            if operator_precedence < precedence {
                break;
            }
            let right = self.parse_binary_expression(operator_precedence);
            left = ASTExpression::binary(left, operator, right);
        }

        return left;
    }

    fn parse_primary_expression(&mut self) -> ASTExpression {
        let token = self.consume();
        return match token.token_type {
            TokenType::Number(number) => ASTExpression::number(number),
            TokenType::LeftParenthesis => {
                let expression = self.parse_expression();
                self.check_consumption(TokenType::RightParenthesis);
                ASTExpression::parenthesized(expression)
            }
            _ => {
                self.diagnostic_collector.borrow_mut().error_expected_expr(token);
                ASTExpression::error(token.text.clone())
            }
        };
    }

    fn parse_binary_operator(&mut self) -> Option<ASTBinaryOperator> {
        let token = self.current();
        let kind = match token.token_type {
            TokenType::Plus => Some(ASTBinaryOperatorKind::Plus),
            TokenType::Minus => Some(ASTBinaryOperatorKind::Minus),
            TokenType::Asterisk => Some(ASTBinaryOperatorKind::Multiply),
            TokenType::Slash => Some(ASTBinaryOperatorKind::Divide),
            TokenType::Modulo => Some(ASTBinaryOperatorKind::Modulo),
            _ => None,
        };

        return kind.map(|kind| ASTBinaryOperator::new(kind, token.clone()));
    }

    fn peek(&self, offset: isize) -> &Token {
        let mut index:usize = (self.current_token.get() as isize + offset) as usize;
        if index>= self.tokens.len() {
            index = self.tokens.len()-1;
        }
        self.tokens.get(index).unwrap()
    }

    fn current(&self) -> &Token {
        self.peek(0)
    }

    fn consume(&self) -> &Token {
        self.current_token.increase();
        self.peek(-1)
    }

    fn check_consumption(&self, kind:TokenType) -> &Token {
        let token = self.consume();
        if token.token_type != kind {
            self.diagnostic_collector.borrow_mut().error_unexpected_token(
                &kind,
                token
            )
        }
        token
    }
}
