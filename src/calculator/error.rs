use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum CalculatorError {
    InvalidChar(char),
    InvalidNumber(ParseIntError),
    InvalidParen,
    DivisionByZero,
    InvalidExpression,
    InvalidExponent(i128),
    NotEnoughOperands,
    Overflow,
}

impl From<ParseIntError> for CalculatorError {
    fn from(err: ParseIntError) -> Self {
        Self::InvalidNumber(err)
    }
}

impl fmt::Display for CalculatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidChar(ch) => write!(f, "invalid character '{ch}'"),
            Self::InvalidNumber(_) => write!(f, "invalid integer literal"),
            Self::InvalidParen => write!(f, "mismatched parentheses"),
            Self::DivisionByZero => write!(f, "division by zero"),
            Self::InvalidExpression => write!(f, "invalid expression"),
            Self::InvalidExponent(exponent) => {
                write!(f, "negative exponent {exponent} is not supported")
            }
            Self::NotEnoughOperands => write!(f, "not enough operands for operator"),
            Self::Overflow => write!(f, "integer overflow"),
        }
    }
}

impl std::error::Error for CalculatorError {}
