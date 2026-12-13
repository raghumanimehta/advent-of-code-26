use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day01.txt");

fn main() {
    let input_list = read_input_file(INPUT_PATH);
    println!("{:?}", input_list);
    if let Ok(input_list) = input_list {
        let counts_map = prepare_counts_map(&input_list);
        let mut result = 1;
        for item in three_most_common(&counts_map) {
            result *= item;
        }

        println!("xxxxxxxxxxxxxxxxxxxxxx");
        println!("{result} is the answer: most common");
        println!("xxxxxxxxxxxxxxxxxxxxxx");

        result = 1;
        for item in three_least_common(&counts_map) {
            result *= item;
        }

        println!("xxxxxxxxxxxxxxxxxxxxxx");
        println!("{result} is the answer: least common");
        println!("xxxxxxxxxxxxxxxxxxxxxx");
    } else {
        println!("something went wrong");
    }
}

fn prepare_counts_map(list: &Vec<i64>) -> Vec<(u64, i64)> {
    let mut counts_map: HashMap<i64, u64> = HashMap::new();
    for item in list {
        *counts_map.entry(*item).or_insert(0) += 1;
    }
    counts_map
        .into_iter()
        .map(|(k, v)| (v, k))
        .collect::<Vec<(u64, i64)>>()
}

fn read_input_file(path: &str) -> Result<Vec<i64>> {
    if Path::new(path).exists() {
        let input = fs::read_to_string(path)?;
        let v: Vec<i64> = input.lines().map(|s| s.parse::<i64>().unwrap()).collect();
        return Ok(v);
    }

    Err(Error::new(ErrorKind::NotFound, "File not found"))
}

fn three_most_common(counts_map_list: &Vec<(u64, i64)>) -> Vec<i64> {
    let mut max_pq = BinaryHeap::new();

    for (count, val) in counts_map_list {
        max_pq.push((count, val));
    }

    let mut result = Vec::with_capacity(3);
    for _i in 0..3 {
        result.push(*max_pq.pop().unwrap().1);
    }

    result
}

fn three_least_common(counts_map_list: &Vec<(u64, i64)>) -> Vec<i64> {
    let mut min_pq = BinaryHeap::new();

    for (count, val) in counts_map_list {
        min_pq.push((Reverse(count), val));
    }

    let mut result = Vec::with_capacity(3);
    for _i in 0..3 {
        result.push(*min_pq.pop().unwrap().1);
    }

    result
}
