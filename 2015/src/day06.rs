use anyhow::{anyhow, Result};
use regex::Regex;
use std::{collections::HashMap, fs, path::absolute};

enum OperationType {
    TurnOn,
    TurnOff,
    Toggle
}

struct Instruction {
    operation: OperationType,
    start_pos: (u32, u32),
    end_pos: (u32, u32)
}

fn part2(instructions: &Vec<Instruction>) -> Result<u32> {
    let mut light_grid: HashMap<(u32, u32), u32> = HashMap::new();

    for instruction in instructions {
        for x in instruction.start_pos.0..=instruction.end_pos.0 {
            for y in instruction.start_pos.1..=instruction.end_pos.1 {
                match instruction.operation {
                    OperationType::TurnOn => *light_grid.entry((x, y)).or_insert(0) += 1,
                    OperationType::TurnOff => {
                        let light = light_grid.entry((x, y)).or_insert(0);
                        *light = light.saturating_sub(1);
                    },
                    OperationType::Toggle => *light_grid.entry((x, y)).or_insert(0) += 2,
                }
            }
        }
    }

    Ok(light_grid.values().sum())
}

fn part1(instructions: &Vec<Instruction>) -> Result<usize> {
    let mut light_grid: HashMap<(u32, u32), bool> = HashMap::new();

    for instruction in instructions {
        for x in instruction.start_pos.0..=instruction.end_pos.0 {
            for y in instruction.start_pos.1..=instruction.end_pos.1 {
                match instruction.operation {
                    OperationType::TurnOn => *light_grid.entry((x, y)).or_insert(false) = true,
                    OperationType::TurnOff => *light_grid.entry((x, y)).or_insert(false) = false,
                    OperationType::Toggle => {
                        let light_state = light_grid.entry((x, y)).or_insert(false);
                        *light_state = !*light_state;
                    }
                }
            }
        }
    }

    Ok(light_grid.values().filter(|&&light| light).count())
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day06.txt")?)?;
    let lines: Vec<&str> = input.split_terminator('\n').collect();

    let command_regex = Regex::new(r"(turn on|turn off|toggle) (\d+),(\d+) through (\d+),(\d+)")?;
    let instructions: Vec<Instruction> = lines.iter().map(|&line| {
        let matches = command_regex.captures(line).unwrap();
        
        Ok(Instruction {
            operation: match &matches[1] {
                "turn on" => OperationType::TurnOn,
                "turn off" => OperationType::TurnOff,
                "toggle" => OperationType::Toggle,
                _ => return Err(anyhow!("Invalid instruction"))
            },
            start_pos: (matches[2].parse()?, matches[3].parse()?),
            end_pos: (matches[4].parse()?, matches[5].parse()?)
        })
    })
    .filter_map(|instr_result| {
        instr_result.ok()
    })
    .collect();

    println!("{}", part1(&instructions)?);
    println!("{}", part2(&instructions)?);

    Ok(())
}