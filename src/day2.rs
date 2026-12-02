use aoc_runner_derive::aoc;

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[aoc(day2, part1)]
fn part1(input: &str) -> usize {
    calc_part1_distance(input)
}

fn calc_part1_distance(program: &str) -> usize {
    let mut distance = 0;
    let mut pos = 0;

    'op: for operation in program.trim().chars() {
        loop {
            pos += 1;
            distance += 1;
            if pos == PATTERN.len() {
                pos = 0;
            }
            if PATTERN[pos] == operation {
                continue 'op;
            }
        }
    }

    distance
}

#[aoc(day2, part2)]
fn part2(program: &str) -> usize {
    let mut distance = 0;
    let mut pos = 0;
    let mut program: Vec<char> = program.trim().chars().collect();

    'next: while !program.is_empty() {
        let current_char = PATTERN[pos];
        let distances = get_distances(current_char);
        for (waypoint, delta_distance) in distances {
            if program.contains(&waypoint) {
                program.remove(program.iter().position(|&c| c == waypoint).unwrap());
                distance += delta_distance;
                pos += delta_distance;
                while pos >= PATTERN.len() {
                    pos -= PATTERN.len();
                }
                continue 'next;
            }
        }
    }
    distance
}
// roygbv roygbv
fn get_distances(waypoint: char) -> Vec<(char, usize)> {
    match waypoint {
        'r' => vec![('r', 6), ('v', 5), ('b', 4), ('g', 3), ('y', 2), ('o', 1)],
        'b' => vec![('b', 6), ('g', 5), ('y', 4), ('o', 3), ('r', 2), ('v', 1)],
        'y' => vec![('y', 6), ('o', 5), ('r', 4), ('v', 3), ('b', 2), ('g', 1)],
        'v' => vec![('v', 6), ('b', 5), ('g', 4), ('y', 3), ('o', 2), ('r', 1)],
        'g' => vec![('g', 6), ('y', 5), ('o', 4), ('r', 3), ('v', 2), ('b', 1)],
        'o' => vec![('o', 6), ('r', 5), ('v', 4), ('b', 3), ('g', 2), ('y', 1)],
        _ => todo!("not yet implemented: {waypoint:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_part1() {
        let input = include_str!("../input/2026/day2.txt");
        assert_eq!(part1(input), 3937);
    }

    #[test]
    fn verify_part2() {
        let input = include_str!("../input/2026/day2.txt");
        assert_eq!(part2(input), 6397);
    }

    #[test]
    fn part1_provided_example() {
        assert_eq!(calc_part1_distance("obbvb"), 16);
        assert_eq!(calc_part1_distance("roygbv"), 11);
        assert_eq!(calc_part1_distance("vbgyor"), 30);
        assert_eq!(calc_part1_distance("vvvvvv"), 35);
    }

    #[test]
    fn part2_provided_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
