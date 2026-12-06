# Lexicographer

Lexicographer is a small arithmetic interpreter written in Rust. It makes each stage of evaluation visible: you can inspect the tokens, see how the parser groups them into an abstract syntax tree (AST), and compare that tree with the final integer result.

## Run the demo

With Cargo and a Rust toolchain that supports the 2024 edition, run this command from the repository root:

```sh
cargo run --locked
```

The built-in expression is `9-(3+2) * 2`. The evaluator adds `3 + 2`, multiplies the sum by `2`, then subtracts `10` from `9`. After printing the tokens and tree, the program prints:

```text
Result: Some(-1)
```

To try another expression, edit the `source` string in [src/main.rs](src/main.rs) and rerun the command. The evaluator works with 64-bit integers and implements `+`, `-`, `*`, `/` (integer division), and `%` (remainder). Use parentheses to make grouping explicit.

## How it works

```mermaid
flowchart TD
    Source[Source expression] --> Lexer[Lexer]
    Lexer --> Tokens[Token stream]
    Tokens --> Parser[Parser]
    Parser --> Tree[Build and print the AST]
    Tree --> Check{Did the parser report errors?}
    Check -->|Yes| Diagnostics[Print source diagnostics and stop]
    Check -->|No| Evaluator[Evaluate the AST]
    Evaluator --> Result[Print the integer result]
```

To follow the demo in code, start with the [lexer](src/ast/lexer.rs), which records the source span of each token. The [parser](src/ast/parser.rs) skips whitespace and builds the tree. If parsing succeeds, the [evaluator](src/ast/evaluator.rs) walks the tree and computes each operation from its two operands.

## Future features

Possible next steps for the project include:

- variables
## License

Lexicographer is distributed under the [MIT License](LICENSE).
