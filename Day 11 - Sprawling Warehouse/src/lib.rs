pub mod engine;
pub mod parser;

#[cfg(test)]
mod tests {
    use crate::engine::{count_initial_acc_values, execute_forward, find_initial_acc_intervals};
    use crate::parser::Program;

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
    fn test_part1_example() {
        let program = Program::parse(EXAMPLE).expect("Voorbeeld moet parsen");
        assert_eq!(program.instructions.len(), 12);

        let regs = execute_forward(&program, 2026);
        assert_eq!(regs.get("acc"), Some(&3545));
    }

    #[test]
    fn test_part2_example() {
        let program = Program::parse(EXAMPLE).expect("Voorbeeld moet parsen");
        let intervals = find_initial_acc_intervals(&program, 2026).expect("Reverse moet slagen");
        let count = count_initial_acc_values(&program, 2026).unwrap();

        assert_eq!(count, 40);

        let expanded: Vec<i64> = intervals
            .into_iter()
            .flat_map(|iv| iv.lo..=iv.hi)
            .collect();

        assert_eq!(
            expanded,
            vec![
                412, 415, 416, 421, 422, 423, 424, 429, 430, 433,
                438, 441, 442, 447, 448, 449, 450, 455, 456, 459,
                460, 463, 464, 469, 470, 471, 472, 477, 478, 481,
                486, 489, 490, 495, 496, 497, 498, 503, 504, 507
            ]
        );

        for id in expanded {
            assert_eq!(execute_forward(&program, id).get("acc"), Some(&2026));
        }
    }
}