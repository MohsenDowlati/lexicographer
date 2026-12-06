use crate::ast::{ASTBinaryExpression, ASTBinaryOperator, ASTBinaryOperatorKind, ASTDisplay, ASTNumberExpression, ASTParenthesizedExpression};
use crate::ast::lexer::TextSpan;

pub struct ASTEvaluator {
    pub(crate) last_val: Option<i64>,
}

impl ASTEvaluator {
    pub fn new() -> ASTEvaluator {
        ASTEvaluator { last_val: None }
    }
}

impl ASTDisplay for ASTEvaluator {
    fn display_number(&mut self, number: &ASTNumberExpression) {
        self.last_val = Some(number.number)
    }

    fn display_binary_expression(&mut self, operation: &ASTBinaryExpression) {
        self.display_expression(&operation.left);
        let left = self.last_val.unwrap();
        self.display_expression(&operation.right);
        let right = self.last_val.unwrap();
        self.last_val = Some(match operation.operator.kind {
            ASTBinaryOperatorKind::Plus => left + right,
            ASTBinaryOperatorKind::Minus => left - right,
            ASTBinaryOperatorKind::Multiply => left * right,
            ASTBinaryOperatorKind::Divide => left / right,
            ASTBinaryOperatorKind::Modulo => left % right,
        });
    }

    fn display_error_expression(&mut self, span: &TextSpan) {
        todo!()
    }
}