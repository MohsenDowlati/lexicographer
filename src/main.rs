use std::cell::RefCell;
use std::rc::Rc;
use crate::ast::lexer::Lexer;
use crate::ast::parser::Parser;
use crate::ast::AST;
use crate::ast::evaluator::ASTEvaluator;
use crate::diagnostics::{DiagnosticCollector, DiagnosticCollectorCell};

mod ast;
mod diagnostics;
mod text;

fn main() {
    let source = "9-(3+2)*2";

    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();
    while let Some(token) = lexer.next_token() {
        tokens.push(token);
    }
    println!("{:?}", tokens);
    let diagnostic_collector: DiagnosticCollectorCell = Rc::new(RefCell::new(DiagnosticCollector::new()));
    let mut ast = AST::new();
    let mut parser = Parser::new(tokens);

    while let Some(stat) = parser.next_statement() {
        ast.add_statement(stat);
    }

    ast.print();

    let mut eval = ASTEvaluator::new();
    ast.display(&mut eval);
    println!("Result: {:?}",eval.last_val);
}
