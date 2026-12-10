use itertools::{Itertools, repeat_n};
use pathfinding::prelude::bfs;

const DATA: &str = include_str!("input.txt");

fn main() {
    let (took, result) = took::took(|| parse(DATA));
    println!("Time spent parsing: {took}");
    let input = result;

    let (took, result) = took::took(|| part_one(&input));
    println!("Result part one: {result}");
    println!("Time spent: {took}");

    // let (took, result) = took::took(|| parse(DATA));
    // println!("Time spent parsing: {took}");
    // let input = result;
    //
    // let (took, result) = took::took(|| part_two(input));
    // println!("Result part two: {result}");
    // println!("Time spent: {took}");
}

fn part_one(input: &[Command]) -> usize {
    repeat_n(input, 3)
        .multi_cartesian_product()
        .map(|commands| solve(&commands))
        .unique()
        .sum()
}

fn part_two(input: &[Command]) -> usize {
    repeat_n(input, 3)
        .multi_cartesian_product()
        .map(|commands| solve(&commands))
        .unique()
        .sum()
}

struct Pos<'a>(usize, &'a [Command]);

impl<'a> Pos<'a> {
    fn successors(&self) -> Vec<Self> {
        vec![]
    }
}

fn solve(commands: &[&Command]) -> usize {
    let mut value = 0;
    for command in commands {
        match command {
            Command::Backspace => {
                let mut s = value.to_string();
                value = if s.pop().is_some() {
                    if s.is_empty() { 0 } else { s.parse().unwrap() }
                } else {
                    0
                };
            }
            Command::Divide(divisor) => {
                value /= divisor;
            }
            Command::Multiply(multiplicand) => {
                value *= multiplicand;
            }
            Command::Number(num) => {
                let mut s = value.to_string();
                s.push_str(num.to_string().as_str());
                value = s.parse().unwrap();
            }
            Command::Octal => {
                value = format!("{value:o}").parse().unwrap();
            }
            Command::Replace(from, to) => {
                value = value
                    .to_string()
                    .replace(from.to_string().as_str(), to.to_string().as_str())
                    .parse()
                    .unwrap();
            }
        }
    }

    value
}

#[derive(Clone, Debug)]
enum Command {
    Backspace,
    Divide(usize),
    Multiply(usize),
    Number(usize),
    Octal,
    Replace(usize, usize),
}

fn parse(input: &str) -> Vec<Command> {
    input
        .split_whitespace()
        .map(|bracketed| {
            let inside = &bracketed[1..bracketed.len() - 1];
            if inside == "bksp" {
                return Command::Backspace;
            }
            if inside == "oct" {
                return Command::Octal;
            }
            if let Some(stripped) = inside.strip_prefix('/') {
                return Command::Divide(stripped.parse().unwrap());
            }
            if let Some(stripped) = inside.strip_prefix('*') {
                return Command::Multiply(stripped.parse().unwrap());
            }
            if let Some((a, b)) = inside.split_once("->") {
                return Command::Replace(a.parse().unwrap(), b.parse().unwrap());
            }

            Command::Number(inside.parse().unwrap())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = include_str!("test.txt");

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse(TESTDATA)), 4268);
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&parse(DATA)), 24710);
    }

    #[test]
    fn test_part_two_testdata() {
        assert_eq!(part_two(&parse(TESTDATA)), 35332647);
    }

    // #[test]
    // fn test_part_two() {
    //     assert_eq!(part_two(parse(DATA)), 1759);
    // }
}
