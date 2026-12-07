use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let paths = read_robot_paths("inputs/day02.txt");
    for mut path in paths {
        let longest_possible = length_of_longest_path(&path);
        path.insert(0, 'r');
        println!("{}, {}", calculate_path_length(&path), longest_possible);
    }
}

fn length_of_longest_path(path: &String) -> i32 {
    let mut occurrences = count_occurrences(path);
    let mut current_waypoint = 'r';
    let mut length = 0;
    while let Some((waypoint, amount)) = find_most_expensive_waypoint(current_waypoint, &occurrences) {
        let distance_to_waypoint = waypoint_distance(current_waypoint, waypoint);
        length += distance_to_waypoint + (amount - 1) * 6;
        occurrences.remove(&waypoint);
        current_waypoint = waypoint;
    }
    length
}

fn count_occurrences(path: &String) -> HashMap<char, i32> {
    let mut counts = HashMap::new();
    for color in path.chars() {
        *counts.entry(color).or_insert(0) += 1;
    }
    counts
}

fn find_most_expensive_waypoint(current: char, occurrences: &HashMap<char, i32>) -> Option<(char, i32)> {
    match occurrences.iter().max_by_key(|value| waypoint_distance(current, *value.0)) {
        Some(entry) => Some((*entry.0, *entry.1)),
        None => None,
    }
}

fn calculate_path_length(path: &String) -> i32 {
    let mut total_length = 0;
    for i in 0..path.len()-1 {
        let current = path.chars().nth(i).unwrap();
        let next = path.chars().nth(i+1).unwrap();
        total_length += waypoint_distance(current, next);
    }
    total_length
}

fn waypoint_distance(current: char, next: char) -> i32 {
    let waypoint_diff = color_to_waypoint_index(next) - color_to_waypoint_index(current);
    if waypoint_diff == 0 { 6 } else { waypoint_diff.rem_euclid(6) }
}

fn color_to_waypoint_index(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color"),
    }
}

fn read_robot_paths(path: &str) -> Vec<String> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let lines: Result<Vec<String>, _> = reader.lines().collect();
    lines.unwrap()
}