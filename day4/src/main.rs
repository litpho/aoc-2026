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
    let mut count = 0;
    for line in input {
        let solve = solve3(line);
        count += solve;
    }

    count
}

fn part_two(input: Vec<Vec<char>>) -> usize {
    let line = input.into_iter().concat();
    solve3(&line)
}

fn solve3(line: &[char]) -> usize {
    for chunk in 1..=line.len() {
        if solve_chunk(line, chunk) {
            return chunk;
        }
    }

    panic!("Can't solve line")
}

fn solve_chunk(line: &[char], chunk: usize) -> bool {
    for i in 0..chunk {
        let mut idx = 0;
        let mut last_char = None;
        while i + chunk * idx < line.len() {
            let current = line[i + chunk * idx];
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
