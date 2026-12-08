use std::collections::HashMap;
use std::fs;
use std::str::FromStr;

use anyhow::anyhow;
use anyhow::{Context, Result};

mod util;
use crate::util::time_function;

type Coord = (i32, i32);

enum Location {
    Exact(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
}

impl FromStr for Location {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        if let Some(coords) = s.strip_prefix("at ") {
            let (x, y) = coords
                .split_once(',')
                .with_context(|| format!("Malformed coordinate string {coords}"))?;
            Ok(Self::Exact(x.parse()?, y.parse()?))
        } else if let Some(endpoints) = s.strip_prefix("between ") {
            let (a, b) = endpoints
                .split_once(" and ")
                .with_context(|| format!("Malformed between string {endpoints}"))?;
            Ok(Self::Between(a.to_string(), b.to_string()))
        } else if let Some((offset, anchor)) = s.split_once(" from ") {
            let (x, y) = offset
                .split_once(',')
                .with_context(|| format!("Malformed coordinates in relative string {s}"))?;
            Ok(Self::Relative(anchor.to_string(), x.parse()?, y.parse()?))
        } else {
            Err(anyhow!("Could not parse location from string {s}"))
        }
    }
}

impl Location {
    fn locate(&self, locations: &HashMap<String, Vec<Location>>) -> Option<Coord> {
        match self {
            Self::Exact(x, y) => Some((*x, *y)),
            Self::Relative(anchor, x_offset, y_offset) => {
                if let Some((anchor_x, anchor_y)) = Self::get_coords(anchor, locations) {
                    Some((anchor_x + x_offset, anchor_y + y_offset))
                } else {
                    None
                }
            }
            Self::Between(a, b) => {
                if let Some((a_x, a_y)) = Self::get_coords(a, locations)
                    && let Some((b_x, b_y)) = Self::get_coords(b, locations)
                {
                    
                    let my_x = a_x.midpoint(b_x);
                    let my_y = a_y.midpoint(b_y);
                    Some((my_x, my_y))
                } else {
                    None
                }
            }
        }
    }

    fn get_coords(
        target: &String,
        all_locations: &HashMap<String, Vec<Location>>,
    ) -> Option<Coord> {
        all_locations
            .get(target)
            .and_then(|locations| locations.iter().find_map(|l| l.locate(all_locations)))
    }
}

fn parse_input(input: &[&str]) -> Result<HashMap<String, Vec<Location>>> {
    let mut result: HashMap<String, Vec<Location>> = HashMap::new();
    for line in input {
        let (label, remainder) = line
            .split_once(" is ")
            .with_context(|| format!("Malformed input line {line}"))?;
        result
            .entry(label.to_string())
            .or_default()
            .push(remainder.parse()?);
    }

    Ok(result)
}

fn part1(all_locations: &HashMap<String, Vec<Location>>) -> Result<String> {
    if let Some((shovel_x, shovel_y)) = Location::get_coords(&"SHOVEL".to_string(), all_locations) {
        Ok(format!("{shovel_x},{shovel_y}"))
    } else {
        Err(anyhow!("Could not find shovel location!"))
    }
}

fn part2(all_locations: &mut HashMap<String, Vec<Location>>) -> Result<String> {
    if let Some((x_x, x_y)) = Location::get_coords(&"X".to_string(), all_locations) {
        Ok(format!("{x_x},{x_y}"))
    } else {
        Err(anyhow!("X does not mark the spot!"))
    }   
}

fn main() -> Result<()> {
    let input = fs::read_to_string("input_files/day07.input.txt")?;
    let lines: Vec<&str> = input.lines().collect();
    let mut all_locations = parse_input(&lines)?;

    let (part1_result, part1_time) = time_function(|| part1(&all_locations));
    println!(
        "Part 1 result: {}, took {part1_time} seconds",
        part1_result?
    );

    let (part2_result, part2_time) = time_function(|| part2(&mut all_locations));
    println!(
        "Part 2 result: {}, took {part2_time} seconds",
        part2_result?
    );

    Ok(())
}
