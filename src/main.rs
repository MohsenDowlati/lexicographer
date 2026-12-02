mod ast;

fn main() {
    let source = "8+ 7";

    let mut lexer = ast::lexer::Lexer::new(source);
    let mut tokens = Vec::new();
    while let Some (token) = lexer.next_token() {
        tokens.push(token);
    }

    println!("{:?}",tokens)
}
