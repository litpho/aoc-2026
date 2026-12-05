use itertools::{Itertools, repeat_n};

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

fn part_one(input: &[Vec<char>]) -> usize {
    let mut count = 0;
    for line in input {
        let (wildcards, chars) = analyse(line);
        let targets = generate_target(line, &wildcards, &chars);
        let solve = solve(&targets);
        count += solve;
    }

    count
}

fn part_two(_input: &[Vec<char>]) -> usize {
    todo!()
}

fn solve(targets: &[Vec<char>]) -> usize {
    let mut min = 100;
    for target in targets {
        for i in 1..=target.len() {
            if i < min
                && target[0..i]
                    .iter()
                    .cycle()
                    .take(target.len())
                    .copied()
                    .collect::<Vec<char>>()
                    .eq(target)
            {
                min = i;
            }
        }
    }

    min
}

fn generate_target(input: &[char], wildcards: &[usize], chars: &[char]) -> Vec<Vec<char>> {
    let mut result = vec![];
    for perm in repeat_n(chars.iter(), wildcards.len()).multi_cartesian_product() {
        let mut output = input.to_owned();
        for (i, wildcard) in wildcards.iter().enumerate() {
            output[*wildcard] = *perm[i];
        }
        result.push(output.to_vec());
    }

    result
}

fn analyse(input: &[char]) -> (Vec<usize>, Vec<char>) {
    let wildcards = input
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| if c == '?' { Some(i) } else { None })
        .collect();
    let mut chars: Vec<char> = input
        .iter()
        .filter_map(|&c| if c == '?' { None } else { Some(c) })
        .unique()
        .collect();
    if chars.is_empty() {
        chars.push('r');
    }

    (wildcards, chars)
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

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse(TESTDATA)), 16);
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&parse(DATA)), 7947);
    }

    // #[test]
    // fn test_part_two_testdata() {
    //     assert_eq!(part_two(&parse(TESTDATA)), 16);
    // }

    // #[test]
    // fn test_part_two() {
    //     let input = parse(DATA);
    //     assert_eq!(part_two(&input), 5833);
    // }
}
