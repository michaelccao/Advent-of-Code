use crate::helper::read_data;
use std::collections::{HashMap, HashSet};

pub fn main() {
    let data: String = read_data("../Data/Day01.txt");
    let mut count: HashMap<i32,i32> = HashMap::new();
    for line in data.lines() {
        let num: i32 = line.parse().unwrap();
        if let Some(ct) = count.get_mut(&num) {
            *ct += 1;
        } else {
            count.insert(num, 1);
        }
    }
    let mut sorted: Vec<(&i32, &i32)> = count.iter().collect();
    sorted.sort_unstable_by_key(|num| num.1);

    let p2 = sorted[0].0*sorted[1].0*sorted[2].0;
    sorted.reverse();
    let p1 = sorted[0].0*sorted[1].0*sorted[2].0;

    println!("{p1}\n{p2}");
}