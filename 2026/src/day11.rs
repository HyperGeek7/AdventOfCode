use std::{fs, str::FromStr};

use anyhow::{Context, Result, anyhow};

// This is probably silly, but I'm tired of realizing I need a different
// type half an hour in and having to change it in a dozen places.
type Operand = i64;

mod util;
use crate::util::time_function;


const STARTING_ACC: Operand = 2026;

enum Operation {
    Add(Operand),
    Sub(Operand),
}

impl FromStr for Operation {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((_, operand)) = s.split_once(" + ") {
            Ok(Operation::Add(operand.parse()?))
        } else if let Some((operand, _)) = s.split_once(" - ") {
            Ok(Operation::Sub(operand.parse()?))
        }
        else {
            Err(anyhow!("Invalid operation string {s}"))
        }

    }
}

impl Operation {
    fn apply(&self, operand: Operand) -> Operand {
        match self {
            Self::Add(other) => operand + other,
            Self::Sub(other) => other - operand,
        }
    }
}

enum Condition {
    Greater(Operand),
    Less(Operand),
}

impl Condition {
    fn evaluate(&self, operand: Operand) -> bool {
        match self {
            Self::Greater(other) => operand > *other,
            Self::Less(other) => operand < *other
        }
    }
}

impl FromStr for Condition {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((_, operand)) = s.split_once(" > ") {
            Ok(Condition::Greater(operand.parse()?))
        } else if let Some((_, operand)) = s.split_once(" < ") {
            Ok(Condition::Less(operand.parse()?))
        } else {
            Err(anyhow!("Malformed condition string {s}"))
        }
    }
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let line = s
            .strip_prefix("acc = ")
            .with_context(|| format!("Cannot parse instruction from line {s}"))?;

        let (operation_str, condition) = {
            if let Some((operation, condition)) = line.split_once(" if ") {
                (operation, Some(condition.parse()?))
            } else {
                (line, None)
            }
        };

        let operation = operation_str.parse()?;
        Ok(Instruction {
            operation: operation,
            condition: condition
        })
    }
}

impl Instruction {
    fn apply(&self, acc: Operand) -> Operand {
        if let Some(ref condition) = self.condition {
            if condition.evaluate(acc) {
                self.operation.apply(acc)
            }
            else {
                acc
            }
        }
        else {
            self.operation.apply(acc)
        }
    }
}

fn parse_input(input: &[&str]) -> Result<Vec<Instruction>> {
    let result = input
        .iter()
        .map(|&line| line.parse())
        .collect::<Result<Vec<Instruction>>>()?;

    Ok(result)
}

fn part1(instructions: &Vec<Instruction>) -> Operand {
    let mut acc = STARTING_ACC;

    for instruction in instructions {
        acc = instruction.apply(acc);
    }

    acc
}

fn main() -> Result<()> {
    let input = fs::read_to_string("input_files/day11.input.txt")?;
    let lines: Vec<&str> = input.lines().collect();
    let instructions = parse_input(&lines)?;

    let (part1_result, part1_time) = time_function(|| part1(&instructions));
    println!("Part 1 result: {part1_result}, took {part1_time} seconds");


    Ok(())
}
