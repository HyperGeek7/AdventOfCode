use std::fs;

use anyhow::anyhow;
use anyhow::bail;
use anyhow::{Context, Result};

mod util;
use crate::util::time_function;

fn parse_input(input: &[&str]) -> Result<(String, usize, usize)> {
    let mut seed: String = String::new();
    let mut password_start: usize = 0;
    let mut password_length: usize = 0;

    for line in input {
        let (label, value) = line.split_once(": ").with_context(|| format!("Incorrectly formatted input line {line}"))?;

        match label {
            "Seed" => {
                seed = format!("\0{value}");
            },
            "Password start" => {
                password_start = value.parse()?;
            },
            "Password length" => {
                password_length = value.parse()?;
            },
            _ => {
                bail!("Unrecognized label {label}");
            }
        }
    }

    Ok((seed, password_start, password_length))
}

fn part1(seed: &[u8], password_start: usize, password_length: usize) -> Result<String> {
    let mut password:Vec<u8> = seed.iter().copied().collect();

    for i in 1..(password_start + password_length) {
        let new_chunk: Vec<u8> = password[i..(2*i)].iter().copied().rev().collect();
        password.extend(new_chunk);
        
        if password.len() >= password_start + password_length {
            return Ok(String::from_utf8(password[password_start..(password_start+password_length)].into())?);
        }
    }

    Err(anyhow!("Ran out of iterations, which is frankly impressive."))
}

fn part2(seed: &[u8], password_start: usize, password_length: usize) -> Result<String> {
    part1(seed, password_start, password_length + 100000000000000)
}

fn main() -> Result<()> {
    let input = fs::read_to_string("input_files/day08.demo.txt")?;
    let lines: Vec<&str> = input.lines().collect();

    let (seed, password_start, password_length) = parse_input(&lines)?;
    let (part1_result, part1_time) = time_function(|| part1(&seed.as_bytes(), password_start, password_length));
    println!(
        "Part 1 result: {}, took {part1_time} seconds",
        part1_result?
    );

    let (part2_result, part2_time) = time_function(|| part2(&seed.into_bytes(), password_start, password_length));
    println!(
        "Part 2 result: {}, took {part2_time} seconds",
        part2_result?
    );

    Ok(())
}
