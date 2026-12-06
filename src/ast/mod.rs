use crossterm::style::{Color, Stylize};
use crate::ast::lexer::{TextSpan, Token};

pub(crate) mod lexer;
pub mod parser;
pub mod evaluator;

pub struct AST {
    pub statements: Vec<ASTStatement>,
}

impl AST {
    pub fn new() -> Self {
        Self {
            statements: Vec::new(),
        }
    }

    pub fn add_statement(&mut self, statement: ASTStatement) {
        self.statements.push(statement);
    }

    pub fn display(&self, displayer: &mut dyn ASTDisplay) {
        for statement in &self.statements {
            displayer.display_statement(statement);
        }
    }

    pub fn print(&mut self) -> () {
        let mut printer = ASTPrinter::new();
        self.display(&mut printer);
        println!("{}",printer.result)
    }
}

pub trait ASTDisplay {
    fn anti_recursion_display_statement(&mut self, statement: &ASTStatement) -> () {
        match &statement.kind {
            ASTStatementKind::Expression(expression) => {
                self.display_expression(expression);
            }
        }
    }
    fn display_statement(&mut self, statement: &ASTStatement) {
        self.anti_recursion_display_statement(statement);
    }

    fn anti_recursion_display_expression(&mut self, expression: &ASTExpression) -> () {
        match &expression.kind {
            ASTExpressionKind::NumberLiteral(number) => {
                self.display_number(number);
            }
            ASTExpressionKind::BinaryOperation(operation) => {
                self.display_binary_expression(operation)
            }
            ASTExpressionKind::Parenthesized(expression) => {
                self.display_parenthesized_expression(expression)
            }
            ASTExpressionKind::Error(error) => {
                self.display_error_expression(error)
            }
        }
    }
    fn display_expression(&mut self, expression: &ASTExpression) {
        self.anti_recursion_display_expression(expression);
    }
    fn display_number(&mut self, number: &ASTNumberExpression);
    fn display_binary_expression(&mut self, operation: &ASTBinaryExpression);
    fn display_parenthesized_expression(&mut self, expression: &ASTParenthesizedExpression) {
        self.display_expression(&expression.expression);
    }

    fn display_error_expression(&mut self, span: &TextSpan);
}

pub struct ASTPrinter {
    indent: usize,
    result: String,
}

impl ASTPrinter {
    const NUMBER_COLOR: Color = Color::Blue;
    const TEXT_COLOR: Color = Color::White;

    pub fn new() -> Self {
        Self{indent: 0, result: String::new()}
    }
    fn add_whitespaces(&mut self) {
        self.result.push(' ');
    }

    fn add_newline(&mut self) {
        self.result.push('\n');
    }
}

impl ASTDisplay for ASTPrinter {
    fn display_number(&mut self, number: &ASTNumberExpression) {
        self.result.push_str(
            &number.number
                .to_string()
                .with(Self::NUMBER_COLOR)
                .to_string(),
        );
    }

    fn display_binary_expression(&mut self, operation: &ASTBinaryExpression) {
        self.display_expression(&operation.left);
        self.add_whitespaces();

        self.result.push_str(
            &operation.operator.token.text.literal
                .as_str()
                .with(Self::TEXT_COLOR)
                .to_string(),
        );


        self.add_whitespaces();
        self.display_expression(&operation.right);
    }

    fn display_parenthesized_expression(
        &mut self,
        expression: &ASTParenthesizedExpression,
    ) {
        self.result.push_str(&"(".with(Self::TEXT_COLOR).to_string());
        self.display_expression(&expression.expression);
        self.result.push_str(&")".with(Self::TEXT_COLOR).to_string());
    }

    fn display_error_expression(&mut self, span: &TextSpan) {
        self.result.push_str(
            &span.literal
                .as_str()
                .with(Self::TEXT_COLOR)
                .to_string(),
        );
    }

}

pub enum ASTStatementKind {
    Expression(ASTExpression),
}
pub struct ASTStatement {
    pub kind: ASTStatementKind,
}

impl ASTStatement {
    pub fn new(kind: ASTStatementKind) -> Self {
        Self { kind }
    }

    pub fn expression(expr: ASTExpression) -> Self {
        ASTStatement::new(ASTStatementKind::Expression(expr))
    }
}

pub enum ASTExpressionKind {
    NumberLiteral(ASTNumberExpression),
    BinaryOperation(ASTBinaryExpression),
    Parenthesized(ASTParenthesizedExpression),
    Error(TextSpan)
}

pub struct ASTNumberExpression {
    number: i64,
}

#[derive(Debug)]
pub enum ASTBinaryOperatorKind {
    Plus,
    Minus,
    Multiply,
    Divide,
    Modulo,
    // maybe I should add an Unexpected kind
}

pub struct ASTBinaryOperator {
    kind: ASTBinaryOperatorKind,
    token: Token,
}

impl ASTBinaryOperator {
    pub fn new(kind: ASTBinaryOperatorKind, token: Token) -> Self {
        Self { kind, token }
    }

    pub fn precedence(&self) -> u8 {
        match self.kind {
            ASTBinaryOperatorKind::Plus => 1,
            ASTBinaryOperatorKind::Minus => 1,
            ASTBinaryOperatorKind::Multiply => 2,
            ASTBinaryOperatorKind::Divide => 2,
            ASTBinaryOperatorKind::Modulo => 2,
        }
    }
}

pub struct ASTParenthesizedExpression {
    expression: Box<ASTExpression>,
}

pub struct ASTBinaryExpression {
    left: Box<ASTExpression>,
    operator: ASTBinaryOperator,
    right: Box<ASTExpression>
}

impl ASTBinaryExpression {
    pub fn new(left: ASTExpression, operator: ASTBinaryOperator, right: ASTExpression) -> Self {
        Self{left: Box::new(left), operator, right: Box::new(right)}
    }
}

pub struct ASTExpression {
    kind: ASTExpressionKind,
}

impl ASTExpression {
    pub fn new(kind: ASTExpressionKind) -> Self {
        Self { kind }
    }

    pub fn number(num: i64) -> Self {
        ASTExpression::new(ASTExpressionKind::NumberLiteral(ASTNumberExpression {
            number: num,
        }))
    }

    pub fn binary(left: ASTExpression, operator: ASTBinaryOperator, right: ASTExpression) -> Self {
        ASTExpression::new(ASTExpressionKind::BinaryOperation(ASTBinaryExpression::new(left, operator, right)))
    }

    pub fn parenthesized(expression: ASTExpression) -> Self {
        ASTExpression::new(ASTExpressionKind::Parenthesized(ASTParenthesizedExpression{expression: Box::new(expression)}))
    }

    pub fn error(err: TextSpan) -> Self {
        ASTExpression::new(ASTExpressionKind::Error(err))
    }
}
