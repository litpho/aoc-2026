use itertools::Itertools;
use pathfinding::prelude::astar;
use std::collections::{HashMap, HashSet};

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

fn part_one(input: &[(usize, Vec<usize>)]) -> usize {
    let data = Data::new(input);
    let corners = data.corners();

    let first_line = data.shortest(&corners[0], corners[1]);

    let (first_line, second_line) = if first_line.1 == data.side() {
        let second_line = data.shortest(&corners[2], corners[3]);
        (first_line, second_line)
    } else {
        let first_line = data.shortest(&corners[0], corners[2]);
        let second_line = data.shortest(&corners[1], corners[3]);
        (first_line, second_line)
    };

    let line = data.shortest(&middle(&first_line), middle(&second_line));

    middle(&line)
}

fn middle(line: &(Vec<usize>, usize)) -> usize {
    line.0[line.1 / 2]
}

struct Data {
    heuristic: usize,
    map: HashMap<usize, HashSet<usize>>,
}

impl Data {
    fn new(input: &[(usize, Vec<usize>)]) -> Self {
        let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
        for (start, connections) in input {
            let set = map.entry(*start).or_default();
            for conn in connections {
                set.insert(*conn);
            }
            for conn in connections {
                map.entry(*conn).or_default().insert(*start);
            }
        }

        let heuristic = map.keys().len().isqrt() - 1;
        Self { heuristic, map }
    }

    fn corners(&self) -> Vec<usize> {
        self.map
            .iter()
            .filter_map(|(k, v)| if v.len() == 2 { Some(k) } else { None })
            .copied()
            .collect_vec()
    }

    fn side(&self) -> usize {
        self.heuristic
    }

    fn shortest(&self, start: &usize, goal: usize) -> (Vec<usize>, usize) {
        astar(
            start,
            |p| self.successors(p),
            |_| self.heuristic,
            |&a| a == goal,
        )
        .unwrap()
    }

    fn successors(&self, p: &usize) -> Vec<(usize, usize)> {
        self.map
            .get(p)
            .unwrap()
            .iter()
            .copied()
            .map(|p| (p, 1usize))
            .collect_vec()
    }
}

fn part_two(input: &[(usize, Vec<usize>)]) -> usize {
    todo!()
}

fn parse(input: &str) -> Vec<(usize, Vec<usize>)> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let (start, rest) = line.split_once('-').unwrap();
    let connections = rest.split(',').map(|s| s.parse().unwrap()).collect_vec();

    (start.parse().unwrap(), connections)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = include_str!("test.txt");

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse(TESTDATA)), 6);
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&parse(DATA)), 1625);
    }

    // #[test]
    // fn test_part_two_testdata() {
    //     assert_eq!(part_two(parse(TESTDATA2)), 16);
    // }
    //
    // #[test]
    // fn test_part_two() {
    //     assert_eq!(part_two(parse(DATA)), 1759);
    // }
}
