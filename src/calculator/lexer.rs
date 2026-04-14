use std::iter::Peekable;
use std::str::Chars;

use crate::calculator::{
    error::CalculatorError,
    token::{Operator, Token},
};

pub fn tokenize(input: &str) -> Result<Vec<Token>, CalculatorError> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }

        match ch {
            '+' => tokens.push(Token::Operator(Operator::Add)),
            '-' if is_unary_minus_context(&tokens) => {
                if chars.peek().is_some_and(|next| next.is_ascii_digit()) {
                    tokens.push(Token::Number(read_number(&mut chars, ch)?));
                } else if chars.peek() == Some(&'(') {
                    tokens.push(Token::Number(0));
                    tokens.push(Token::Operator(Operator::Sub));
                } else {
                    tokens.push(Token::Operator(Operator::Sub));
                }
            }
            '-' => tokens.push(Token::Operator(Operator::Sub)),
            '*' => tokens.push(Token::Operator(Operator::Mul)),
            '/' => tokens.push(Token::Operator(Operator::Div)),
            '^' => tokens.push(Token::Operator(Operator::Pow)),
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            '0'..='9' => tokens.push(Token::Number(read_number(&mut chars, ch)?)),
            _ => return Err(CalculatorError::InvalidChar(ch)),
        }
    }

    Ok(tokens)
}

fn is_unary_minus_context(tokens: &[Token]) -> bool {
    tokens.last().is_none_or(|token| !token.can_end_value())
}

fn read_number(chars: &mut Peekable<Chars<'_>>, first: char) -> Result<i128, CalculatorError> {
    let mut literal = String::from(first);
    while let Some(next) = chars.next_if(|c| c.is_ascii_digit()) {
        literal.push(next);
    }
    Ok(literal.parse()?)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::calculator::token::Operator;

    #[test]
    fn expression() {
        assert_eq!(
            tokenize("1+2*3"),
            Ok(vec![
                Token::Number(1),
                Token::Operator(Operator::Add),
                Token::Number(2),
                Token::Operator(Operator::Mul),
                Token::Number(3)
            ])
        );
    }

    #[test]
    fn number() {
        assert_eq!(tokenize("123"), Ok(vec![Token::Number(123)]));
    }

    #[test]
    fn negative_number() {
        assert_eq!(tokenize("-123"), Ok(vec![Token::Number(-123)]));
        assert_eq!(
            tokenize("5-123"),
            Ok(vec![
                Token::Number(5),
                Token::Operator(Operator::Sub),
                Token::Number(123)
            ])
        );
        assert_eq!(
            tokenize("5+-123"),
            Ok(vec![
                Token::Number(5),
                Token::Operator(Operator::Add),
                Token::Number(-123)
            ])
        );
    }

    #[test]
    fn invalid_number() {
        assert_eq!(tokenize("123s"), Err(CalculatorError::InvalidChar('s')));
    }

    #[test]
    fn unary_minus_before_parentheses() {
        assert_eq!(
            tokenize("-(-2)"),
            Ok(vec![
                Token::Number(0),
                Token::Operator(Operator::Sub),
                Token::LParen,
                Token::Number(-2),
                Token::RParen
            ])
        );
    }
}
