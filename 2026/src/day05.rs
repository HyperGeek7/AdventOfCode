use std::fs;
use std::{collections::HashSet, str::FromStr};

use anyhow::{Context, Result};

mod util;
use crate::util::time_function;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Repl(usize, usize),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(label: &str) -> Result<Button> {
        let label = label.trim_matches(['[', ']']);

        if label == "oct" {
            Ok(Button::Oct)
        } else if label == "bksp" {
            Ok(Button::Bksp)
        } else if let Some(x) = label.strip_prefix('*') {
            Ok(Button::Mult(x.parse()?))
        } else if let Some(x) = label.strip_prefix('/') {
            Ok(Button::Div(x.parse()?))
        } else if let Some((x, y)) = label.split_once("->") {
            Ok(Button::Repl(x.parse()?, y.parse()?))
        } else {
            Ok(Button::Append(label.parse()?))
        }
    }
}

impl Button {
    fn press(&self, input: usize) -> Option<usize> {
        match self {
            Button::Append(x) => Some((input * 10) + x),
            Button::Mult(x) => Some(input * x),
            Button::Div(x) => Some(input / x),
            Button::Repl(from, to) => input
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .ok(),
            Button::Oct => format!("{input:o}").parse().ok(),
            Button::Bksp => Some(input / 10),
        }
    }
}

fn part1(input: &str) -> Result<usize> {
    let buttons: Vec<Button> = input
        .split(' ')
        .map(str::parse)
        .collect::<Result<Vec<Button>>>()?;

    let mut all_possibilities: HashSet<usize> = HashSet::new();

    let mut current_possibilities: HashSet<usize> = HashSet::from([0]);
    for _round in 0..3 {
        current_possibilities = current_possibilities
            .iter()
            .flat_map(|possibility| {
                buttons.iter().map(|button| {
                    button.press(*possibility).with_context(|| {
                        format!(
                            "Pressing button {button:#?} with input {} failed!",
                            *possibility
                        )
                    })
                })
            })
            .collect::<Result<HashSet<usize>>>()?;
        all_possibilities.extend(&current_possibilities);
    }

    Ok(all_possibilities.iter().sum())
}

fn part2(input: &str) -> Result<usize> {
    let buttons: Vec<Button> = input
        .split(' ')
        .map(str::parse)
        .collect::<Result<Vec<Button>>>()?;

    let mut all_possibilities: HashSet<usize> = HashSet::new();

    let mut current_possibilities: HashSet<usize> = HashSet::from([0]);
    loop {
        current_possibilities = current_possibilities
            .iter()
            .flat_map(|possibility| {
                buttons.iter().map(|button| {
                    let output = button.press(*possibility).with_context(|| {
                        format!(
                            "Pressing button {button:#?} with input {} failed!",
                            *possibility
                        )
                    })?;
                    if output > 9999 {
                        Ok(*possibility)
                    } else {
                        Ok(output)
                    }
                })
            })
            .collect::<Result<HashSet<usize>>>()?;

        if current_possibilities.is_subset(&all_possibilities) {
            break;
        }

        all_possibilities.extend(&current_possibilities);
    }

    Ok(all_possibilities.iter().sum())
}

fn main() -> Result<()> {
    let input = fs::read_to_string("input_files/day05.input.txt")?;
    let line: &str = input.lines().next().context("No input?")?;

    let (part1_result, part1_time) = time_function(|| part1(line));
    let (part2_result, part2_time) = time_function(|| part2(line));

    println!(
        "Part 1 result: {}, took {part1_time} seconds",
        part1_result?
    );
    println!(
        "Part 2 result: {}, took {part2_time} seconds",
        part2_result?
    );

    Ok(())
}
