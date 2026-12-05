use anyhow::Result;

fn part1(input_seed: &str) -> Result<i32> {
    let mut suffix = 1;

    loop {
        let input = format!("{}{}", input_seed, suffix);
        let digest = md5::compute(input);
        let digest_str = format!("{:?}", digest);
        if digest_str.starts_with("000000") {
            return Ok(suffix);
        }
        else {
            suffix += 1;
        }
    }
}

fn main() -> Result<()> {
    let input_seed = "bgvyzdsv";
    println!("{}", part1(input_seed)?);
    Ok(())
}