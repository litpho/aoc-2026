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

fn part_two(input: Input) -> String {
    let input = Input {
        start: input.start + 100000000000000,
        ..input
    };
    solve(&input)
}

fn solve(input: &Input) -> String {
    let mut string = input.seed.clone();
    for i in 1.. {
        if string.len() >= input.start + input.length {
            break;
        }
        // string.push_str(&string[i-1..i+i-1].to_string());
        for j in (i - 1usize..i + i - 1).rev() {
            string.push(string.chars().nth(j).unwrap());
        }
        println!("{i} - {}", string);
    }

    string[input.start - 1usize..input.start + input.length - 1].to_string()
}

#[derive(Clone, Debug)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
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
    Input {
        seed,
        start,
        length,
    }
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

    // #[test]
    // fn test_part_two_testdata() {
    //     assert_eq!(part_two(parse(TESTDATA)), "edebcaac");
    // }

    // #[test]
    // fn test_part_two() {
    //     assert_eq!(part_two(parse(DATA)), 1759);
    // }
}
