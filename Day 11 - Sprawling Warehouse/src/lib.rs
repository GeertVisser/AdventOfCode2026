use std::collections::HashMap;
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

    pub fn eval(&self, regs: &HashMap<String, i64>) -> i64 {
        match self {
            Self::Lit(v) => *v,
            Self::Reg(name) => *regs.get(name).unwrap_or(&0),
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

impl BinOp {
    pub fn apply(self, lhs: i64, rhs: i64) -> i64 {
        match self {
            Self::Add => lhs + rhs,
            Self::Sub => lhs - rhs,
            Self::Mul => lhs * rhs,
            Self::Div => lhs / rhs,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    LessThan,               // <
    LessThanOrEqual,        // <=
    GreaterThan,            // >
    GreaterThanOrEqual,     // >=
    Equal,                  // ==
    NotEqual,               // !=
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

impl CmpOp {
    pub fn check(self, lhs: i64, rhs: i64) -> bool {
        match self {
            Self::LessThan => lhs < rhs,
            Self::LessThanOrEqual => lhs <= rhs,
            Self::GreaterThan => lhs > rhs,
            Self::GreaterThanOrEqual => lhs >= rhs,
            Self::Equal => lhs == rhs,
            Self::NotEqual => lhs != rhs,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    pub lhs: Operand,
    pub op: CmpOp,
    pub rhs: Operand,
}

impl Condition {
    pub fn parse(expr: &str) -> Result<Self, String> {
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

    pub fn is_met(&self, regs: &HashMap<String, i64>) -> bool {
        self.op.check(self.lhs.eval(regs), self.rhs.eval(regs))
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

        // Splits optioneel op " if "
        let (assign_part, cond_part) = match line.split_once(" if ") {
            Some((a, c)) => (a.trim(), Some(c.trim())),
            None => (line, None),
        };

        // Splits op "=" -> target en expressie
        let (target_str, expr_str) = assign_part
            .split_once('=')
            .ok_or_else(|| format!("Geen '=' gevonden in regel: '{line}'"))?;

        let target = target_str.trim().to_string();
        let expr_parts: Vec<&str> = expr_str.split_whitespace().collect();
        if expr_parts.len() != 3 {
            return Err(format!("Ongeldige expressie '{expr_str}' in regel: '{line}'"));
        }

        let lhs = Operand::parse(expr_parts[0])?;
        let op: BinOp = expr_parts[1].parse()?;
        let rhs = Operand::parse(expr_parts[2])?;

        let condition = match cond_part {
            Some(c) => Some(Condition::parse(c)?),
            None => None,
        };

        Ok(Self {
            target,
            lhs,
            op,
            rhs,
            condition,
        })
    }
}

#[derive(Debug, Clone, Default)]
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

    /// Voert het programma één keer uit vanaf een gegeven startwaarde voor `acc`.
    pub fn run_with_acc(&self, initial_acc: i64) -> HashMap<String, i64> {
        let mut regs = HashMap::new();
        regs.insert("acc".to_string(), initial_acc);

        for instr in &self.instructions {
            let should_run = instr
                .condition
                .as_ref()
                .is_none_or(|cond| cond.is_met(&regs));

            if should_run {
                let result = instr.op.apply(instr.lhs.eval(&regs), instr.rhs.eval(&regs));
                regs.insert(instr.target.clone(), result);
            }
        }

        regs
    }

    pub fn run(&self) -> i64 {
        *self.run_with_acc(0).get("acc").unwrap_or(&0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_example_program() {
        let prog = Program::parse(EXAMPLE).expect("Voorbeeld moet parsen");
        assert_eq!(prog.instructions.len(), 12);

        // Start acc = 0:
        // 0 -> +48 = 48 -> 1538-48 = 1490 -> 2109-1490 = 619 -> +513 = 1132
        // -> (>1554 false) -> 3937-1132 = 2805 -> 4773-2805 = 1968 -> (>2380 false)
        // -> 4765-1968 = 2797 -> (<2384 false) -> (<2385 false) -> -359 = 2438
        assert_eq!(prog.run(), 2438);
    }
}