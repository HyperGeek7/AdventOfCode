use std::{
    collections::{HashMap, HashSet},
    fmt::{Display, Formatter},
    fs,
};

use anyhow::{Result, anyhow};

mod util;
use crate::util::time_function;

type Coordinate = (i64, i64);

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
enum Trace {
    Damaged,
    Obstruction,
    TopToBottom,
    LeftToRight,
    BottomToRight,
    BottomToLeft,
    TopToRight,
    TopToLeft,
}

impl TryFrom<u8> for Trace {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self> {
        match value {
            b'.' => Ok(Self::Damaged),
            b'#' => Ok(Self::Obstruction),
            b'|' => Ok(Self::TopToBottom),
            b'-' => Ok(Self::LeftToRight),
            b'F' => Ok(Self::BottomToRight),
            b'7' => Ok(Self::BottomToLeft),
            b'L' => Ok(Self::TopToRight),
            b'J' => Ok(Self::TopToLeft),
            _ => Err(anyhow!("Invalid trace {value}")),
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let self_char = match self {
            Self::Damaged => ".",
            Self::Obstruction => "#",
            Self::TopToBottom => "|",
            Self::LeftToRight => "-",
            Self::BottomToRight => "F",
            Self::BottomToLeft => "7",
            Self::TopToRight => "L",
            Self::TopToLeft => "J",
        };

        write!(f, "{self_char}")
    }
}

impl Trace {
    fn compute_from_neighbors(
        left: Option<&Self>,
        up: Option<&Self>,
        right: Option<&Self>,
        down: Option<&Self>,
    ) -> Option<Self> {
        let mut possibilities = HashSet::from([
            Self::TopToBottom,
            Self::LeftToRight,
            Self::BottomToRight,
            Self::BottomToLeft,
            Self::TopToRight,
            Self::TopToLeft,
        ]);

        match left {
            None
            | Some(Self::Obstruction | Self::TopToBottom | Self::BottomToLeft | Self::TopToLeft) => {
                // This trace cannot go left.
                for possibility in [Self::LeftToRight, Self::BottomToLeft, Self::TopToLeft] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::LeftToRight | Self::BottomToRight | Self::TopToRight) => {
                // This trace MUST go left.
                for possibility in [Self::TopToBottom, Self::BottomToRight, Self::TopToRight] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::Damaged) => {
                // Can't make any assumptions.
            }
        }

        match right {
            None
            | Some(
                Self::Obstruction | Self::TopToBottom | Self::BottomToRight | Self::TopToRight,
            ) => {
                // This trace cannot go right.
                for possibility in [Self::LeftToRight, Self::BottomToRight, Self::TopToRight] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::LeftToRight | Self::BottomToLeft | Self::TopToLeft) => {
                // This trace MUST go right.
                for possibility in [Self::TopToBottom, Self::BottomToLeft, Self::TopToLeft] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::Damaged) => {
                // Can't make any assumptions.
            }
        }

        match up {
            None
            | Some(Self::Obstruction | Self::TopToLeft | Self::TopToRight | Self::LeftToRight) => {
                // This trace cannot go up.
                for possibility in [Self::TopToBottom, Self::TopToLeft, Self::TopToRight] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::TopToBottom | Self::BottomToLeft | Self::BottomToRight) => {
                // This trace MUST go up.
                for possibility in [Self::LeftToRight, Self::BottomToLeft, Self::BottomToRight] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::Damaged) => {
                // Can't make any assumptions.
            }
        }

        match down {
            None
            | Some(
                Self::Obstruction | Self::BottomToLeft | Self::BottomToRight | Self::LeftToRight,
            ) => {
                // This trace cannot go down.
                for possibility in [Self::TopToBottom, Self::BottomToLeft, Self::BottomToRight] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::TopToBottom | Self::TopToLeft | Self::TopToRight) => {
                // This trace MUST go down.
                for possibility in [Self::LeftToRight, Self::TopToLeft, Self::TopToRight] {
                    possibilities.remove(&possibility);
                }
            }
            Some(Self::Damaged) => {
                // Can't make any assumptions.
            }
        }

        if possibilities.len() == 1 {
            possibilities.iter().copied().next()
        } else {
            None
        }
    }
}

fn parse_input(lines: &[&str]) -> Result<HashMap<Coordinate, Trace>> {
    let mut result = HashMap::new();

    for (y, line) in lines.iter().enumerate() {
        for (x, trace) in line.as_bytes().iter().enumerate() {
            result.insert((x.try_into()?, y.try_into()?), Trace::try_from(*trace)?);
        }
    }

    Ok(result)
}

/*
fn print_board(board: &HashMap<Coordinate, Trace>) {
    let max_x = board.keys().map(|(x, _)| *x).max().unwrap();
    let max_y = board.keys().map(|(_, y)| *y).max().unwrap();

    for y in 0..=max_y {
        for x in 0..=max_x {
            if let Some(trace) = board.get(&(x, y)) {
                print!("{trace}");
            }
        }
        println!();
    }
}
 */

fn compute_time(board: HashMap<Coordinate, Trace>) -> i64 {
    board
        .into_iter()
        .map(|((x, y), trace)| {
            let trace_value = match trace {
                Trace::TopToBottom => 2,
                Trace::LeftToRight => 3,
                Trace::BottomToRight => 5,
                Trace::BottomToLeft => 7,
                Trace::TopToRight => 11,
                Trace::TopToLeft => 13,
                _ => 0,
            };

            trace_value * ((y + 1) + (x * 1000))
        })
        .sum()
}

fn part1(mut board: HashMap<Coordinate, Trace>) -> i64 {
    let mut keep_looping = true;
    while keep_looping {
        keep_looping = false;
        let mut modifications: Vec<(Coordinate, Trace)> = Vec::new();

        for (&(x, y), _) in board.iter().filter(|(_, trace)| **trace == Trace::Damaged) {
            let left = board.get(&(x - 1, y));
            let up = board.get(&(x, y - 1));
            let right = board.get(&(x + 1, y));
            let down = board.get(&(x, y + 1));

            if let Some(trace) = Trace::compute_from_neighbors(left, up, right, down) {
                modifications.push(((x, y), trace));
                keep_looping = true;
            }
        }

        for (coord, trace) in modifications {
            board.insert(coord, trace);
        }
    }

    //print_board(&board);

    compute_time(board)
}

fn main() -> Result<()> {
    let input = fs::read_to_string("input_files/day09.input.txt")?;
    let lines: Vec<&str> = input.lines().collect();

    let board = parse_input(&lines)?;
    let (part1_result, part1_time) = time_function(|| part1(board.clone()));
    println!("Part 1 result: {part1_result}, took {part1_time} seconds");

    /*
    let (part2_result, part2_time) =
        time_function(|| part2(&seed.into_bytes(), password_start, password_length));
    println!(
        "Part 2 result: {}, took {part2_time} seconds",
        part2_result?
    );
     */

    Ok(())
}
