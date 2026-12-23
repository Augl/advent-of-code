use aoc2026::read_utils::read_lines;

fn main() {
    let lines = read_lines("inputs/day08.txt");
    let (_, seed) = lines[0].split_once(": ").unwrap();
    let start_index = lines[1]
        .split_once(": ")
        .and_then(|(_, text)| text.parse::<usize>().ok())
        .unwrap()
        - 1;
    let password_length = lines[2]
        .split_once(": ")
        .and_then(|(_, text)| text.parse::<usize>().ok())
        .unwrap();
    println!("{}", resolve_password(seed, start_index, password_length));
    println!(
        "{}",
        resolve_password(seed, start_index + 100000000000000, password_length)
    );
}

fn resolve_password(seed: &str, start_index: usize, password_length: usize) -> String {
    let destination_segments = calculate_destinations(seed, start_index, password_length);
    let source_segments = calculate_sources(destination_segments.len());
    (start_index..start_index + password_length)
        .map(|index| {
            resolve_letter(index, seed, &source_segments, &destination_segments).unwrap_or('?')
        })
        .collect::<Vec<char>>()
        .iter()
        .collect::<String>()
}

fn resolve_letter(
    index: usize,
    seed: &str,
    sources: &Vec<Segment>,
    destinations: &Vec<Segment>,
) -> Option<char> {
    if index < seed.len() {
        return Some(seed.chars().nth(index).unwrap());
    }
    let destination_index = destinations
        .iter()
        .position(|segment| segment.start <= index && segment.end > index)?;
    let destination = &destinations[destination_index];
    let source = &sources[destination_index];
    let position_in_destination = index - destination.start;
    let position_in_source = source.end - position_in_destination - 1;
    resolve_letter(position_in_source, seed, sources, destinations)
}

fn calculate_destinations(seed: &str, start_index: usize, password_length: usize) -> Vec<Segment> {
    let mut segments = vec![];
    let mut total_length = seed.len();
    let mut segment_length = 1;
    while total_length < start_index + password_length {
        segments.push(Segment {
            start: total_length,
            end: total_length + segment_length,
        });
        total_length += segment_length;
        segment_length += 1;
    }
    segments
}

fn calculate_sources(number_of_destinations: usize) -> Vec<Segment> {
    let mut segments = vec![];
    for segment in 0..number_of_destinations {
        segments.push(Segment {
            start: segment,
            end: segment + segment + 1,
        })
    }
    segments
}

#[derive(Debug)]
struct Segment {
    start: usize,
    end: usize,
}
