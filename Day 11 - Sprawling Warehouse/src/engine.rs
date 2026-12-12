use crate::parser::{BinOp, CmpOp, Condition, Instruction, Operand, Program};
use std::collections::{HashMap, HashSet};

/// Evalueert een operand tegen de huidige registerwaarden.
fn eval_operand(operand: &Operand, regs: &HashMap<String, i64>) -> i64 {
    match operand {
        Operand::Lit(v) => *v,
        Operand::Reg(name) => *regs.get(name).unwrap_or(&0),
    }
}

/// Voert een rekenkundige operator uit.
fn apply_bin_op(op: BinOp, lhs: i64, rhs: i64) -> i64 {
    match op {
        BinOp::Add => lhs + rhs,
        BinOp::Sub => lhs - rhs,
        BinOp::Mul => lhs * rhs,
        BinOp::Div => lhs / rhs,
    }
}

/// Controleert of een vergelijking waar is.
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

/// Controleert of een conditie klopt voor de gegeven registers.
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

/// Berekent voor één instructie welke startwaarden van `acc` ná deze regel `target_acc` opleveren.
fn invert_instruction(instr: &Instruction, target_acc: i64) -> Result<Vec<i64>, String> {
    let mut candidates = Vec::with_capacity(2);

    let condition_holds_for = |acc_val: i64| -> bool {
        let mut regs = HashMap::new();
        regs.insert(instr.target.clone(), acc_val);
        instr
            .condition
            .as_ref()
            .is_none_or(|cond| is_condition_met(cond, &regs))
    };

    // Pad A: de instructie IS uitgevoerd
    let inverted = match (&instr.lhs, instr.op, &instr.rhs) {
        (Operand::Reg(r), BinOp::Add, Operand::Lit(x)) if r == &instr.target => {
            Some(target_acc - x)
        }
        (Operand::Lit(x), BinOp::Add, Operand::Reg(r)) if r == &instr.target => {
            Some(target_acc - x)
        }
        (Operand::Reg(r), BinOp::Sub, Operand::Lit(x)) if r == &instr.target => {
            Some(target_acc + x)
        }
        (Operand::Lit(x), BinOp::Sub, Operand::Reg(r)) if r == &instr.target => {
            Some(x - target_acc)
        }
        (Operand::Reg(r), BinOp::Mul, Operand::Lit(x)) if r == &instr.target && *x != 0 => {
            (target_acc % x == 0).then_some(target_acc / x)
        }
        _ => {
            return Err(format!(
                "Instructie kan niet automatisch worden omgekeerd: {:?}",
                instr
            ));
        }
    };

    if let Some(prev) = inverted {
        if condition_holds_for(prev) {
            candidates.push(prev);
        }
    }

    // Pad B: de instructie is NIET uitgevoerd (alleen mogelijk als er een `if` was én onwaar was)
    if instr.condition.is_some() && !condition_holds_for(target_acc) {
        candidates.push(target_acc);
    }

    Ok(candidates)
}

/// Zoekt alle geldige startwaarden voor `acc` die na het hele programma op `target_acc` eindigen (Part 2).
pub fn find_initial_acc_values(program: &Program, target_acc: i64) -> Result<Vec<i64>, String> {
    let mut current = HashSet::new();
    current.insert(target_acc);

    for instr in program.instructions.iter().rev() {
        let mut next = HashSet::new();
        for &val in &current {
            for prev in invert_instruction(instr, val)? {
                next.insert(prev);
            }
        }
        current = next;
    }

    let mut sorted: Vec<i64> = current.into_iter().collect();
    sorted.sort_unstable();
    Ok(sorted)
}