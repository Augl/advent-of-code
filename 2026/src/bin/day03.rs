use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let forest = read_forest("inputs/day03.txt");
    println!("{}, {}", count_squares(&forest), count_rotated_squared(&forest));
}

fn count_rotated_squared(forest: &Forest) -> usize {
    let mut count = 0;
    for tree1 in forest.all_trees() {
        for tree2 in forest.all_trees() {
            if forest.contains_square_spanned_by(&tree1, &tree2) {
                count += 1;
            }
        }
    }
    count
}

fn count_squares(forest: &Forest) -> usize {
    let mut count = 0;
    for row in 0..forest.height {
        count += count_squares_starting_in_row(forest, row);
    }
    count
}

fn count_squares_starting_in_row(forest: &Forest, row: usize) -> usize {
    let mut count = 0;
    let trees: Vec<Tree> = forest.trees_in_row(row).collect();
    for i in 0..trees.len() {
        let tree1 = &trees[i];
        for j in (i+1)..trees.len() {
            let tree2 = &trees[j];
            if forest.contains_square_spanned_by(tree1, tree2) {
                count += 1;
            }
        }
    }
    count
}

fn read_forest(path: &str) -> Forest {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let lines: Result<Vec<String>, _> = reader.lines().collect();
    Forest::from_lines(&lines.unwrap())
}

#[derive(Debug, Hash, PartialEq, Eq)]
struct Tree {
    row: usize,
    col: usize,
}

#[derive(Copy, Clone)]
enum Tile {
    Tree,
    Grass,
}

struct Forest {
    tiles: Vec<Tile>,
    height: usize,
    width: usize,
}

impl Forest {
    const TREE: char = '#';

    fn from_lines(lines: &Vec<String>) -> Self{
        let height = lines.len();
        let width = lines[0].len();
        let mut tiles = Vec::new();
        for line in lines.iter() {
            for ch in line.chars() {
                if ch == Self::TREE {
                    tiles.push(Tile::Tree);
                } else {
                    tiles.push(Tile::Grass);
                }
            }
        }
        Forest {
            tiles,
            height,
            width,
        }
    }

    fn get(&self, row: usize, col: usize) -> Option<&Tile> {
        let index = row * self.width + col;
        self.tiles.get(index)
    }

    fn trees_in_row(&self, row: usize) -> impl Iterator<Item = Tree> + '_ {
        let start = row * self.width;
        let end = start + self.width;
        self.tiles[start..end]
            .iter()
            .enumerate()
            .filter(|(_, tile)| matches!(tile, Tile::Tree))
            .map(move |(col, _)| Tree { row, col })
    }

    fn all_trees(&self) -> impl Iterator<Item = Tree> + '_ {
        self.tiles.iter().enumerate()
            .filter(|(_, tile)| matches!(tile, Tile::Tree))
            .map(|(i, _)| Tree { row: i / self.height, col: i % self.width })
    }

    fn contains_square_spanned_by(&self, tree1: &Tree, tree2: &Tree) -> bool {
        if tree1 == tree2 || tree1.col == tree2.col {
            return false;
        }
        if tree2.row < tree1.row || tree2.col < tree1.col {
            return false;
        }
        let delta_row = tree2.row - tree1.row;
        let delta_col = tree2.col - tree1.col;
        if tree1.col < delta_row || tree2.col < delta_row {
            return false;
        }
        let tile3 = self.get(tree1.row + delta_col, tree1.col - delta_row);
        let tile4 = self.get(tree2.row + delta_col, tree2.col - delta_row);
        matches!((tile3, tile4), (Some(Tile::Tree), Some(Tile::Tree)))
    }
}