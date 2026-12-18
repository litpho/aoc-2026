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

fn part_one(input: &Input) -> String {
    solve(input)
}

fn part_two(mut input: Input) -> String {
    input.security_start = 100_000_000_000_000;
    solve(&input)
}
fn solve(input: &Input) -> String {
    let mut solutions = (input.start()..input.end()).collect_vec();
    let mut target = input.end();

    while solutions.iter().any(|s| s > &input.seed_length()) {
        let triangle = get_triangle(input.seed_length(), target);
        for target_idx in solutions.iter_mut() {
            if let Some(new_target) = calc_new_target_idx(*target_idx, triangle) {
                *target_idx = new_target;
            }
        }
        target = *solutions.iter().max().unwrap();
    }

    solutions
        .iter()
        .map(|i| &input.seed[*i - 1..*i])
        .collect::<String>()
}

fn calc_new_target_idx(target_idx: usize, triangle: Triangle) -> Option<usize> {
    if target_idx <= triangle.prev || target_idx > triangle.curr {
        return None;
    }

    Some(triangle.curr - triangle.prev + triangle.curr.abs_diff(target_idx))
}

#[derive(Clone, Copy, Debug)]
struct Triangle {
    prev: usize,
    curr: usize,
}

fn get_triangle(seed_length: usize, min_size: usize) -> Triangle {
    let mut length = 0;
    for i in 1usize.. {
        let prev_length = length;
        length += i;
        if length >= min_size - seed_length {
            return Triangle {
                prev: seed_length + prev_length,
                curr: seed_length + length,
            };
        }
    }

    panic!("Can't get here");
}

#[derive(Clone, Debug)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
    security_start: usize,
}

impl Input {
    fn new(seed: String, start: usize, length: usize) -> Self {
        Self {
            seed,
            start,
            length,
            security_start: 0,
        }
    }

    fn start(&self) -> usize {
        self.security_start + self.start
    }

    fn end(&self) -> usize {
        self.start() + self.length
    }

    fn seed_length(&self) -> usize {
        self.seed.len()
    }
}

fn parse(input: &str) -> Input {
    let lines = input.lines().collect_vec();
    let seed = lines
        .first()
        .map(|line| line.strip_prefix("Seed: ").unwrap())
        .unwrap()
        .to_string();
    let start = lines
        .get(1)
        .map(|line| {
            line.strip_prefix("Password start: ")
                .unwrap()
                .parse()
                .unwrap()
        })
        .unwrap();
    let length = lines
        .get(2)
        .map(|line| {
            line.strip_prefix("Password length: ")
                .unwrap()
                .parse()
                .unwrap()
        })
        .unwrap();
    Input::new(seed, start, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = include_str!("test.txt");

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse(TESTDATA)), "dceacbed");
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&parse(DATA)), "pwdqrbdgkpbqrgkp");
    }

    #[test]
    fn test_part_two_testdata() {
        assert_eq!(part_two(parse(TESTDATA)), "edebcaac");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(parse(DATA)), "pwrgkbpwdqrggdbp");
    }
}
