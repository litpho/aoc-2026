use std::collections::HashMap;
use winnow::{
    Parser,
    ascii::{alpha1, digit1, line_ending, space1},
    combinator::{alt, preceded, separated, separated_pair},
};

const DATA: &str = include_str!("input.txt");

#[allow(const_item_mutation)]
fn main() -> color_eyre::Result<()> {
    let (took, result) = took::took(|| parse(&mut DATA));
    println!("Time spent parsing: {took}");
    let input = result.unwrap();

    let (took, result) = took::took(|| part_one(&input));
    println!("Result part one: {result:?}");
    println!("Time spent: {took}");

    // let (took, result) = took::took(|| parse(DATA));
    // println!("Time spent parsing: {took}");
    // let input = result;
    //
    // let (took, result) = took::took(|| part_two(input));
    // println!("Result part two: {result}");
    // println!("Time spent: {took}");

    Ok(())
}

fn part_one<'i>(input: &[(&'i str, Location<'i>)]) -> (isize, isize) {
    // println!("Input: {input:?}");
    let mut found: HashMap<&str, (isize, isize)> = HashMap::new();
    let mut unsolved = vec![];
    for (key, location) in input {
        match location {
            Location::At(c) => {
                found.insert(*key, (c.0 as isize, c.1 as isize));
            }
            Location::From(k, x, y) => {
                unsolved.push((*key, vec![*k], Decision::From(*k, *x, *y)));
            }
            Location::Between(k1, k2) => {
                unsolved.push((*key, vec![*k1, *k2], Decision::Between(*k1, *k2)))
            }
        }
    }

    // println!("Found: {found:?}");
    // println!("Unsolved: {unsolved:?}");
    // println!();

    let mut shovel_found = false;
    let mut count = 0;
    while !shovel_found && !unsolved.is_empty() && count < 100 {
        count += 1;
        for i in (0..unsolved.len()).rev() {
            // println!("Found: {found:?}");
            // println!("{} {count} - {unsolved:?}", unsolved.len());
            match unsolved[i].2 {
                Decision::From(key, dx, dy) => {
                    if let Some((x, y)) = found.get(&key) {
                        println!(
                            "{} = {dx},{dy} from {key} = {},{}",
                            unsolved[i].0,
                            x + dx,
                            y + dy
                        );
                        if unsolved[i].0 == "SHOVEL" {
                            shovel_found = true;
                        }
                        found.insert(unsolved[i].0, (x + dx, y + dy));
                        unsolved.remove(i);
                    }
                }
                Decision::Between(k1, k2) => {
                    let a = found.get(&k1);
                    let b = found.get(unsolved[i].0);
                    let c = found.get(&k2);

                    // println!("Checking between {:?}, {a:?}, {b:?}, {c:?}", unsolved[i]);
                    let mut to_insert = None;
                    if let Some((xa, ya)) = a
                        && let Some((xb, yb)) = b
                    {
                        // ab known
                        let c = (xb + (xb - xa), yb + (yb - ya));
                        println!("ab {k2} -> ({xa},{ya}) - ({xb},{yb}), ({},{})", c.0, c.1);
                        to_insert = Some((k2, (c.0, c.1)));
                        if k2 == "SHOVEL" {
                            shovel_found = true;
                        }
                        unsolved.remove(i);
                    } else if let Some((xa, ya)) = a
                        && let Some((xc, yc)) = c
                    {
                        // ac known
                        let b = (xa + (xc - xa) / 2, ya + (yc - ya) / 2);
                        println!("ac {} -> ({xa},{ya}) - ({},{}), ({xc},{yc})", unsolved[i].0, b.0, b.1);
                        to_insert = Some((unsolved[i].0, (b.0, b.1)));
                        if unsolved[i].0 == "SHOVEL" {
                            shovel_found = true;
                        }
                        unsolved.remove(i);
                    } else if let Some((xb, yb)) = a
                        && let Some((xc, yc)) = c
                    {
                        // bc known
                        let a = (xb - (xc - xb), yb - (yc - yb));
                        println!("bc {k1} -> ({},{}) - ({xb},{yb}), ({xc},{yc})", a.0, a.1);
                        to_insert = Some((k1, (a.0, a.1)));
                        if k1 == "SHOVEL" {
                            shovel_found = true;
                        }
                        unsolved.remove(i);
                    }
                    if let Some((key, value)) = to_insert {
                        found.insert(key, value);
                    }
                }
            }
        }
    }

    // panic!();

    found.get("SHOVEL").unwrap().to_owned()
}

#[derive(Clone, Debug)]
enum Decision<'a> {
    From(&'a str, isize, isize),
    Between(&'a str, &'a str),
}

fn part_two(_input: &[(&str, Location)]) -> (usize, usize) {
    todo!()
}

#[derive(Copy, Clone, Debug)]
struct Coord(usize, usize);

impl From<(&str, &str)> for Coord {
    fn from(coord: (&str, &str)) -> Self {
        Coord(coord.0.parse().unwrap(), coord.1.parse().unwrap())
    }
}

#[derive(Clone, Debug)]
enum Location<'a> {
    At(Coord),
    From(&'a str, isize, isize),
    Between(&'a str, &'a str),
}

fn parse<'i>(input: &mut &'i str) -> winnow::ModalResult<Vec<(&'i str, Location<'i>)>> {
    separated(1.., parse_line, line_ending).parse_next(input)
}

fn parse_line<'i>(line: &mut &'i str) -> winnow::ModalResult<(&'i str, Location<'i>)> {
    separated_pair(alpha1, space1, alt((at, from, between))).parse_next(line)
}

fn at<'i>(line: &mut &'i str) -> winnow::ModalResult<Location<'i>> {
    preceded("is at ", coord).map(Location::At).parse_next(line)
}

fn from<'i>(line: &mut &'i str) -> winnow::ModalResult<Location<'i>> {
    preceded("is ", separated_pair(delta, " from ", alpha1))
        .map(|((x, y), key)| Location::From(key, x, y))
        .parse_next(line)
}

fn delta(line: &mut &str) -> winnow::ModalResult<(isize, isize)> {
    separated_pair(delta_value, ",", delta_value).parse_next(line)
}

fn delta_value(line: &mut &str) -> winnow::ModalResult<isize> {
    (alt(("+", "-")), digit1)
        .try_map(|(a, b): (&str, &str)| format!("{a}{b}").parse::<isize>())
        .parse_next(line)
}

fn between<'i>(line: &mut &'i str) -> winnow::ModalResult<Location<'i>> {
    preceded(
        "is between ",
        separated_pair(alpha1, " and ", alpha1).map(|(a, b): (&str, &str)| Location::Between(a, b)),
    )
    .parse_next(line)
}

fn coord(line: &mut &str) -> winnow::ModalResult<Coord> {
    separated_pair(digit1, ",", digit1)
        .map(Coord::from)
        .parse_next(line)
}

#[cfg(test)]
#[allow(const_item_mutation)]
mod tests {
    use super::*;

    const TESTDATA: &str = include_str!("test.txt");

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&parse(&mut TESTDATA).unwrap()), (10185, 13797));
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&parse(&mut DATA).unwrap()), (18916, 12073));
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
