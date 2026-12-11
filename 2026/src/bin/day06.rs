use std::collections::{HashMap, HashSet};
use aoc2026::read_utils::read_lines;

fn main() {
    let lines = read_lines("inputs/day06.txt");
    let graph = construct_graph(lines);
    let (net, offset) = find_correctly_untangled_net(&graph);
    println!("{}", net[net.len() / 2][net.len() / 2]);
    let coordinates = find_coordinates_of(&net, 2026);
    println!("{:?}", (coordinates.0 as isize + offset.0, coordinates.1 as isize + offset.1));
}

fn construct_graph(lines: Vec<String>) -> Graph {
    let mut graph = Graph::new();
    for line in lines {
        let split: Vec<&str> = line.split("-").collect();
        let node1: usize = split[0].parse().unwrap();
        let neighbors = parse_neighbors(split[1]);
        for node2 in neighbors {
            graph.add_edge(node1, node2);
        }
    }
    graph
}

fn parse_neighbors(line: &str) -> Vec<usize> {
    line.split(",").map(|node| node.parse().unwrap()).collect()
}

fn untangle_net(graph: &Graph, first_node: Option<usize>, second_node: Option<usize>) -> Vec<Vec<usize>> {
    let side_length = graph.size().isqrt();
    let mut grid = vec![vec![0; side_length]; side_length];
    let mut used = HashSet::new();
    if let Some(top_left) = first_node {
        grid[0][0] = top_left;
        used.insert(top_left);
    }
    if let Some(second_node) = second_node {
        grid[0][1] = second_node;
        used.insert(second_node);
    }
    for row in 0..side_length {
        for col in 0..side_length {
            if grid[row][col] != 0 { continue;}
            let top = if row > 0 { grid.get(row - 1).and_then(|row| row.get(col)) } else { None };
            let left = if col > 0 { grid.get(row).and_then(|row| row.get(col - 1)) } else { None };
            let node = graph.find_node_with_neighbors(top, left, &used).unwrap();
            grid[row][col] = node;
            used.insert(node);
        }
    }
    grid
}

fn find_correctly_untangled_net(graph: &Graph) -> (Vec<Vec<usize>>, (isize, isize)) {
    let corners = graph.get_corner_nodes();
    let pairs = construct_all_corner_neighbor_pairs(&corners);
    for (node1, node2) in pairs.iter() {
        let net = untangle_net(graph, Some(*node1), Some(*node2));
        let offset1 = calculate_offset_of_node(&net, 1, 47, 30);
        let offset2 = calculate_offset_of_node(&net, 2, 29, 59);
        let offset3 = calculate_offset_of_node(&net, 3, 56, 35);
        if offset1 == offset2 && offset2 == offset3 {
            return (net, offset1);
        }
    }
    panic!("No correctly untangled net found");
}

fn calculate_offset_of_node(net: &Vec<Vec<usize>>, node: usize, x: isize, y: isize) -> (isize, isize) {
    let (row, col) = find_coordinates_of(&net, node);
    let (offset_x, offset_y) = (x-row as isize, y-col as isize);
    (offset_x, offset_y)
}

fn construct_all_corner_neighbor_pairs(corners: &Vec<(&usize, &Node)>) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    for (id, node) in corners {
        for neighbor in node.neighbors.iter() {
            result.push((**id, *neighbor));
        }
    }
    result
}

fn find_coordinates_of(net: &Vec<Vec<usize>>, node: usize) -> (usize, usize) {
    for row in 0..net.len() {
        for col in 0..net[row].len() {
            if net[row][col] == node {
                return (row, col);
            }
        }
    }
    panic!("Node {} not found in net {:?}", node, net);
}

struct Node {
    neighbors: Vec<usize>
}

struct Graph {
    nodes: HashMap<usize, Node>
}

impl Graph {

    fn new() -> Self {
        Self {
            nodes: HashMap::new()
        }
    }

    fn size(&self) -> usize {
        self.nodes.len()
    }

    fn add_edge(&mut self, node1: usize, node2: usize) {
        self.nodes.entry(node1).or_insert(Node { neighbors: Vec::new() }).neighbors.push(node2);
        self.nodes.entry(node2).or_insert(Node { neighbors: Vec::new() }).neighbors.push(node1);
    }

    fn find_node_with_neighbors(&self, left: Option<&usize>, top: Option<&usize>, ignore: &HashSet<usize>) -> Option<usize> {
        match (left, top) {
            (Some(left), Some(top)) => self.nodes.iter().find(|(id, node)| {
                !ignore.contains(id) && node.neighbors.contains(&left) && node.neighbors.contains(&top)
            }).map(|(node_id, _)| *node_id),
            (Some(left), None) => self.find_border_node(left, ignore),
            (None, Some(top)) => self.find_border_node(top, ignore),
            (None, None) => self.find_corner_node(ignore)
        }
    }

    fn find_corner_node(&self, ignore: &HashSet<usize>) -> Option<usize> {
        self.nodes.iter().find(|(id, node)| node.neighbors.len() == 2 && !ignore.contains(id)).map(|(node, _)| *node)
    }

    fn find_border_node(&self, neighbor: &usize, ignore: &HashSet<usize>) -> Option<usize> {
        self.nodes.iter().find(|(id, node)| node.neighbors.len() <= 3 && !ignore.contains(id) && node.neighbors.contains(&neighbor)).map(|(node, _)| *node)
    }

    fn get_corner_nodes(&self) -> Vec<(&usize, &Node)> {
        self.nodes.iter().filter(|(_, node)| node.neighbors.len() == 2).collect()
    }
}