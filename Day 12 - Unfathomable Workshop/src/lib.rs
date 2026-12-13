pub mod grid;
pub mod parser;
pub mod solver;

#[cfg(test)]
mod tests {
    use crate::grid::render_map;
    use crate::parser::parse_schematic;
    use crate::solver::solve_shortest_crossing;

    const EXAMPLE_SCHEMATIC: &str = r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn test_example_part1() {
        let rooms = parse_schematic(EXAMPLE_SCHEMATIC).expect("Voorbeeld moet parsen");
        assert_eq!(rooms.len(), 4);

        // 0 recursieve expansies (alleen T in recursive mode + mundane deploy = 25x25)
        let steps_0 = solve_shortest_crossing(&rooms, 'T', 0).unwrap();
        assert_eq!(steps_0, 40);

        // 8 recursieve expansies (9_765_625 x 9_765_625)
        let steps_8 = solve_shortest_crossing(&rooms, 'T', 8).unwrap();
        assert_eq!(steps_8, 19_472_200);

        // Check dat render_map op depth 1 nog steeds 25x25 is
        let rendered = render_map(&rooms, 'T', 1).unwrap();
        assert_eq!(rendered.lines().count(), 25);
    }
}