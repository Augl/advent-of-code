use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn read_lines(file_path: &str) -> Vec<String> {
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);
    let lines: Result<Vec<String>, _> = reader.lines().collect();
    lines.unwrap()
}