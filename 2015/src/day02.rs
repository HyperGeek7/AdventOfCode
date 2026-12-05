use std::{fs, path::absolute};

use anyhow::Result;
use itertools::Itertools;

fn part1(dim_sets: &Vec<Vec<i32>>) -> Result<i32> {
    let mut area = 0;
    for input_dims in dim_sets {
        let sides: Vec<i32> = input_dims.iter().combinations(2).map(|inputs| inputs[0] * inputs[1]).collect();
        area += (2 * sides.iter().sum::<i32>()) + sides.iter().min().unwrap();
    }
    
    Ok(area)
}

fn part2(dim_sets: &Vec<Vec<i32>>) -> Result<i32> {
    let mut length = 0;
    for input_dims in dim_sets {
        let mut input_clone = input_dims.clone();
        input_clone.sort();

        let short_distance = 2 * (input_clone[0] + input_clone[1]);

        length += short_distance + input_clone.iter().product::<i32>();
    }
    
    Ok(length)
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day02.txt")?)?;
    let lines = input.split_terminator('\n');
    let dim_sets: Vec<Vec<i32>> = lines.map(|line| line.split('x').map(|x| x.parse::<i32>().unwrap()).collect()).collect();
    println!("{}", part1(&dim_sets)?);
    println!("{}", part2(&dim_sets)?);

    Ok(())
}