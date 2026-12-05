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

fn part_one(input: &[(isize, isize)]) -> usize {
    let input_map = get_input_as_map(input);
    let mut map: HashMap<isize, Vec<(isize, isize)>> = HashMap::new();
    for (x, y) in input {
        map.entry(*y).or_default().push((*x, *y));
    }
    let mut count = 0;
    for (x, y) in input {
        for (x2, _) in map.get(y).unwrap().iter().filter(|(a, _)| a > x) {
            let length = x2 - x;
            if input_map.contains_key(&(*x, *y + length))
                && input_map.contains_key(&(*x + length, *y + length))
            {
                count += 1;
            }
        }
    }

    count
}

fn part_two(input: &[(isize, isize)]) -> usize {
    let mut count = 0;
    let input_map = get_input_as_map(input);
    for (x, y) in input {
        for (x_diff, y_diff) in get_diffs(input, x, y) {
            let x2 = x + x_diff;
            let y2 = y + y_diff;
            let x3 = x - y_diff;
            let y3 = y + x_diff;
            let x4 = x + x_diff - y_diff;
            let y4 = y + x_diff + y_diff;
            if x2 < 0 || y2 < 0 || x3 < 0 || y3 < 0 || x4 < 0 || y4 < 0 {
                break;
            }
            if input_map.contains_key(&(x2, y2))
                && input_map.contains_key(&(x3, y3))
                && input_map.contains_key(&(x4, y4))
            {
                count += 1;
            }
        }
    }

    count
}

fn get_input_as_map(input: &[(isize, isize)]) -> HashMap<(isize, isize), ()> {
    input
        .iter()
        .map(|a| (*a, ()))
        .collect::<HashMap<(isize, isize), ()>>()
}

fn get_diffs(input: &[(isize, isize)], x: &isize, y: &isize) -> Vec<(isize, isize)> {
    input
        .iter()
        .filter_map(|(x2, y2)| {
            if x2 > x && y2 >= y {
                Some((x2 - x, y2 - y))
            } else {
                None
            }
        })
        .collect()
}

fn parse(input: &str) -> Vec<(isize, isize)> {
    input
        .lines()
        .filter_map(|line| {
            let lijn = line.trim();
            if lijn.is_empty() { None } else { Some(lijn) }
        })
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| (x as isize, y as isize))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_1() {
        let testdata = r#"
        #...#
        .....
        .....
        .....
        #...#
        "#;
        assert_eq!(part_one(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_one_2() {
        let testdata = r#"
        .#..#
        .....
        .....
        .#..#
        .....
        "#;
        assert_eq!(part_one(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_one_3() {
        let testdata = r#"
        .....
        .....
        .##..
        .##..
        .....
        "#;
        assert_eq!(part_one(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_one_4() {
        let testdata = r#"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        "#;
        assert_eq!(part_one(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_one_5() {
        let testdata = r#"
        #..#
        .##.
        .##.
        #..#
        "#;
        assert_eq!(part_one(&parse(testdata)), 2);
    }

    #[test]
    fn test_part_one_6() {
        let testdata = r#"
        #...#
        .....
        ..#.#
        .....
        #.#.#
        "#;
        assert_eq!(part_one(&parse(testdata)), 2);
    }

    #[test]
    fn test_part_one_7() {
        let testdata = r#"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
        "#;
        assert_eq!(part_one(&parse(testdata)), 2);
    }

    #[test]
    fn test_part_one_8() {
        let testdata = r#"
        .##..
        .##.#
        .....
        #.##.
        ..##.
        "#;
        assert_eq!(part_one(&parse(testdata)), 2);
    }

    #[test]
    fn test_part_one_9() {
        let testdata = r#"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
        "#;
        assert_eq!(part_one(&parse(testdata)), 5);
    }

    #[test]
    fn test_part_one_10() {
        let testdata = r#"
        #####
        #####
        #####
        #####
        #####
        "#;
        assert_eq!(part_one(&parse(testdata)), 30);
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&parse(DATA)), 290);
    }

    #[test]
    fn test_part_two_testdata_1() {
        let testdata = r#"
        #...#
        .....
        .....
        .....
        #...#
        "#;
        assert_eq!(part_two(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_two_testdata_2() {
        let testdata = r#"
        .#...
        ....#
        .....
        #....
        ...#.
        "#;
        assert_eq!(part_two(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_two_testdata_3() {
        let testdata = r#"
        ..#..
        .....
        #...#
        .....
        ..#..
        "#;
        assert_eq!(part_two(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_two_testdata_4() {
        let testdata = r#"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
        "#;
        assert_eq!(part_two(&parse(testdata)), 1);
    }

    #[test]
    fn test_part_two_testdata_5() {
        let testdata = r#"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
        "#;
        assert_eq!(part_two(&parse(testdata)), 6);
    }

    #[test]
    fn test_part_two_testdata_6() {
        let testdata = r#"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
        "#;
        assert_eq!(part_two(&parse(testdata)), 6);
    }

    #[test]
    fn test_part_two_testdata_7() {
        let testdata = r#"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        "#;
        assert_eq!(part_two(&parse(testdata)), 5);
    }

    #[test]
    fn test_part_two_testdata_8() {
        let testdata = r#"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
        "#;
        assert_eq!(part_two(&parse(testdata)), 196);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&parse(DATA)), 1115);
    }
}
