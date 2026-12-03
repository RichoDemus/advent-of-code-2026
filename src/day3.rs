use aoc_runner_derive::aoc;

#[aoc(day3, part1)]
fn part1(input: &str) -> usize {
    let forest = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|ch| ch == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut squares = 0;

    for (r, row) in forest.iter().enumerate().take(forest.len() - 1) {
        for (c, col) in row.iter().enumerate().take(row.len() - 1) {
            if !col {
                continue;
            }

            // loop through different sizes
            for length in 1..(forest.len() - r).min(row.len() - c) {
                if forest[r][c]
                    && forest[r][c + length]
                    && forest[r + length][c]
                    && forest[r + length][c + length]
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[aoc(day3, part2)]
fn part2(input: &str) -> usize {
    let forest = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|ch| ch == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut squares = 0;

    for (r, row) in forest.iter().enumerate().take(forest.len() - 1) {
        for (c, col) in row.iter().enumerate().take(row.len() - 1) {
            if !col {
                continue;
            }
            let mut steps_forward = 1;
            while steps_forward + c < row.len() {
                let mut steps_right = 0;
                loop {
                    let next_tree_row = r + steps_right;
                    let next_tree_col = c + steps_forward;

                    if next_tree_row >= forest.len() || next_tree_col >= row.len() {
                        break;
                    }
                    //check other 3 trees
                    if forest
                        .get(next_tree_row)
                        .and_then(|row| row.get(next_tree_col))
                        .as_ref()
                        .is_some_and(|mby_tree| **mby_tree)
                    {
                        let next_tree_row = next_tree_row + steps_forward;
                        if next_tree_col < steps_right {
                            break;
                        }
                        let next_tree_col = next_tree_col - steps_right;
                        if forest
                            .get(next_tree_row)
                            .and_then(|row| row.get(next_tree_col))
                            .as_ref()
                            .is_some_and(|mby_tree| **mby_tree)
                        {
                            let next_tree_row = next_tree_row - steps_right;
                            if next_tree_col < steps_forward {
                                break;
                            }
                            let next_tree_col = next_tree_col - steps_forward;
                            if forest
                                .get(next_tree_row)
                                .and_then(|row| row.get(next_tree_col))
                                .as_ref()
                                .is_some_and(|mby_tree| **mby_tree)
                            {
                                squares += 1;
                            }
                        }
                    }

                    steps_right += 1;
                }

                steps_forward += 1;
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_part1() {
        let input = include_str!("../input/2026/day3.txt");
        assert_eq!(part1(input), 273);
    }

    #[test]
    fn verify_part2() {
        let input = include_str!("../input/2026/day3.txt");
        assert_eq!(part2(input), 972);
    }

    #[test]
    fn part1_provided_example() {
        assert_eq!(
            part1(
                r#"#...#
.....
.....
.....
#...#"#
            ),
            1
        );
        assert_eq!(
            part1(
                r#".#..#
.....
.....
.#..#
....."#
            ),
            1
        );
        assert_eq!(
            part1(
                r#".....
.....
.##..
.##..
....."#
            ),
            1
        );
        assert_eq!(
            part1(
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#
            ),
            1
        );
        assert_eq!(
            part1(
                r#"#.#.#
.....
#.#.#
.....
#.#.#"#
            ),
            5
        );
    }

    #[test]
    fn part2_provided_example() {
        assert_eq!(
            part2(
                r#"#...#
.....
.....
.....
#...#"#,
            ),
            1
        );
        assert_eq!(
            part2(
                r#".#...
....#
.....
#....
...#."#,
            ),
            1
        );
        assert_eq!(
            part2(
                r#"..#..
.....
#...#
.....
..#.."#,
            ),
            1
        );
        assert_eq!(
            part2(
                r#"....#..
.......
#......
.......
......#
.......
..#...."#,
            ),
            1
        );

        assert_eq!(
            part2(
                r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
            ),
            6
        );
        assert_eq!(
            part2(
                r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
            ),
            6
        );
        assert_eq!(
            part2(
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
            ),
            5
        );
        assert_eq!(
            part2(
                r#"#######
#######
#######
#######
#######
#######
#######"#,
            ),
            196
        );

        // make sure unrotated squares work
        assert_eq!(
            part1(
                r#"#...#
.....
.....
.....
#...#"#
            ),
            1
        );
        assert_eq!(
            part1(
                r#".#..#
.....
.....
.#..#
....."#
            ),
            1
        );
        assert_eq!(
            part1(
                r#".....
.....
.##..
.##..
....."#
            ),
            1
        );
        assert_eq!(
            part1(
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#
            ),
            1
        );
        assert_eq!(
            part1(
                r#"#.#.#
.....
#.#.#
.....
#.#.#"#
            ),
            5
        );
    }
}
