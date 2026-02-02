use std::{
    fs::File,
    io::{BufRead, BufReader},
    ops::RangeInclusive,
};

use anyhow::{bail, Result};
use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long, default_value = "../inputs/02-sample.txt")]
    input: String,

    #[arg(short, long, default_value_t = false)]
    second_part: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input = read_input(&args.input)?;
    if !args.second_part {
        println!("{}", input.iter().flat_map(invalid_in_range).sum::<u64>());
    } else {
        todo!();
    }
    Ok(())
}

fn read_input(input: &str) -> Result<Vec<RangeInclusive<u64>>> {
    let mut result = vec![];
    let mut line = String::new();
    let _bytes_read = BufReader::new(File::open(input)?).read_line(&mut line);
    let line = line.trim();
    for range in line.split(',') {
        match range.split('-').collect::<Vec<&str>>().as_slice() {
            [start, end] => {
                let start: u64 = match start.parse() {
                    Ok(num) => num,
                    Err(e) => bail!(r#"Range "{range}" - can't parse start "{start}": {e}"#),
                };
                let end: u64 = match end.parse() {
                    Ok(num) => num,
                    Err(e) => bail!(r#"Range "{range}" - can't parse start "{end}": {e}"#),
                };
                result.push(start..=end)
            }
            _ => bail!("Wrong range: {range}"),
        }
    }
    Ok(result)
}

fn invalid_in_range(range: &RangeInclusive<u64>) -> Vec<u64> {
    let mut result = vec![];
    for id in range.clone() {
        let s = id.to_string();
        if s.len() % 2 != 0 {
            continue;
        }
        if s[0..s.len() / 2] == s[s.len() / 2..] {
            result.push(id);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_invalid_in_range() {
        assert_eq!(invalid_in_range(&(11..=22)), [11, 22]);
        assert_eq!(invalid_in_range(&(95..=115)), [99]);
        assert_eq!(invalid_in_range(&(998..=1012)), [1010]);
        assert_eq!(invalid_in_range(&(1188511880..=1188511890)), [1188511885]);
        assert_eq!(invalid_in_range(&(222220..=222224)), [222222]);
        assert_eq!(invalid_in_range(&(1698522..=1698528)), vec![0u64; 0]);
        assert_eq!(invalid_in_range(&(446443..=446449)), [446446]);
        assert_eq!(invalid_in_range(&(38593856..=38593862)), [38593859]);
    }
}
