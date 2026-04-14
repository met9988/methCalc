use crate::calculator::{error::CalculatorError, token::Token};

pub fn to_rpn(input: Vec<Token>) -> Result<Vec<Token>, CalculatorError> {
    let mut stack = Vec::new();
    let mut output = Vec::new();

    for token in input {
        match token {
            Token::Number(_) => output.push(token),
            Token::Operator(current) => {
                while let Some(Token::Operator(on_stack)) = stack.last().copied() {
                    if on_stack.precedence() > current.precedence()
                        || (on_stack.precedence() == current.precedence()
                            && current.is_left_associative())
                    {
                        output.push(stack.pop().expect("operator must be present"));
                    } else {
                        break;
                    }
                }
                stack.push(Token::Operator(current));
            }
            Token::LParen => stack.push(Token::LParen),
            Token::RParen => {
                let mut paren_found = false;
                while let Some(token) = stack.pop() {
                    if token == Token::LParen {
                        paren_found = true;
                        break;
                    }
                    output.push(token);
                }
                if !paren_found {
                    return Err(CalculatorError::InvalidParen);
                }
            }
        }
    }

    while let Some(token) = stack.pop() {
        if matches!(token, Token::LParen | Token::RParen) {
            return Err(CalculatorError::InvalidParen);
        }
        output.push(token);
    }

    Ok(output)
}

#[cfg(test)]
mod test {
    use crate::calculator::{
        lexer::tokenize,
        token::{Operator, Token},
    };

    use super::*;

    #[test]
    fn paren() {
        let tokens = vec![Token::LParen, Token::Number(123), Token::RParen];
        assert_eq!(to_rpn(tokens), Ok(vec![Token::Number(123)]));
    }

    #[test]
    fn expression() {
        let tokens = tokenize("(1+2)*3").unwrap();
        assert_eq!(
            to_rpn(tokens),
            Ok(vec![
                Token::Number(1),
                Token::Number(2),
                Token::Operator(Operator::Add),
                Token::Number(3),
                Token::Operator(Operator::Mul)
            ])
        );
    }

    #[test]
    fn invalid_paren() {
        let tokens = tokenize("(1+2*3").unwrap();
        assert_eq!(to_rpn(tokens), Err(CalculatorError::InvalidParen));

        let tokens = tokenize("(1+2*3)))").unwrap();
        assert_eq!(to_rpn(tokens), Err(CalculatorError::InvalidParen));
    }
}
