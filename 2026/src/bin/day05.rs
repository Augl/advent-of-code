use std::collections::HashSet;
use std::ops::Add;
use aoc2026::read_utils::read_lines;
use crate::Instruction::{Append, Backspace, Divide, Multiply, Octal, Replace};

fn main() {
    let lines = read_lines("inputs/day05.txt");
    let instructions = parse_instructions(&lines[0]);
    let numbers_task_1 = find_all_possible_numbers(HashSet::from([0]), &instructions, 3, 9);
    println!("{:?}", numbers_task_1.iter().sum::<i32>());
    let numbers_task_2 = find_all_possible_numbers(HashSet::from([0]), &instructions, 20, 4);
    println!("{:?}", numbers_task_2.iter().sum::<i32>());
}

fn find_all_possible_numbers(starting_values: HashSet<i32>, instructions: &Vec<Instruction>, depth: usize, max_digits: u32) -> HashSet<i32>{
    if depth == 0 {
        return starting_values;
    }
    let limit = 10_i32.pow(max_digits);
    let mut new_numbers = HashSet::new();
    for instr in instructions.iter() {
        for value in starting_values.iter() {
            let new_value = execute_instruction(*value, instr);
            if new_value < limit {
            new_numbers.insert(new_value);
            }
        }
    }
    find_all_possible_numbers(new_numbers, instructions, depth-1, max_digits)
}

fn parse_instructions(line: &str) -> Vec<Instruction> {
    let mut instructions = vec![];
    let mut start_index = 0;
    for (index, ch) in line.chars().enumerate() {
        if ch == '[' {
            start_index = index+1;
        }
        if ch == ']' {
            let instr = parse_instruction(&line[start_index..index]);
            instructions.push(instr);
        }
    }
    println!("{:?}", instructions);
    instructions
}

fn parse_instruction(instruction: &str) -> Instruction {
    if instruction == "oct" {
        Octal()
    } else if instruction == "bksp" {
        Backspace()
    } else if instruction.starts_with("*") {
        Multiply(instruction[1..].parse().unwrap())
    } else if instruction.starts_with("/") {
        Divide(instruction[1..].parse().unwrap())
    } else if instruction.contains("->") {
        let split: Vec<&str> = instruction.split("->").collect();
        Replace(split[0].to_string(), split[1].to_string())
    } else {
        Append(instruction.parse().unwrap())
    }
}

fn execute_instruction(value: i32, instruction: &Instruction) -> i32 {
    match instruction {
        Append(val) => value.to_string().add(&*val).parse().unwrap(),
        Multiply(val) => value * val,
        Divide(val) => value / val,
        Replace(from, to) => value.to_string().replace(from, &to).parse().unwrap(),
        Octal() => format!("{:o}", value).parse().unwrap(),
        Backspace() => {
            let as_string = value.to_string();
            if as_string.len() == 1 {
                return 0;
            }
            as_string[..as_string.len()-1].parse().unwrap()
        },
    }
}

#[derive(Debug)]
enum Instruction {
    Append(String),
    Multiply(i32),
    Divide(i32),
    Replace(String, String),
    Octal(),
    Backspace(),
}