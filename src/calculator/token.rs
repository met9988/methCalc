#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Token {
    Number(i128),
    Operator(Operator),
    LParen,
    RParen,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

impl Operator {
    pub fn precedence(self) -> u8 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
            Self::Pow => 3,
        }
    }

    pub fn is_left_associative(self) -> bool {
        self != Self::Pow
    }
}

impl Token {
    pub fn can_end_value(self) -> bool {
        matches!(self, Self::Number(_) | Self::RParen)
    }
}
