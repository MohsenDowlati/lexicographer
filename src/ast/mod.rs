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
        let mut printer = ASTPrinter { indent: 0 };
        self.display(&mut printer);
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
}
const SPACING: usize = 2;
impl ASTDisplay for ASTPrinter {
    fn display_statement(&mut self, statement: &ASTStatement) {
        self.print_with_indent("Statement: ");
        self.indent += SPACING;
        ASTDisplay::anti_recursion_display_statement(self, statement);
        self.indent -= SPACING;
    }

    fn display_expression(&mut self, expression: &ASTExpression) {
        self.print_with_indent("Expression: ");
        self.indent += SPACING;
        ASTDisplay::anti_recursion_display_expression(self, expression);
        self.indent -= SPACING;
    }

    fn display_number(&mut self, number: &ASTNumberExpression) {
        self.print_with_indent(&format!("Number: {}", number.number));
    }

    fn display_binary_expression(&mut self, operation: &ASTBinaryExpression) {
        self.print_with_indent("Binary Expression: ");
        self.indent += SPACING;
        self.print_with_indent(&format!("Operator: {:?}",operation.operator.kind));
        self.display_expression(&operation.left);
        self.display_expression(&operation.right);
        self.indent -= SPACING;
    }

    fn display_parenthesized_expression(&mut self, expression: &ASTParenthesizedExpression) {
        self.print_with_indent("Parenthesized Expression: ");
        self.indent += SPACING;
        self.display_expression(&expression.expression);
        self.indent -= SPACING;
    }

    fn display_error_expression(&mut self, span: &TextSpan) {
        self.print_with_indent(&format!("Error: {:?}",span));
    }
}

impl ASTPrinter {
    fn print_with_indent(&mut self, text: &str) {
        println!("{}{}", " ".repeat(self.indent), text)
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
