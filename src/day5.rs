use crate::day5::Button::{Append, Backspace, Divide, Multiply, Oct, Replace};
use anyhow::{Context, Error, Result};
use aoc_runner_derive::aoc;
use std::collections::{HashSet, VecDeque};
use std::fmt::{Debug, Display, Formatter};

#[derive(Copy, Clone)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

impl TryFrom<&str> for Button {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value == "[bksp]" {
            Ok(Backspace)
        } else if value == "[oct]" {
            Ok(Oct)
        } else if value.contains('*') {
            (value.as_bytes()[2] as char)
                .to_digit(10)
                .context("Failed to parse button number")
                .map(|v| Multiply(v as usize))
        } else if value.contains('/') {
            (value.as_bytes()[2] as char)
                .to_digit(10)
                .context("Failed to parse button number")
                .map(|v| Divide(v as usize))
        } else if value.contains("->") {
            (value.as_bytes()[1] as char)
                .to_digit(10)
                .zip((value.as_bytes()[4] as char).to_digit(10))
                .context("Failed to parse button number")
                .map(|(old, new)| Replace(old as usize, new as usize))
        } else {
            (value.as_bytes()[1] as char)
                .to_digit(10)
                .context("Failed to parse button number")
                .map(|v| Append(v as usize))
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{}]",
            match self {
                Append(d) => format!("{d}"),
                Multiply(d) => format!("*{d}"),
                Divide(d) => format!("/{d}"),
                Replace(o, n) => format!("{o}->{n}"),
                Oct => "oct".to_string(),
                Backspace => "bksp".to_string(),
            }
        )
    }
}

impl Debug for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

#[aoc(day5, part1)]
fn part1(input: &str) -> usize {
    let buttons = input
        .trim()
        .split_ascii_whitespace()
        .map(TryInto::try_into)
        .collect::<Result<Vec<Button>>>()
        .unwrap();
    println!("Buttons:\n{input}\n{buttons:?}");

    let mut results = HashSet::new();
    #[allow(clippy::needless_range_loop)]
    for i in 0..buttons.len() {
        results.insert(calc(&[buttons[i]]));
    }
    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            results.insert(calc(&[buttons[i], buttons[j]]));
        }
    }
    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            for k in 0..buttons.len() {
                results.insert(calc(&[buttons[i], buttons[j], buttons[k]]));
            }
        }
    }

    results.iter().sum()
}

fn calc(buttons: &[Button]) -> usize {
    let mut number = 0;

    for button in buttons {
        number = perform(number, *button);
    }
    // println!("\tCalculating: {} => {number}", buttons.iter().map(|b| b.to_string()).collect::<String>());
    number
}

fn perform(number: usize, button: Button) -> usize {
    let res = match button {
        Append(digit) if number == 0 => digit,
        Append(digit) => number * 10 + digit,
        Multiply(digit) => number * digit,
        Divide(digit) => number / digit,
        Replace(old, new) => {
            // println!("\t\t\tcurr: {number}");

            let old2 = format!("{old}");
            let new2 = format!("{new}");
            let string = number.to_string();
            // println!("\t\t\tstring: {string}");
            let replaced = string.replace(old2.as_str(), new2.as_str());
            // println!("\t\t\tr: {old2} -> {new2}");
            // println!("\t\t\treplaced: {replaced}");
            replaced.parse::<usize>().unwrap()
        }
        Oct => format!("{number:o}").as_str().parse::<usize>().unwrap(),
        Backspace => number / 10,
    };
    // println!("\t\tProcessing {number} + {button} => {res}");
    res
}

#[aoc(day5, part2)]
fn part2(input: &str) -> usize {
    let buttons = input
        .trim()
        .split_ascii_whitespace()
        .map(TryInto::try_into)
        .collect::<Result<Vec<Button>>>()
        .unwrap();
    println!("Buttons:\n{input}\n{buttons:?}");

    let mut work_queue = buttons
        .iter()
        .copied()
        .map(|b| Work {
            number: 0,
            previous_buttons: vec![],
            next_button: b,
        })
        .collect::<VecDeque<_>>();
    let mut processed_numbers = HashSet::new();
    let mut results = HashSet::new();

    println!("Work queue:\n{work_queue:?}");
    while !work_queue.is_empty() {
        // println!("queue size: {}", work_queue.len());
        let Work {
            number,
            mut previous_buttons,
            next_button,
        } = work_queue.pop_front().unwrap();
        if let Multiply(_) = next_button
            && number == 0
        {
            continue;
        }
        let new_number = perform(number, next_button);
        if new_number > 9999 {
            continue;
        }
        // println!("\t{number} + {next_button} => {new_number}");
        results.insert(new_number);
        processed_numbers.insert(number);
        if processed_numbers.contains(&new_number) {
            continue;
        }
        previous_buttons.push(next_button);
        let mut next_operations = buttons
            .iter()
            .copied()
            .map(|b| Work {
                number: new_number,
                previous_buttons: previous_buttons.clone(),
                next_button: b,
            })
            .collect::<VecDeque<_>>();
        work_queue.append(&mut next_operations);
    }

    results.iter().sum()
}

#[derive(Debug)]
struct Work {
    number: usize,
    previous_buttons: Vec<Button>,
    next_button: Button,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_part1() {
        let input = include_str!("../input/2026/day5.txt");
        assert_eq!(part1(input), 23691);
    }

    #[test]
    fn verify_part2() {
        let input = include_str!("../input/2026/day5.txt");
        assert_eq!(part2(input), 41317490);
    }

    #[test]
    fn part1_provided_example() {
        assert_eq!(calc(&[Append(9), Oct, Append(9)]), 119);
        assert_eq!(calc(&[Append(9), Multiply(9), Replace(1, 9)]), 89);

        let result = part1("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(result, 4268);
    }

    #[test]
    fn part2_provided_example() {
        let result = part2("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(result, 35332647)
    }
    #[test]
    fn my_test() {
        let result = part2("[9] [*9]");

        assert_eq!(result, 68985)
    }
}
