use std::fs;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;
use std::collections::HashSet;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day03.txt");


fn main() {
    if let Ok(lines) = read_input_file(INPUT_PATH) {
        let matrix = make_matrix_of_str(lines);
        println!("grid squares: {}", count_squares(&matrix));
        println!("rotated_squares: {}", count_rotated_squares(&matrix));
    }
}

fn read_input_file(path: &str) -> Result<Vec<String>> {
    if Path::new(path).exists() {
        let input = fs::read_to_string(path)?;
        let v= input.lines().map(|s| String::from(s)).collect();
        return Ok(v);
    }

    Err(Error::new(ErrorKind::NotFound, "File not found"))
}

fn make_matrix_of_str(los: Vec<String>) -> Vec<Vec<char>> {
    los
    .into_iter()
    .map(|s| s.chars().collect())
    .collect()
}

struct Point { x: usize, y: usize }

fn points_to_check(grid: &Vec<Vec<char>>) -> Vec<Point> {
    let side_len = grid.len();
    let mut collector: Vec<Point> = Vec::new();
    for y in 0..side_len {
        for x in 0..side_len {
            if grid[y][x] == '#' {
                collector.push(
                    Point{
                        y: y,
                        x: x
                }
                )
            }
        }
    }
    collector
}

fn count_squares(grid: &Vec<Vec<char>>) -> u32 {

    let side_len = grid.len();
    let collector =  points_to_check(&grid);
    let mut count: u32 = 0;
    for point in collector {
        let x = point.x;
        let y = point.y;
        for x_2 in  x..side_len {

            if x == x_2 {
                continue;
            }

            if grid[y][x_2] == '#' {
                if y + x_2 - x < side_len{
                    if grid[y + x_2 - x][x] == '#' {
                        if grid[y + x_2 -x][x_2] == '#'{
                            count +=1
                        }
                    }
                }
            }

        }
    }
    count
}

fn count_rotated_squares(grid: &Vec<Vec<char>>) -> u32 {

    let side_len = grid.len();
    let collector =  points_to_check(&grid);
    let mut count: u32 = 0;
    let mut set = HashSet::new();
    for point in collector {
        let x = point.x;
        let y = point.y;
        for y_2 in y..side_len {
            for x_2 in  x..side_len {
                if x == x_2 && y == y_2 {
                    continue;
                }

                if grid[y_2][x_2] == '#' {
                    let delta_y = y_2 - y;
                    let delta_x = x_2 - x;

                    if let Some(diff) = x.checked_sub(delta_y) {
                        if delta_x + delta_y + y < side_len && diff + delta_x < side_len  && y + delta_x < side_len && diff < side_len{
                            if grid[y + delta_x][diff] == '#' {
                                if grid[y + delta_x + delta_y][diff + delta_x] == '#' {

                                    let p1 = (y, x);
                                    let p2 = (y_2, x_2);
                                    let p3 = (y+delta_x, diff);
                                    let p4 = (y+delta_x+delta_y, diff + delta_x);

                                    let mut v = vec![p1, p2, p3, p4];
                                    v.sort();
                                    let v_string =
                                        v.iter()
                                        .map(|(a, b)| format!("({}, {})", a, b))
                                        .collect::<Vec<String>>()
                                        .join(", ");

                                    if !set.contains(&v_string) {
                                        count += 1;
                                        set.insert(v_string);
                                    }

                                }
                            }
                        }
                    }

                }

            }
        }
    }
    count
}
