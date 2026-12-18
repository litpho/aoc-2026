use std::cmp::PartialEq;

const DATA: &str = include_str!("input.txt");

fn main() {
    let (took, result) = took::took(|| parse(DATA));
    println!("Time spent parsing: {took}");
    let mut input = result;

    let (took, result) = took::took(|| part_one(&mut input));
    println!("Result part one: {result}");
    println!("Time spent: {took}");

    // let (took, result) = took::took(|| parse(DATA));
    // println!("Time spent parsing: {took}");
    // let input = result;
    //
    // let (took, result) = took::took(|| part_two(&input));
    // println!("Result part two: {result}");
    // println!("Time spent: {took}");
}

fn part_one(grid: &mut Grid) -> usize {
    // println!("Input: {grid:?}");
    loop {
        let mut to_modify: Vec<(Coord, Type)> = vec![];
        for (coord, _) in grid.iter().filter(|(_, typ)| *typ == Type::Damaged) {
            // println!("Checking {coord:?}");
            let mut conn = Connections::default();
            // Up
            if let Some(typ) = grid.get(coord.x as isize, coord.y as isize - 1)
                && ![
                    Type::Obstruction,
                    Type::Horizontal,
                    Type::UpLeft,
                    Type::UpRight,
                ]
                .contains(typ)
            {
                conn.up = if *typ == Type::Damaged {
                    Some(false)
                } else {
                    Some(true)
                };
            }
            // Right
            if let Some(typ) = grid.get(coord.x as isize + 1, coord.y as isize)
                && ![
                    Type::Obstruction,
                    Type::Vertical,
                    Type::DownRight,
                    Type::UpRight,
                ]
                .contains(typ)
            {
                conn.right = if *typ == Type::Damaged {
                    Some(false)
                } else {
                    Some(true)
                };
            }
            // Down
            if let Some(typ) = grid.get(coord.x as isize, coord.y as isize + 1)
                && ![
                    Type::Obstruction,
                    Type::Horizontal,
                    Type::DownLeft,
                    Type::DownRight,
                ]
                .contains(typ)
            {
                conn.down = if *typ == Type::Damaged {
                    Some(false)
                } else {
                    Some(true)
                };
            }
            // Left
            if let Some(typ) = grid.get(coord.x as isize - 1, coord.y as isize)
                && ![
                    Type::Obstruction,
                    Type::Vertical,
                    Type::UpLeft,
                    Type::DownLeft,
                ]
                .contains(typ)
            {
                conn.left = if *typ == Type::Damaged {
                    Some(false)
                } else {
                    Some(true)
                };
            }
            // println!("Connections: {conn:?}");
            if let Some(symbol) = conn.try_symbol() {
                // println!(
                //     "{},{} has two connections: {conn:?} -> {symbol:?}",
                //     coord.x, coord.y
                // );
                to_modify.push((coord, symbol));
            }
        }
        if to_modify.is_empty() {
            break;
        }
        for (coord, typ) in to_modify {
            grid.change_symbol(coord.x, coord.y, typ);
        }
    }

    // draw_grid(grid);

    grid.count()
}

// fn part_two(input: &Grid) -> usize {
//
// }

#[allow(dead_code)]
fn draw_grid(grid: &Grid) {
    for row in grid.squares.iter() {
        for typ in row {
            let symbol = match typ {
                Type::Obstruction => '#',
                Type::Damaged => '.',
                Type::Vertical => '|',
                Type::Horizontal => '-',
                Type::DownRight => 'F',
                Type::DownLeft => '7',
                Type::UpRight => 'L',
                Type::UpLeft => 'J',
            };
            print!("{symbol}");
        }
        println!();
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Type {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

#[derive(Clone, Copy, Debug, Default)]
struct Connections {
    up: Option<bool>,
    down: Option<bool>,
    left: Option<bool>,
    right: Option<bool>,
}

impl Connections {
    fn try_symbol(&self) -> Option<Type> {
        // count certain
        let mut up = self.up.unwrap_or(false);
        let mut right = self.right.unwrap_or(false);
        let mut down = self.down.unwrap_or(false);
        let mut left = self.left.unwrap_or(false);
        let mut count = up as usize + right as usize + down as usize + left as usize;
        if count != 2 {
            // println!("Uncertain: {self:?}");
            up = self.up.is_some();
            right = self.right.is_some();
            down = self.down.is_some();
            left = self.left.is_some();
            count = up as usize + right as usize + down as usize + left as usize;
        } else {
            // println!("Certain: {self:?}");
        }

        if count != 2 {
            return None;
        }

        Some(self.symbol(up, right, down, left))
    }

    fn symbol(&self, up: bool, right: bool, down: bool, left: bool) -> Type {
        if up && down {
            Type::Vertical
        } else if left && right {
            Type::Horizontal
        } else if down && right {
            Type::DownRight
        } else if down && left {
            Type::DownLeft
        } else if up && right {
            Type::UpRight
        } else if up && left {
            Type::UpLeft
        } else {
            println!("Connections: {self:?}");
            panic!("Aaaaaaaah");
        }
    }
}

#[derive(Debug)]
struct Grid {
    squares: Vec<Vec<Type>>,
    width: usize,
    height: usize,
}

impl Grid {
    fn new(squares: Vec<Vec<Type>>) -> Grid {
        let height = squares.len();
        let width = squares[0].len();

        Grid {
            squares,
            width,
            height,
        }
    }

    fn iter(&self) -> GridIterator<'_> {
        GridIterator::new(self)
    }

    fn get(&self, x: isize, y: isize) -> Option<&Type> {
        if x < 0 || y < 0 || x > self.width as isize || y > self.height as isize {
            None
        } else {
            self.squares
                .get(y as usize)
                .and_then(|row| row.get(x as usize))
        }
    }

    fn change_symbol(&mut self, x: usize, y: usize, typ: Type) {
        if let Some(square) = self.squares.get_mut(y).and_then(|row| row.get_mut(x)) {
            *square = typ;
        }
    }

    fn count(&self) -> usize {
        self.iter()
            .map(|(coord, typ)| {
                let multiplier = 1 + coord.y + coord.x * 1000;
                let symbol_cost = match typ {
                    Type::Obstruction => 0,
                    Type::Damaged => 0,
                    Type::Vertical => 2,
                    Type::Horizontal => 3,
                    Type::DownRight => 5,
                    Type::DownLeft => 7,
                    Type::UpRight => 11,
                    Type::UpLeft => 13,
                };
                multiplier * symbol_cost
            })
            .sum()
    }
}

struct GridIterator<'a> {
    x: usize,
    y: usize,
    grid: &'a Grid,
}

impl<'a> GridIterator<'a> {
    fn new(grid: &'a Grid) -> Self {
        GridIterator { grid, x: 0, y: 0 }
    }
}

impl<'a> Iterator for GridIterator<'a> {
    type Item = (Coord, Type);

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(typ) = self
            .grid
            .squares
            .get(self.y)
            .and_then(|row| row.get(self.x))
        {
            if self.y == self.grid.height {
                return None;
            }
            let result = (
                Coord {
                    x: self.x,
                    y: self.y,
                },
                *typ,
            );
            // println!("{result:?}");
            self.x += 1;
            if self.x == self.grid.width {
                self.x = 0;
                self.y += 1;
            }
            Some(result)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Coord {
    x: usize,
    y: usize,
}

fn parse(input: &str) -> Grid {
    let squares = input.lines().map(parse_line).collect();

    Grid::new(squares)
}

fn parse_line(input: &str) -> Vec<Type> {
    input
        .chars()
        .map(|c| match c {
            '#' => Type::Obstruction,
            '.' => Type::Damaged,
            '|' => Type::Vertical,
            '-' => Type::Horizontal,
            'F' => Type::DownRight,
            '7' => Type::DownLeft,
            'L' => Type::UpRight,
            'J' => Type::UpLeft,
            _ => {
                panic!("Unknown type: '{}'", c);
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = include_str!("test.txt");

    #[test]
    fn test_part_one_testdata() {
        assert_eq!(part_one(&mut parse(TESTDATA)), 1853455);
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&mut parse(DATA)), 7948364570);
    }

    // #[test]
    // fn test_part_two_testdata() {
    //     assert_eq!(part_two(&parse("rybryb")), 32);
    //     assert_eq!(part_two(&parse("vrvbvg")), 33);
    //     assert_eq!(part_two(&parse("groovyyoyo")), 55);
    //     assert_eq!(part_two(&parse("roygbvroygbvroygbv")), 103);
    // }
    //
    // #[test]
    // fn test_part_two() {
    //     let input = parse(DATA);
    //     assert_eq!(part_two(&input), 5833);
    // }
}
