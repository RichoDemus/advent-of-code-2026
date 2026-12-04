use aoc_runner_derive::aoc;
use std::collections::HashSet;

#[aoc(day4, part1)]
fn part1(input: &str) -> usize {
    input.trim().lines().map(part1_solve).sum()
}

fn part1_solve(input: &str) -> usize {
    let input = format!(
        "{}{}",
        input,
        (0..input.len()).map(|_| '?').collect::<String>()
    );
    let barcode = input.trim().chars().collect::<Vec<_>>();

    for length in 1..=barcode.len() / 2 {
        let chunks = barcode.chunks(length).collect::<Vec<_>>();
        if is_valid(&chunks) {
            return length;
        }
    }

    todo!()
}

fn is_valid(chunks: &Vec<&[char]>) -> bool {
    let length = chunks[0].len();
    for i in 0..length {
        let asd = chunks
            .iter()
            .map(|chunk| chunk.get(i).copied().unwrap_or('?'))
            .filter(|&c| c != '?')
            .collect::<HashSet<_>>();
        if asd.len() > 1 {
            return false;
        }
    }
    true
}

#[aoc(day4, part2)]
fn part2(input: &str) -> usize {
    part1_solve(input.replace('\n', "").as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_part1() {
        let input = include_str!("../input/2026/day4.txt");
        assert_eq!(part1(input), 7909);
    }

    #[test]
    fn verify_part2() {
        let input = include_str!("../input/2026/day4.txt");
        assert_eq!(part2(input), 1989);
    }

    #[test]
    fn part1_provided_example() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
        assert_eq!(part1("rrr"), 1);
        assert_eq!(part1("rv"), 2);
    }

    #[test]
    fn part2_provided_example() {
        let result = part2(
            r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#,
        );

        assert_eq!(result, 16)
    }
}
