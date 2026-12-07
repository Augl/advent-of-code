use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let numbers = read_numbers("inputs/day01.txt");
    println!("{:?}", numbers.len());
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }
    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_by_key(|(_, value)| *value);
    println!("Task one solution: {:?}", get_id_product_in_ordered_range(&entries, entries.len() - 3, entries.len()));
    println!("Task two solution: {:?}", get_id_product_in_ordered_range(&entries, 0, 3));
}

fn get_id_product_in_ordered_range(ordered_entries: &Vec<(&i32, &i32)>, start: usize, end: usize) -> i32 {
    let mut product = 1;
    let mut index = start;
    while index < end {
        product *= ordered_entries[index].0;
        index += 1;
    }
    product
}

fn read_numbers(path: &str) -> Vec<i32> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    reader
        .lines()
        .map(|line| line.unwrap().parse::<i32>().unwrap())
        .collect()
}