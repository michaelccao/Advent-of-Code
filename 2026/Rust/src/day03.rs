use crate::helper::read_data;
use std::collections::HashSet;

pub fn main() {
    let data: String = read_data("../Data/Day03.txt");
    let (trees, tree_set) = get_trees(&data);
    let (p1, p2) = find_squres(&trees, &tree_set);

    println!("{p1}\n{p2}");
}

fn get_trees(data: &String) -> (Vec<(i32, i32)>, HashSet<(i32, i32)>) {
    let mut trees: Vec<(i32, i32)> = Vec::new();
    let mut tree_set: HashSet<(i32, i32)> = HashSet::new();

    for (i,line) in data.lines().enumerate() {
        for (j,c) in line.chars().enumerate() {
            if c == '#' {
                trees.push((i as i32, j as i32));
                tree_set.insert((i as i32, j as i32));
            }
        }
    }

    (trees, tree_set)
}

fn find_squres(trees: &Vec<(i32, i32)>, tree_set: &HashSet<(i32, i32)>) -> (u32, u32) {
    let mut p1: u32 = 0;
    let mut p2: u32 = 0;

    let mut squares: HashSet<Vec<(i32,i32)>> = HashSet::new();

    for i in 1..trees.len() {
        for j in i+1..trees.len() {
            let (y,x) = trees[i];
            let (y2,x2) = trees[j];
            let dx = x2 - x;
            let dy = y2 - y;

            let x3 = x - dy;
            let y3 = y + dx;
            let x4 = x2 - dy;
            let y4 = y2 + dx;

            if tree_set.contains(&(y3,x3)) && tree_set.contains(&(y4,x4)) {
                let mut square: Vec<(i32,i32)> = vec![(y,x), (y2,x2), (y3,x3), (y4,x4)];
                square.sort_unstable();
                if squares.insert(square) {
                    p2 += 1;
                    if dx == 0 || dy == 0 {
                        p1 += 1;
                    }
                }
            }
        }        
    }

    (p1, p2)
}