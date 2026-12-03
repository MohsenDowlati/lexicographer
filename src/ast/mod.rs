use std::fmt::Display;

pub(crate) mod lexer;
pub mod parser;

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
        }
    }
    fn display_expression(&mut self, expression: &ASTExpression) {
        self.anti_recursion_display_expression(expression);
    }
    fn display_number(&mut self, number: &ASTNumberStatement);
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

    fn display_number(&mut self, number: &ASTNumberStatement) {
        self.print_with_indent(&format!("Number: {}", number.number));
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
    NumberLiteral(ASTNumberStatement),
}

pub struct ASTNumberStatement {
    number: i64,
}

pub struct ASTExpression {
    kind: ASTExpressionKind,
}

impl ASTExpression {
    pub fn new(kind: ASTExpressionKind) -> Self {
        Self { kind }
    }

    pub fn number(num: i64) -> Self {
        ASTExpression::new(ASTExpressionKind::NumberLiteral(ASTNumberStatement {
            number: num,
        }))
    }
}
