use aoc_runner_derive::aoc;
use std::collections::HashMap;

#[aoc(day1, part1)]
fn part1(input: &str) -> usize {
    let counts: HashMap<u32, u32> = input.lines().map(|id| id.parse::<u32>().unwrap()).fold(
        HashMap::new(),
        |mut left, right| {
            left.entry(right).and_modify(|e| *e += 1).or_insert(1);
            left
        },
    );

    let mut switched = counts
        .into_iter()
        .map(|(number, count)| (count, number))
        .collect::<Vec<(u32, u32)>>();

    switched.sort_unstable();
    switched.reverse();

    (switched[0].1 * switched[1].1 * switched[2].1) as usize
}

#[aoc(day1, part2)]
fn part2(input: &str) -> usize {
    let counts: HashMap<u32, u32> = input.lines().map(|id| id.parse::<u32>().unwrap()).fold(
        HashMap::new(),
        |mut left, right| {
            left.entry(right).and_modify(|e| *e += 1).or_insert(1);
            left
        },
    );

    let mut switched = counts
        .into_iter()
        .map(|(number, count)| (count, number))
        .collect::<Vec<(u32, u32)>>();

    switched.sort_unstable();

    (switched[0].1 * switched[1].1 * switched[2].1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_part1() {
        let input = include_str!("../input/2026/day1.txt");
        assert_eq!(part1(input), 16309368);
    }

    #[test]
    fn verify_part2() {
        let input = include_str!("../input/2026/day1.txt");
        assert_eq!(part2(input), 60294190);
    }

    #[test]
    fn part1_provided_example() {
        let result = part1(
            r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#,
        );

        assert_eq!(result, 186276)
    }

    #[test]
    fn part2_provided_example() {
        let result = part2(
            r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#,
        );

        assert_eq!(result, 193050)
    }
}
