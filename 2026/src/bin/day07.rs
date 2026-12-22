use std::collections::{HashMap, HashSet};
use std::fmt;
use aoc2026::read_utils::read_lines;

fn main() {
    let lines = read_lines("inputs/day07.txt");
    let mut equations = vec![];
    let mut all_variables = HashSet::new();
    for line in lines {
        let (equation, variables) = parse_instruction(&line);
        all_variables.extend(variables);
        equations.push(equation);
    }
    let mut matrix = create_matrix(&equations, &all_variables.iter().collect());
    let result = perform_gaussian_elimination(&mut matrix);
    match result.get("SHOVEL") {
        Some(point) => println!("Shovel: {}", point),
        None => println!("No solution found for SHOVEL")
    }
    match result.get("X") {
        Some(point) => println!("X: {}", point),
        None => println!("No solution found for X")
    }
}

fn create_matrix(equations: &Vec<Equation>, all_variables: &Vec<&String>) -> Matrix {
    let column_indices: HashMap<&String, usize> = all_variables
        .iter()
        .copied()
        .enumerate()
        .map(|(index, string)| (string, index))
        .collect();
    let number_of_variables = all_variables.len();
    let number_of_equations = equations.len();
    let mut matrix = vec![vec![0.0; number_of_variables+2]; number_of_equations];
    for (index, eq) in equations.iter().enumerate() {
        matrix[index][number_of_variables] = eq.result.x;
        matrix[index][number_of_variables+1] = eq.result.y;
        for term in eq.terms.iter() {
            matrix[index][column_indices[&term.variable]] = term.coefficient;
        }
    }
    Matrix{matrix, columns: all_variables.iter().map(|s| s.to_string()).collect(), n_rows: number_of_equations, n_columns: number_of_variables+2}
}

fn perform_gaussian_elimination(matrix: &mut Matrix) -> HashMap<String, Point>{
    let mut current_row = 0;
    for col in 0..matrix.n_columns-1 {
        find_and_swap_pivot(matrix, col, &current_row);
        eliminate_below(matrix, col, current_row);
        if current_row < matrix.n_rows && matrix.get(current_row, col).abs() > 0.001 {
            current_row += 1;
        }
    }
    current_row = matrix.n_rows-1;
    for reverse_col in 0..matrix.n_columns-3 {
        let col = matrix.n_columns - 3 - reverse_col;
        if matrix.get(current_row, col).abs() < 0.001 {
            continue;
        }
        perform_back_substitution(matrix, current_row, col);
        current_row -= 1;
    }
    extract_result(matrix)
}

fn extract_result(matrix: &Matrix) -> HashMap<String, Point> {
    let mut result = HashMap::new();
    for col in 0..matrix.n_columns-3 {
        for row in 0..matrix.n_rows {
            if matrix.get(row, col).abs() < 0.001 { continue; }
            let factor = 1.0/matrix.get(row, col);
            let x = matrix.get(row, matrix.n_columns-2) * factor;
            let y = matrix.get(row, matrix.n_columns-1) * factor;
            result.insert(matrix.columns[col].to_string(), Point{x, y});
        }
    }
    result
}

fn perform_back_substitution(matrix: &mut Matrix, row: usize, col: usize) {
    for current_row in 0..row {
        if matrix.get(current_row, col).abs() < 0.001 { continue; }
        let factor = matrix.get(current_row, col) / matrix.get(row, col);
        matrix.subtract_scaled_row(current_row, row, factor);
    }
}

fn find_and_swap_pivot(matrix: &mut Matrix, col: usize, current_row: &usize) {
    let pivot_row = matrix.column(col).enumerate().find(|(row, val)| row > current_row && **val != 0.0);
    if let Some((row, _)) = pivot_row {
        matrix.swap_rows(*current_row, row);
    }
}

fn eliminate_below(matrix: &mut Matrix, col: usize, current_row: usize) {
    if current_row >= matrix.n_rows {
        return;
    }
    let current_row_value = *matrix.get(current_row, col);
    if current_row_value == 0.0 {
        return;
    }
    for row in current_row+1..matrix.n_rows {
        let factor = matrix.get(row, col) / current_row_value;
        matrix.subtract_scaled_row(row, current_row, factor);
    }
}

// Parsing

fn parse_instruction(line: &str) -> (Equation, HashSet<String>) {
    if line.contains("is at") {
        parse_absolute_instruction(line)
    } else if line.contains("is between") {
        parse_between_instruction(line)
    } else {
        parse_relative_instruction(line)
    }
}

fn parse_between_instruction(line: &str) -> (Equation, HashSet<String>) {
    let (name, rest) = line.split_once(" is between ").unwrap();
    let (reference_name1, reference_name2) = rest.split_once(" and ").unwrap();
    let term1 = Term{variable: name.to_string(), coefficient: 2.0};
    let term2 = Term{variable: reference_name1.to_string(), coefficient: -1.0};
    let term3 = Term{variable: reference_name2.to_string(), coefficient: -1.0};
    (Equation{result: Point::new(0.0, 0.0), terms: vec![term1, term2, term3]}, HashSet::from([name.to_string(), reference_name1.to_string(), reference_name2.to_string()]))
}

fn parse_relative_instruction(line: &str) -> (Equation, HashSet<String>) {
    let (name, rest) = line.split_once(" is ").unwrap();
    let (coords, reference_name) = rest.split_once(" from ").unwrap();
    let result = parse_coordinates(coords);
    let term1 = Term{variable: name.to_string(), coefficient: 1.0};
    let term2 = Term{variable: reference_name.to_string(), coefficient: -1.0};
    (Equation{result, terms: vec![term1, term2]}, HashSet::from([name.to_string(), reference_name.to_string()]))
}

fn parse_absolute_instruction(line: &str) -> (Equation, HashSet<String>) {
    let (name, coords) = line.split_once(" is at ").unwrap();
    let result = parse_coordinates(coords);
    let term = Term{variable: name.to_string(), coefficient: 1.0};
    (Equation{result, terms: vec![term]}, HashSet::from([name.to_string()]))
}

fn parse_coordinates(text: &str) -> Point {
    let (x, y) = text.split_once(",").unwrap();
    Point::new(x.parse().unwrap(), y.parse().unwrap())
}

// Structs

struct Equation {
    result: Point,
    terms: Vec<Term>,
}

impl fmt::Display for Equation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for term in self.terms.iter() {
            write!(f, "{}", term)?;
        }
        write!(f, " = {}", self.result)
    }
}

struct Term {
    variable: String,
    coefficient: f64,
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " + {}{}", self.coefficient, self.variable)
    }
}

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

struct Matrix {
    matrix: Vec<Vec<f64>>,
    columns: Vec<String>,
    n_rows: usize,
    n_columns: usize,
}

impl Matrix {

    fn swap_rows(&mut self, row1: usize, row2: usize) {
        self.matrix.swap(row1, row2);
    }

    fn column(&self, index: usize) -> impl Iterator<Item = &f64> {
        self.matrix.iter().map(move |row| &row[index])
    }

    fn get(&self, row: usize, col: usize) -> &f64 {
        &self.matrix[row][col]
    }

    fn subtract_scaled_row(&mut self, row1: usize, row2: usize, scale: f64) {
        for col in 0..self.n_columns {
            self.matrix[row1][col] -= scale * self.matrix[row2][col];
        }
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for column in self.columns.iter() {
            write!(f, "{:>10}", column)?;
        }
        writeln!(f)?;
        for row in self.matrix.iter() {
            for value in row.iter() {
                write!(f, "{:10.2}", value)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}