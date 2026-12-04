use super::lexer::{Token, TokenType};
use crate::ast::{ASTBinaryOperator, ASTBinaryOperatorKind, ASTExpression, ASTStatement};

pub struct Parser {
    tokens: Vec<Token>,
    current_token: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens: tokens
                .iter()
                .filter(|t| t.token_type != TokenType::Whitespace)
                .map(|t| t.clone())
                .collect(),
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
        return self.parse_binary_expression(0);
    }

    fn parse_binary_expression(&mut self, precedence: u8) -> Option<ASTExpression> {
        let mut left = self.parse_primary_expression()?;
        while let Some(operator) = self.parse_binary_operator() {
            self.consume();
            let operator_precedence = operator.precedence();
            if operator_precedence <= precedence {
                break;
            }
            let right = self.parse_binary_expression(operator_precedence)?;
            left = ASTExpression::binary(left, operator, right);
        }

        return Some(left);
    }

    fn parse_primary_expression(&mut self) -> Option<ASTExpression> {
        let token = self.consume()?;
        return match token.token_type {
            TokenType::Number(number) => Some(ASTExpression::number(number)),
            TokenType::LeftParenthesis => {
                let expression = self.parse_expression()?;
                let token = self.consume()?;
                if token.token_type != TokenType::RightParenthesis {
                    panic!("Expected ')' after expression");
                }
                Some(ASTExpression::parenthesized(expression))
            }
            _ => None,
        };
    }

    fn parse_binary_operator(&mut self) -> Option<ASTBinaryOperator> {
        let token = self.current()?;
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
