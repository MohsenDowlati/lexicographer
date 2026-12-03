pub(crate) mod lexer;
mod parser;

pub struct AST {
    pub statements: Vec<ASTStatement>
}

pub enum ASTStatementKind {
    Expression(ASTExpression)
}
pub struct ASTStatement {
    pub kind: ASTStatementKind,
}

pub enum ASTExpressionKind {
    NumberLiteral(i64),
}

pub struct ASTExpression {
    kind: ASTExpressionKind,
}