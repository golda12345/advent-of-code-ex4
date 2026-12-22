use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn first(file_path: &str) -> Result<(), Box<dyn Error>> {
    let reader = BufReader::new(File::open(file_path)?);

    let mut result = 0;

    for l in reader.lines() {
        let line = l?;
        let Some((_, all_numbers)) = line.split_once(": ") else {
            return Err("invalid data".into());
        };

        let Some((w_str, n_str)) = all_numbers.split_once(" | ") else {
            return Err("invalid data".into());
        };

        let winning_nums: Vec<u32> = w_str
            .split_ascii_whitespace()
            .map(|num| num.parse::<u32>().unwrap())
            .collect();

        let my_nums: Vec<u32> = n_str
            .split_ascii_whitespace()
            .map(|num| num.parse::<u32>().unwrap())
            .collect();

        let winning_nums_count = my_nums.iter().filter(|n| winning_nums.contains(n)).count() as u32;
        if winning_nums_count != 0 {
            result += 2_u32.pow(winning_nums_count - 1);
        }
    }

    println!("result {}", result);

    Ok(())
}

fn second(file_path: &str) -> Result<(), Box<dyn Error>> {
    let reader = BufReader::new(File::open(file_path)?);

    let mut card_counts: HashMap<u32, u32> = HashMap::new();

    for l in reader.lines() {
        let line = l?;
        let Some((card_str, all_numbers)) = line.split_once(": ") else {
            return Err("invalid data".into());
        };

        let Some((w_str, n_str)) = all_numbers.split_once(" | ") else {
            return Err("invalid data".into());
        };

        let card_num = card_str
            .split_ascii_whitespace()
            .last()
            .unwrap()
            .parse::<u32>()
            .unwrap();
        let current_card_count = card_counts.entry(card_num).or_insert(0);
        *current_card_count += 1;

        let updated_current_card_count = *current_card_count;

        let winning_nums: Vec<u32> = w_str
            .split_ascii_whitespace()
            .map(|num| num.parse::<u32>())
            .collect::<Result<Vec<u32>, std::num::ParseIntError>>()?;

        let my_nums = n_str
            .split_ascii_whitespace()
            .map(|num| num.parse::<u32>())
            .collect::<Result<Vec<u32>, std::num::ParseIntError>>()?;

        let winning_nums_count = my_nums.iter().filter(|n| winning_nums.contains(n)).count() as u32;

        for n in card_num + 1..=card_num + winning_nums_count {
            let count = card_counts.entry(n).or_insert(0);
            *count += updated_current_card_count;
        }
    }

    println!("result {}", card_counts.values().into_iter().sum::<u32>());

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    first("input.txt")?;
    second("input.txt")
}
