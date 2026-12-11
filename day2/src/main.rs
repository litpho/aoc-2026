use itertools::Itertools;
use std::collections::HashMap;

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

fn part_one(input: &[char]) -> usize {
    let m = calc_map();
    let mut distance = 0;
    let mut current = 'r';
    for next in input.iter() {
        distance += m.get(&(current, *next)).unwrap();
        current = *next;
    }

    distance
}

fn part_two(input: &[char]) -> usize {
    let m = calc_map();
    let mut counts = input.iter().map(|c| c.to_owned()).counts();

    let mut distance = 0;
    let mut current = 'r';
    while let Some(next) = "vbgyor"
        .chars()
        .cycle()
        .skip_while(|c| c != &current)
        .take(6)
        .find(|c| counts.get(c).unwrap_or(&0usize) > &0usize)
    {
        distance += m[&(current, next)];
        counts.entry(next).and_modify(|count| *count -= 1);
        current = next;
    }

    distance
}

fn calc_map() -> HashMap<(char, char), usize> {
    let vec = "roygbv".chars().collect::<Vec<char>>();
    vec.iter()
        .enumerate()
        .flat_map(|(i, start)| {
            vec.iter()
                .cycle()
                .enumerate()
                .skip(i)
                .take(6)
                .map(move |(idx, end)| {
                    let mut dist = idx - i;
                    if dist == 0 {
                        dist = 6;
                    }
                    ((*start, *end), dist)
                })
        })
        .collect()
}

fn parse(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse("obbvb")), 16);
        assert_eq!(part_one(&parse("roygbv")), 11);
        assert_eq!(part_one(&parse("vbgyor")), 30);
        assert_eq!(part_one(&parse("vvvvvv")), 35);
    }

    #[test]
    fn test_part_one() {
        let input = parse(DATA);
        assert_eq!(part_one(&input), 3559);
    }

    #[test]
    fn test_part_two_testdata() {
        assert_eq!(part_two(&parse("rybryb")), 32);
        assert_eq!(part_two(&parse("vrvbvg")), 33);
        assert_eq!(part_two(&parse("groovyyoyo")), 55);
        assert_eq!(part_two(&parse("roygbvroygbvroygbv")), 103);
    }

    #[test]
    fn test_part_two() {
        let input = parse(DATA);
        assert_eq!(part_two(&input), 5833);
    }
}
