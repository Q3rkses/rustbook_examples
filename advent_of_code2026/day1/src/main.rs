use std::collections::HashMap;
use std::io::{BufReader, prelude::*};
use std::path::Path;

fn main() {
    let mut dictionary = HashMap::new();

    let input_path = Path::new("data/day1_input.txt").as_os_str();
    let file = std::fs::File::open(input_path).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        match line {
            Ok(line) => {
                let line = line.parse::<u32>().unwrap();
                *dictionary.entry(line).or_insert(0) += 1;
            }
            Err(_) => {
                panic!("Error while reading lines")
            }
        }
    }

    let mut frequency_counter_vec: Vec<(u32, u32)> = dictionary.into_iter().collect();
    frequency_counter_vec.sort_by_key(|&(_, count)| count);

    let least_common = &frequency_counter_vec[..3];
    let most_common = &frequency_counter_vec[frequency_counter_vec.len() - 3..];

    let mut product_most_common = 1;
    for count in most_common {
        product_most_common = product_most_common * count.0;
    }

    let mut product_least_common = 1;
    for count in least_common {
        product_least_common = product_least_common * count.0;
    }

    println!("most common occouring indices {:?}", most_common);
    println!("most common product: {:?}", product_most_common);

    println!("least common occouring indices {:?}", least_common);
    println!("least common product: {:?}", product_least_common);
}
