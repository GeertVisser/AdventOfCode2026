use crate::parser::{BinOp, CmpOp, Condition, Instruction, Operand, Program};
use std::collections::HashMap;

fn eval_operand(operand: &Operand, regs: &HashMap<String, i64>) -> i64 {
    match operand {
        Operand::Lit(v) => *v,
        Operand::Reg(name) => *regs.get(name).unwrap_or(&0),
    }
}

fn apply_bin_op(op: BinOp, lhs: i64, rhs: i64) -> i64 {
    match op {
        BinOp::Add => lhs + rhs,
        BinOp::Sub => lhs - rhs,
        BinOp::Mul => lhs * rhs,
        BinOp::Div => lhs / rhs,
    }
}

fn check_cmp_op(op: CmpOp, lhs: i64, rhs: i64) -> bool {
    match op {
        CmpOp::LessThan => lhs < rhs,
        CmpOp::LessThanOrEqual => lhs <= rhs,
        CmpOp::GreaterThan => lhs > rhs,
        CmpOp::GreaterThanOrEqual => lhs >= rhs,
        CmpOp::Equal => lhs == rhs,
        CmpOp::NotEqual => lhs != rhs,
    }
}

fn is_condition_met(cond: &Condition, regs: &HashMap<String, i64>) -> bool {
    let lhs = eval_operand(&cond.lhs, regs);
    let rhs = eval_operand(&cond.rhs, regs);
    check_cmp_op(cond.op, lhs, rhs)
}

/// Voert een programma voorwaarts uit (Part 1).
pub fn execute_forward(program: &Program, initial_acc: i64) -> HashMap<String, i64> {
    let mut regs = HashMap::new();
    regs.insert("acc".to_string(), initial_acc);

    for instr in &program.instructions {
        let should_run = instr
            .condition
            .as_ref()
            .is_none_or(|cond| is_condition_met(cond, &regs));

        if should_run {
            let lhs = eval_operand(&instr.lhs, &regs);
            let rhs = eval_operand(&instr.rhs, &regs);
            let result = apply_bin_op(instr.op, lhs, rhs);
            regs.insert(instr.target.clone(), result);
        }
    }

    regs
}

/// Een inclusief interval `[lo, hi]` van geldige `acc`-waarden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Interval {
    pub lo: i64,
    pub hi: i64,
}

impl Interval {
    pub const fn new(lo: i64, hi: i64) -> Option<Self> {
        if lo <= hi {
            Some(Self { lo, hi })
        } else {
            None
        }
    }

    pub const fn len(self) -> i128 {
        (self.hi as i128) - (self.lo as i128) + 1
    }

    fn intersect(self, other: Interval) -> Option<Interval> {
        Interval::new(self.lo.max(other.lo), self.hi.min(other.hi))
    }
}

fn condition_bounds(cond: &Condition, target: &str) -> Result<(Vec<Interval>, Vec<Interval>), String> {
    let (op, k) = match (&cond.lhs, cond.op, &cond.rhs) {
        (Operand::Reg(r), op, Operand::Lit(k)) if r == target => (op, *k),
        (Operand::Lit(k), op, Operand::Reg(r)) if r == target => {
            let flipped = match op {
                CmpOp::LessThan => CmpOp::GreaterThan,
                CmpOp::LessThanOrEqual => CmpOp::GreaterThanOrEqual,
                CmpOp::GreaterThan => CmpOp::LessThan,
                CmpOp::GreaterThanOrEqual => CmpOp::LessThanOrEqual,
                other => other,
            };
            (flipped, *k)
        }
        _ => return Err(format!("Niet-ondersteunde conditie voor interval-solver: {:?}", cond)),
    };

    const MIN: i64 = i64::MIN / 4;
    const MAX: i64 = i64::MAX / 4;

    let (true_ranges, false_ranges) = match op {
        CmpOp::LessThan => (
            vec![Interval::new(MIN, k - 1)],
            vec![Interval::new(k, MAX)],
        ),
        CmpOp::LessThanOrEqual => (
            vec![Interval::new(MIN, k)],
            vec![Interval::new(k + 1, MAX)],
        ),
        CmpOp::GreaterThan => (
            vec![Interval::new(k + 1, MAX)],
            vec![Interval::new(MIN, k)],
        ),
        CmpOp::GreaterThanOrEqual => (
            vec![Interval::new(k, MAX)],
            vec![Interval::new(MIN, k - 1)],
        ),
        CmpOp::Equal => (
            vec![Interval::new(k, k)],
            vec![Interval::new(MIN, k - 1), Interval::new(k + 1, MAX)],
        ),
        CmpOp::NotEqual => (
            vec![Interval::new(MIN, k - 1), Interval::new(k + 1, MAX)],
            vec![Interval::new(k, k)],
        ),
    };

    Ok((
        true_ranges.into_iter().flatten().collect(),
        false_ranges.into_iter().flatten().collect(),
    ))
}

fn invert_interval(instr: &Instruction, target_range: Interval) -> Result<Vec<Interval>, String> {
    let mut out = Vec::new();

    let pre_exec = match (&instr.lhs, instr.op, &instr.rhs) {
        (Operand::Reg(r), BinOp::Add, Operand::Lit(x)) if r == &instr.target => {
            Interval::new(target_range.lo - x, target_range.hi - x)
        }
        (Operand::Lit(x), BinOp::Add, Operand::Reg(r)) if r == &instr.target => {
            Interval::new(target_range.lo - x, target_range.hi - x)
        }
        (Operand::Reg(r), BinOp::Sub, Operand::Lit(x)) if r == &instr.target => {
            Interval::new(target_range.lo + x, target_range.hi + x)
        }
        (Operand::Lit(x), BinOp::Sub, Operand::Reg(r)) if r == &instr.target => {
            Interval::new(x - target_range.hi, x - target_range.lo)
        }
        _ => {
            return Err(format!(
                "Instructie wordt niet ondersteund door interval-solver: {:?}",
                instr
            ));
        }
    };

    match &instr.condition {
        None => {
            if let Some(r) = pre_exec {
                out.push(r);
            }
        }
        Some(cond) => {
            let (true_bounds, false_bounds) = condition_bounds(cond, &instr.target)?;

            if let Some(r) = pre_exec {
                for &tb in &true_bounds {
                    if let Some(clipped) = r.intersect(tb) {
                        out.push(clipped);
                    }
                }
            }

            for &fb in &false_bounds {
                if let Some(clipped) = target_range.intersect(fb) {
                    out.push(clipped);
                }
            }
        }
    }

    Ok(out)
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable();

    let mut merged = Vec::with_capacity(intervals.len());
    let mut current = intervals[0];

    for next in intervals.into_iter().skip(1) {
        if next.lo <= current.hi + 1 {
            current.hi = current.hi.max(next.hi);
        } else {
            merged.push(current);
            current = next;
        }
    }
    merged.push(current);
    merged
}

/// Berekent alle geldige start-intervallen van `acc` die na het programma op `target_acc` eindigen.
pub fn find_initial_acc_intervals(
    program: &Program,
    target_acc: i64,
) -> Result<Vec<Interval>, String> {
    let mut intervals = vec![Interval {
        lo: target_acc,
        hi: target_acc,
    }];

    for instr in program.instructions.iter().rev() {
        let mut next = Vec::new();
        for iv in intervals {
            next.extend(invert_interval(instr, iv)?);
        }
        intervals = merge_intervals(next);
    }

    Ok(intervals)
}

/// Telt het totaal aantal geldige startwaarden van `acc` die op `target_acc` eindigen (Part 2).
pub fn count_initial_acc_values(program: &Program, target_acc: i64) -> Result<i128, String> {
    let intervals = find_initial_acc_intervals(program, target_acc)?;
    Ok(intervals.iter().map(|iv| iv.len()).sum())
}