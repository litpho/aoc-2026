use color_eyre::eyre::{Result, eyre};
use itertools::Itertools;

const DATA: &str = include_str!("input.txt");

fn main() {
    let (took, result) = took::took(|| parse(DATA));
    println!("Time spent parsing: {took}");
    let input = result;

    let (took, result) = took::took(|| part_one(&input));
    println!("Result part one: {result}");
    println!("Time spent: {took}");

    let (took, result) = took::took(|| parse(DATA));
    println!("Time spent parsing: {took}");
    let input = result;

    let (took, result) = took::took(|| part_two(input));
    println!("Result part two: {result}");
    println!("Time spent: {took}");
}

fn part_one(input: &[Vec<char>]) -> usize {
    input.iter().map(|line| solve(line).unwrap()).sum()
}

fn part_two(input: Vec<Vec<char>>) -> usize {
    solve(&input.into_iter().concat()).unwrap()
}

fn solve(line: &[char]) -> Result<usize> {
    for chunk_size in 1..=line.len() {
        if solve_chunk(line, chunk_size) {
            return Ok(chunk_size);
        }
    }

    Err(eyre!("No solution found"))
}

fn solve_chunk(line: &[char], chunk_size: usize) -> bool {
    for chunk_index in 0..chunk_size {
        let mut idx = 0;
        let mut last_char = None;
        while chunk_index + chunk_size * idx < line.len() {
            let current = line[chunk_index + chunk_size * idx];
            if current != '?' {
                if let Some(c) = last_char
                    && c != current
                {
                    return false;
                }
                last_char = Some(current);
            }
            idx += 1;
        }
    }

    true
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = include_str!("test.txt");
    const TESTDATA2: &str = include_str!("test2.txt");

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse(TESTDATA)), 16);
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&parse(DATA)), 7947);
    }

    #[test]
    fn test_part_two_testdata() {
        assert_eq!(part_two(parse(TESTDATA2)), 16);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(parse(DATA)), 1759);
    }
}
