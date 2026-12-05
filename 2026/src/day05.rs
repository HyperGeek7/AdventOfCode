use std::collections::HashSet;
use std::fs;
use std::time::Instant;

use anyhow::Result;
use fancy_regex::Regex;

#[derive(Debug)]
enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Repl(usize, usize),
    Oct,
    Bksp,
}

impl Button {
    fn new(label: &str) -> Result<Button> {
        let label = label.trim_matches(['[', ']']);

        let mult_regex = Regex::new(r"\*([0-9]+)")?;
        let div_regex = Regex::new(r"/([0-9]+)")?;
        let repl_regex = Regex::new(r"([0-9]+)->([0-9]+)")?;

        if label == "oct" {
            Ok(Button::Oct)
        } else if label == "bksp" {
            Ok(Button::Bksp)
        } else if let Some(matches) = mult_regex.captures(label)? {
            let x = matches.get(1).unwrap();
            Ok(Button::Mult(x.as_str().parse()?))
        } else if let Some(matches) = div_regex.captures(label)? {
            let x = matches.get(1).unwrap();
            Ok(Button::Div(x.as_str().parse()?))
        } else if let Some(matches) = repl_regex.captures(label)? {
            let x = matches.get(1).unwrap();
            let y = matches.get(2).unwrap();
            Ok(Button::Repl(x.as_str().parse()?, y.as_str().parse()?))
        } else {
            Ok(Button::Append(label.parse()?))
        }
    }

    fn push(&self, input: usize) -> usize {
        match self {
            Button::Append(x) => (input * 10) + x,
            Button::Mult(x) => input * x,
            Button::Div(x) => input / x,
            Button::Repl(from, to) => input
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{input:o}").parse().unwrap(),
            Button::Bksp => input / 10,
        }
    }
}

fn part1(input: &str) -> usize {
    let buttons: Vec<Button> = input
        .split(' ')
        .map(|label| Button::new(label).unwrap())
        .collect();

    let mut all_possibilities: HashSet<usize> = HashSet::new();

    let mut current_possibilities: HashSet<usize> = HashSet::from([0]);
    for _round in 0..3 {
        current_possibilities = current_possibilities
            .iter()
            .flat_map(|possibility| buttons.iter().map(|button| button.push(*possibility)))
            .collect();
        all_possibilities = all_possibilities
            .union(&current_possibilities)
            .copied()
            .collect();
    }

    all_possibilities.iter().sum()
}

fn part2(input: &str) -> usize {
    let buttons: Vec<Button> = input
        .split(' ')
        .map(|label| Button::new(label).unwrap())
        .collect();

    let mut all_possibilities: HashSet<usize> = HashSet::new();

    let mut current_possibilities: HashSet<usize> = HashSet::from([0]);
    loop {
        current_possibilities = current_possibilities
            .iter()
            .flat_map(|possibility| {
                buttons.iter().map(|button| {
                    let output = button.push(*possibility);
                    if output > 9999 { *possibility } else { output }
                })
            })
            .collect();

        if current_possibilities.difference(&all_possibilities).count() == 0 {
            break;
        }

        all_possibilities = all_possibilities
            .union(&current_possibilities)
            .copied()
            .collect();
    }

    all_possibilities.iter().sum()
}

fn main() -> Result<()> {
    let input = fs::read_to_string("input_files/day05.input.txt")?;
    let line: &str = input.lines().next().expect("No input?");

    let now = Instant::now();
    let part1_result = part1(line);
    let part1_time = now.elapsed().as_secs_f64();

    let now = Instant::now();
    let part2_result = part2(line);
    let part2_time = now.elapsed().as_secs_f64();

    println!("Part 1 result: {part1_result}, took {part1_time} seconds");
    println!("Part 2 result: {part2_result}, took {part2_time} seconds");

    Ok(())
}
