use std::error::Error;
use std::collections::HashSet;

//use std::fs;
//use std::io::{Error, ErrorKind, Result};
///use std::path::Path;
//use std::collections::HashSet;
use advent_of_code_2026::utils::read_input;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day05.txt");


fn main() {
    let Ok(input) = read_input(INPUT_PATH) else {
        println!("Read fail");
        return;
    };
    println!("{input}");
    let parsed_input = parse_input(&input);
    for s in parsed_input.iter(){
        println!("{s}");
    }

    println!("{:?}", backtrack(&parsed_input));
}

fn backtrack(inputs: &Vec<String>) -> Result<i32, Box<dyn Error>> {
    let candidates: Vec<&String> = inputs.iter().filter(|&input| input.len() == 3).collect();
    let mut sum = 0;

    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut level_indices = vec![0; inputs.len()];
    let mut num_set = HashSet::new();

    for c in &candidates {
        let path_str = c.trim_matches(['[', ']']).to_string();
        stack.push((path_str, 0));
        loop {
            if let Some((mut path_str, level)) = stack.last().cloned() {
                if level == 2 {
                    let val = path_str.parse::<i32>()?;
                    if !num_set.contains(&val) {
                        sum += val;
                        num_set.insert(val);
                        println!("val: {val}");
                    }
                    stack.pop();
                    continue;
                }
                let level_idx: usize = level_indices[level];
                if level_idx >= inputs.len() {
                    level_indices[level] = 0;
                    stack.pop();
                    continue;
                }
                process_button(&mut path_str, &inputs[level_idx as usize])?;
                let new_level = level + 1;
                stack.push((path_str, new_level));
                level_indices[level] = level_idx + 1;
            }

            if stack.len() == 0 {
                break;
            }
        }
    }
    Ok(sum)
}

fn parse_input(input: &str) -> Vec<String> {
    input.split(" ").map(|s| String::from(s)).collect()
}

fn process_button(original_str: &mut String, button: &str) -> Result<(), Box<dyn Error>> {
    if button.contains("*") {
        process_multiplication(original_str, button)?;
    } else if button.contains("/") {
        process_division(original_str, button)?;
    } else if button.contains("->") {
        process_replacement(original_str, button)?;
    } else if button.contains("oct") {
        process_oct(original_str)?;
    } else if button.contains("bksp") {
        process_bksp(original_str);
    } else {
        process_value(original_str, button);
    }
    Ok(())
}

fn process_multiplication(original_str: &mut String, button: &str) -> Result<(), Box<dyn Error>> {
    let original_val = original_str.parse::<i32>()?;
    let new_val = button
        .chars()
        .nth(2)
        .and_then(|c| c.to_digit(10))
        .ok_or("invalid digit in button")?;

    let product = new_val as i32 * original_val;
    *original_str = product.to_string();
    Ok(())
}


fn process_division(original_str: &mut String, button: &str) -> Result<(), Box<dyn Error>> {
    let original_val = original_str.parse::<i32>()?;
    let new_val = button
        .chars()
        .nth(2)
        .and_then(|c| c.to_digit(10))
        .ok_or("invalid digit in button")?;

    if new_val == 0 {
        return Err("division by zero".into());
    }

    let quotient = original_val / new_val as i32;
    *original_str = quotient.to_string();
    Ok(())
}

fn process_replacement(original_str: &mut String, button: &str) -> Result<(), Box<dyn Error>> {
    let mut original_str_chars: Vec<char> = original_str.chars().collect();
    let to_replace = button.chars().nth(1).ok_or("missing char at index 1")?;
    let replacement = button.chars().nth(4).ok_or("missing char at index 4")?;
    for (_, c) in original_str_chars.iter_mut().enumerate() {
        if *c == to_replace {
            *c = replacement;
        }
    }
    *original_str = original_str_chars.into_iter().collect();
    Ok(())
}

fn process_oct(original_str: &mut String) -> Result<(), Box<dyn Error>> {
    let original_val = original_str.parse::<i32>()?;
    let octal_str = format!("{:o}", original_val);
    *original_str = octal_str;
    Ok(())
}

fn process_bksp(original_str: &mut String) {
    if original_str.chars().count() < 2 {
        *original_str = String::from("0");
    } else {
        original_str.pop();
    }
}

fn process_value(original_str: &mut String, button: &str) {
    let val = button.trim_matches(|c| c == '[' || c == ']');
    if original_str.trim() == "0" {
        *original_str = String::from(val);
    } else {
        original_str.push_str(val);
    }
}
