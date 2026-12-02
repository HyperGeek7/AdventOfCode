use anyhow::Result;
use std::{fs, path::absolute};
use regex::Regex;

fn part2(lines: &Vec<&str>) -> Result<usize> {
    let mut total_diff = 0;
    
    for line in lines {
        let mut mod_line = line.replace(r"\", r"\\");
        mod_line = mod_line.replace(r#"""#, r#"\""#);
        mod_line = format!(r#""{}""#, mod_line);
        println!("{}", mod_line);
        total_diff += mod_line.chars().count() - line.chars().count();
        
    }

    Ok(total_diff)
}

fn part1(lines: &Vec<&str>) -> Result<usize> {
    let hex_regex = Regex::new(r"\\x[0-9a-f]{2}")?;
    let mut total_diff = 0;
    for line in lines {
        let mut mod_line = line[1..(line.len()-1)].to_string();
        mod_line = mod_line.replace(r"\\", r"\");
        mod_line = mod_line.replace(r#"\""#, r#"""#);
        mod_line = hex_regex.replace_all(&mod_line, "X").to_string();
        total_diff += line.chars().count() - mod_line.chars().count();
        println!("{}", mod_line);
    }

    Ok(total_diff)
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day08.txt")?)?;
    let lines: Vec<&str> = input.split_terminator('\n').collect();

    println!("{}", part1(&lines)?);
    println!("-----");
    println!("{}", part2(&lines)?);

    Ok(())
}