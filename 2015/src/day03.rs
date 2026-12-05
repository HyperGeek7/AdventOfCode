use std::{collections::HashMap, fs, path::absolute};
use anyhow::{Result, anyhow};

fn part1(lines: Vec<&str>) -> Result<usize> {
    let mut locations: HashMap<[i32;2], i32> = HashMap::new();
    let mut pos = [0, 0];

    *locations.entry(pos).or_default() += 1;

    for line in lines {
        for this_char in line.chars() {
            match this_char {
                '>' => pos[0] += 1,
                '<' => pos[0] -= 1,
                '^' => pos[1] -= 1,
                'v' => pos[1] += 1,
                _ => return Err(anyhow!("Santa, that's not a direction!"))
            }
            *locations.entry(pos).or_default() += 1;
        }
    }

    Ok(locations.values().filter(|&val| *val > 0).count())
}

fn part2(lines: Vec<&str>) -> Result<usize> {
    let mut locations: HashMap<[i32;2], i32> = HashMap::new();
    let mut pos_1 = [0, 0];
    let mut pos_2 = [0, 0];

    locations.entry([0, 0]).insert_entry(1);

    for line in lines {
        for (i, this_char) in line.chars().enumerate() {
            let pos = if i % 2 == 0 {
                &mut pos_1
            }
            else {
                &mut pos_2
            };
            match this_char {
                '>' => pos[0] += 1,
                '<' => pos[0] -= 1,
                '^' => pos[1] -= 1,
                'v' => pos[1] += 1,
                _ => return Err(anyhow!("Santa, that's not a direction!"))
            }
            *locations.entry(*pos).or_default() += 1;
        }
    }

    Ok(locations.values().filter(|&val| *val > 0).count())
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day03.txt")?)?;
    let lines: Vec<&str> = input.split_terminator('\n').collect();

    println!("{}", part1(lines.clone())?);
    println!("{}", part2(lines)?);

    Ok(())
}