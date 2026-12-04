use crate::ast::lexer::Lexer;
use crate::ast::parser::Parser;
use crate::ast::AST;

mod ast;

fn main() {
    let source = "21+45/2";

    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();
    while let Some(token) = lexer.next_token() {
        tokens.push(token);
    }
    println!("{:?}", tokens);

    let mut ast = AST::new();
    let mut parser = Parser::from_tokens(tokens);

    while let Some(stat) = parser.next_statement() {
        ast.add_statement(stat);
    }

    ast.print();
}
