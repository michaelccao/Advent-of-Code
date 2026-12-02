use crate::helper::read_data;
use std::collections::{HashMap, HashSet};

pub fn main() {
    let data: String = read_data("../Data/Day02.txt");
    let bad_directions = worst_directions(&data);

    let p1 = total_distance(&data);
    let p2 = total_distance(&bad_directions);

    println!("{p1}\n{p2}");
}

fn distance(a: char, b: char) -> i32 {
    let positions: HashMap<char, i32> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let a = positions[&a];
    let b = positions[&b];

    if b > a {
        return b-a
    } else {
        return b-a+6
    }
}

fn total_distance(directions: &String) -> i32 {
    let mut total: i32 = 0;
    let mut current: char = 'r';
    for c in directions.chars() {
        total += distance(current, c);
        current = c;
    }
    total
}

fn worst_directions(directions: &String) -> String {
    let key: HashMap<char, i32> = HashMap::from([
        ('r', 0),
        ('v', 1),
        ('b', 2),
        ('g', 3),
        ('y', 4),
        ('o', 5),
    ]);

    let mut worst_directions: Vec<char> = directions.chars().collect::<Vec<char>>();
    worst_directions.sort_unstable_by_key(|c| key[&c]);

    worst_directions.iter().collect()
}