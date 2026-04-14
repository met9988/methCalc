# methCalc

Small Rust CLI calculator for integer expressions.

## How it works

`methCalc` tokenizes the input, converts it to Reverse Polish Notation with the **Shunting Yard algorithm**, and then evaluates the RPN expression with a stack-based evaluator.

Supported operators: `+`, `-`, `*`, `/`, `^`, and parentheses.

## Dependencies

This project uses **no third-party libraries**. It depends only on the Rust standard library.

## Run

```bash
cargo run
```

Type an expression and press Enter. Type `q` to quit.
