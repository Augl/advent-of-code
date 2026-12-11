use std::collections::HashMap;
use aoc2026::read_utils::read_lines;
use crate::Instruction::*;

fn main() {
    let lines = read_lines("inputs/day07.txt");
    let mut instructions = HashMap::new();
    for line in lines {
        let (name, instruction) = parse_instruction(&line);
        instructions.insert(name, instruction);
    }
    println!("{:?}", find_symbol("SHOVEL", &instructions));
    println!("{:?}", find_symbol("X", &instructions));
}

fn find_symbol(symbol: &str, instructions: &HashMap<String, Instruction>) -> (isize, isize) {
    let mut known_positions: HashMap<String, (isize, isize)> = HashMap::new();
    resolve(symbol, instructions, &mut known_positions)
}

fn resolve(name: &str, instructions: &HashMap<String, Instruction>, known_positions: &mut HashMap<String, (isize, isize)>) -> (isize, isize) {
    if let Some(position) = known_positions.get(name) {
        return *position;
    }
    let instruction = match instructions.get(name) {
        Some(instruction) => instruction,
        None => panic!("Unknown symbol {}", name),
    };
    match instruction {
        Absolute(x, y) => (*x, *y),
        Relative(offset_x, offset_y, reference) => {
            let (x, y) = resolve(reference, instructions, known_positions);
            (x + offset_x, y + offset_y)
        },
        Between(name1, name2) => {
            let (x1, y1) = resolve(name1, instructions, known_positions);
            let (x2, y2) = resolve(name2, instructions, known_positions);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        },
    }
}

fn parse_instruction(line: &str) -> (String, Instruction) {
    if line.contains("is at") {
        parse_absolute_instruction(line)
    } else if line.contains("is between") {
        parse_between_instruction(line)
    } else {
        parse_relative_instruction(line)
    }
}

fn parse_between_instruction(line: &str) -> (String, Instruction) {
    let (name, rest) = line.split_once(" is between ").unwrap();
    let (reference_name1, reference_name2) = rest.split_once(" and ").unwrap();
    (name.to_string(), Between(reference_name1.to_string(), reference_name2.to_string()))
}

fn parse_relative_instruction(line: &str) -> (String, Instruction) {
    let (name, rest) = line.split_once(" is ").unwrap();
    let (coords, reference_name) = rest.split_once(" from ").unwrap();
    let (x, y) = parse_coordinates(coords);
    (name.to_string(), Relative(x, y, reference_name.to_string()))
}

fn parse_absolute_instruction(line: &str) -> (String, Instruction) {
    let (name, coords) = line.split_once(" is at ").unwrap();
    let (x, y) = parse_coordinates(coords);
    (name.to_string(), Absolute(x, y))
}

fn parse_coordinates(text: &str) -> (isize, isize) {
    let (x, y) = text.split_once(",").unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

#[derive(Debug)]
enum Instruction {
    Absolute(isize, isize),
    Relative(isize, isize, String),
    Between(String, String),
}