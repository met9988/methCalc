use crate::calculator::{
    error::CalculatorError, evaluator::evaluate_rpn, lexer::tokenize, parser::to_rpn,
};

mod error;
mod evaluator;
mod lexer;
mod parser;
mod token;

pub fn calculate(input: &str) -> Result<i128, CalculatorError> {
    let tokens = tokenize(input)?;
    evaluate_rpn(to_rpn(tokens)?)
}

#[cfg(test)]
mod tests {
    use super::calculate;
    use crate::calculator::error::CalculatorError;

    #[test]
    fn evaluates_negative_addition() {
        assert_eq!(calculate("1+-2"), Ok(-1));
    }

    #[test]
    fn rejects_negative_exponents() {
        assert_eq!(calculate("2^-3"), Err(CalculatorError::InvalidExponent(-3)));
    }

    #[test]
    fn rejects_empty_parentheses() {
        assert_eq!(calculate("()"), Err(CalculatorError::InvalidExpression));
    }

    #[test]
    fn rejects_incomplete_expression() {
        assert_eq!(calculate("1+"), Err(CalculatorError::NotEnoughOperands));
    }

    #[test]
    fn supports_unary_minus_before_parentheses() {
        assert_eq!(calculate("-(-2)"), Ok(2));
    }

    #[test]
    fn supports_large_integer_literals() {
        assert_eq!(
            calculate("12 * 123123423432534"),
            Ok(1_477_481_081_190_408)
        );
        assert_eq!(
            calculate("12 * 12321345353534535436554765"),
            Ok(147_856_144_242_414_425_238_657_180)
        );
    }

    #[test]
    fn reports_overflow_instead_of_panicking() {
        assert_eq!(calculate("12^32905545"), Err(CalculatorError::Overflow));
    }
}
