use crate::calculator::{
    error::CalculatorError,
    token::{Operator, Token},
};

pub fn evaluate_rpn(rpn: Vec<Token>) -> Result<i128, CalculatorError> {
    let mut stack = Vec::new();

    for token in rpn {
        match token {
            Token::Number(value) => stack.push(value),
            Token::Operator(operator) => {
                let result = apply_operator(operator, &mut stack)?;
                stack.push(result);
            }
            Token::LParen | Token::RParen => return Err(CalculatorError::InvalidExpression),
        }
    }

    match stack.as_slice() {
        [result] => Ok(*result),
        _ => Err(CalculatorError::InvalidExpression),
    }
}

fn apply_operator(operator: Operator, stack: &mut Vec<i128>) -> Result<i128, CalculatorError> {
    let b = stack.pop().ok_or(CalculatorError::NotEnoughOperands)?;
    let a = stack.pop().ok_or(CalculatorError::NotEnoughOperands)?;

    match operator {
        Operator::Add => a.checked_add(b).ok_or(CalculatorError::Overflow),
        Operator::Sub => a.checked_sub(b).ok_or(CalculatorError::Overflow),
        Operator::Mul => a.checked_mul(b).ok_or(CalculatorError::Overflow),
        Operator::Div => {
            if b == 0 {
                return Err(CalculatorError::DivisionByZero);
            }
            Ok(a / b)
        }
        Operator::Pow => {
            if b < 0 {
                return Err(CalculatorError::InvalidExponent(b));
            }
            let exponent = u32::try_from(b).map_err(|_| CalculatorError::Overflow)?;
            a.checked_pow(exponent).ok_or(CalculatorError::Overflow)
        }
    }
}

#[cfg(test)]
mod test {
    use crate::calculator::{lexer::tokenize, parser::to_rpn};

    use super::*;

    #[test]
    fn simple() {
        let t = tokenize("1+2").unwrap();
        let t = to_rpn(t).unwrap();
        assert_eq!(evaluate_rpn(t), Ok(3));
    }

    #[test]
    fn incomplete_expression() {
        let t = to_rpn(tokenize("1+").unwrap()).unwrap();
        assert_eq!(evaluate_rpn(t), Err(CalculatorError::NotEnoughOperands));
    }

    #[test]
    fn division_by_zero() {
        let t = to_rpn(tokenize("8/0").unwrap()).unwrap();
        assert_eq!(evaluate_rpn(t), Err(CalculatorError::DivisionByZero));
    }
}
