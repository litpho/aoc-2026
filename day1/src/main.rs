use itertools::Itertools;
use std::cmp::Ordering;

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

    let (took, result) = took::took(|| part_two(&input));
    println!("Result part two: {result}");
    println!("Time spent: {took}");
}

fn part_one(input: &[usize]) -> usize {
    solve(input, |a, b| b.1.cmp(&a.1))
}

fn part_two(input: &[usize]) -> usize {
    solve(input, |a, b| a.1.cmp(&b.1))
}

fn solve(
    input: &[usize],
    comparator: impl FnMut(&(usize, usize), &(usize, usize)) -> Ordering,
) -> usize {
    input
        .iter()
        .counts_by(|&n| n)
        .into_iter()
        .sorted_by(comparator)
        .take(3)
        .map(|n| n.0)
        .product()
}

fn parse(input: &str) -> Vec<usize> {
    input.lines().map(|s| s.parse::<usize>().unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = include_str!("test.txt");

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse(TESTDATA)), 186276);
    }

    #[test]
    fn test_part_one() {
        let input = parse(DATA);
        assert_eq!(part_one(&input), 51261734);
    }

    #[test]
    fn test_part_two_testdata() {
        let input = parse(TESTDATA);
        assert_eq!(part_two(&input), 193050);
    }

    #[test]
    fn test_part_two() {
        let input = parse(DATA);
        assert_eq!(part_two(&input), 317759715);
    }
}
