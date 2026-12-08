use aoc2026::read_utils::read_lines;

fn main() {
    let lines = read_lines("inputs/day04.txt");
    let long_line = lines.join("");
    let mut sum = 0;
    for line in lines {
        sum += find_min_pattern_length(&line);
    }
    println!("{}", sum);
    println!("long barcode {}", find_min_pattern_length(&long_line))
}

fn find_min_pattern_length(line: &str) -> usize {
    for i in 1..line.len() {
        if validate_pattern(&line, i) {
            return i
        }
    }
    line.len()
}

fn validate_pattern(line: &str, pattern_length: usize) -> bool{
    let pattern = line[0..pattern_length].to_string();
    let mut pattern_chars = pattern.chars().collect::<Vec<char>>();

    for (index, char_in_line) in line.chars().enumerate() {
        let pattern_index = index % pattern_length;
        if pattern_chars[pattern_index] == '?' {
            pattern_chars[pattern_index] = char_in_line;
        }
        if char_in_line != pattern_chars[pattern_index] && char_in_line != '?' {
            return false;
        }
    }
    true
}