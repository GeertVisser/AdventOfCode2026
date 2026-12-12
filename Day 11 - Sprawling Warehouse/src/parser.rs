use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    Lit(i64),
    Reg(String),
}

impl Operand {
    pub fn parse(token: &str) -> Result<Self, String> {
        let token = token.trim();
        if let Ok(val) = token.parse::<i64>() {
            Ok(Self::Lit(val))
        } else if !token.is_empty() {
            Ok(Self::Reg(token.to_string()))
        } else {
            Err("Lege operand".to_string())
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl FromStr for BinOp {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "+" => Ok(Self::Add),
            "-" => Ok(Self::Sub),
            "*" => Ok(Self::Mul),
            "/" => Ok(Self::Div),
            other => Err(format!("Onbekende rekenoperator: '{other}'")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    Equal,
    NotEqual,
}

impl FromStr for CmpOp {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "<" => Ok(Self::LessThan),
            "<=" => Ok(Self::LessThanOrEqual),
            ">" => Ok(Self::GreaterThan),
            ">=" => Ok(Self::GreaterThanOrEqual),
            "==" | "=" => Ok(Self::Equal),
            "!=" => Ok(Self::NotEqual),
            other => Err(format!("Onbekende vergelijkingsoperator: '{other}'")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    pub lhs: Operand,
    pub op: CmpOp,
    pub rhs: Operand,
}

impl FromStr for Condition {
    type Err = String;

    fn from_str(expr: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = expr.split_whitespace().collect();
        if parts.len() != 3 {
            return Err(format!("Ongeldige conditie: '{expr}'"));
        }
        Ok(Self {
            lhs: Operand::parse(parts[0])?,
            op: parts[1].parse()?,
            rhs: Operand::parse(parts[2])?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub target: String,
    pub lhs: Operand,
    pub op: BinOp,
    pub rhs: Operand,
    pub condition: Option<Condition>,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let line = line.trim();

        let (assign_part, cond_part) = match line.split_once(" if ") {
            Some((a, c)) => (a.trim(), Some(c.trim())),
            None => (line, None),
        };

        let (target_str, expr_str) = assign_part
            .split_once('=')
            .ok_or_else(|| format!("Geen '=' gevonden in regel: '{line}'"))?;

        let target = target_str.trim().to_string();
        let expr_parts: Vec<&str> = expr_str.split_whitespace().collect();
        if expr_parts.len() != 3 {
            return Err(format!("Ongeldige expressie '{expr_str}' in regel: '{line}'"));
        }

        Ok(Self {
            target,
            lhs: Operand::parse(expr_parts[0])?,
            op: expr_parts[1].parse()?,
            rhs: Operand::parse(expr_parts[2])?,
            condition: cond_part.map(Condition::from_str).transpose()?,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Program {
    pub instructions: Vec<Instruction>,
}

impl Program {
    pub fn parse(input: &str) -> Result<Self, String> {
        let instructions = input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(Instruction::from_str)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { instructions })
    }
}