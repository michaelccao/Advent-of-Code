use crate::helper::read_data;
use std::collections::{HashMap, HashSet, VecDeque};

pub fn main() {
    let data: String = read_data("../Data/Day06.txt");
    let connections: HashMap<&str, Vec<&str>> = get_connections(&data);

    let p1 = find_center(&connections);
    let p2 = find_target("2026", &connections);

    println!("{p1}");
    println!("{p2:?}");

}

fn get_connections(data: &String) -> HashMap<&str, Vec<&str>> {
    let mut connections: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in data.lines() {
        let mut mapping = line.split("-");
        let light: &str = mapping.next().unwrap();
        if !connections.contains_key(light) {
            connections.insert(light, Vec::new());
        }

        for light2 in mapping.next().unwrap().split(",") {
            connections.get_mut(light).unwrap().push(light2);

            if let Some(lights) = connections.get_mut(light2) {
                lights.push(light);
            } else {
                connections.insert(light2, vec![light]);
            }
        }

    }

    connections
}

fn find_center<'a>(connections: &'a HashMap<&str, Vec<&str>>) -> &'a str {
    let corners: HashMap<&str, Vec<&str>> = connections.iter().filter(|(k, v)| v.len() == 2).map(|(k,v)| (k.clone(), v.clone())).collect();

    for (&light, _) in connections {
        let mut corner_dist: Option<i32> = None;
        let mut matching_corners: i32 = 0;

        for (&corner, _) in &corners {
            let dist = get_distance(light, corner, connections);
            if corner_dist.is_none() {
                corner_dist = Some(dist);
                matching_corners += 1;
            } else if let Some(dist2) = corner_dist {
                if dist2 == dist {
                    matching_corners += 1;
                } else {
                    break;
                }
            }
        }
        
        if matching_corners == 4 {
            return light
        }
    }

    ""
}

fn get_distance(start: &str, end: &str, connections: &HashMap<&str, Vec<&str>>) -> i32 {
    let mut nodes: VecDeque<(&str, i32)> = VecDeque::new();
    let mut visited: HashSet<&str> = HashSet::new();

    nodes.push_back((start, 0));

    while nodes.len() > 0 {
        let (node, dist) = nodes.pop_front().unwrap();
        if node == end {
            return dist
        }

        for &node2 in &connections[node] {
            if !visited.contains(node2) {
                visited.insert(node2);
                nodes.push_back((node2, dist+1));
            }
        }
    }

    0
}

fn find_target(target: &str, connections: &HashMap<&str, Vec<&str>>) -> (i32, i32) {
    let mut coords: HashMap<&str, (i32, i32)> = HashMap::from([
        ("1", (47, 30)),
        ("2", (29, 59)),
        ("3", (56, 35)),
    ]);

    while !coords.contains_key(target) {
        let mut new_coords: HashMap<&str, (i32, i32)> = HashMap::new();

        for &light in connections.keys() {
            let mut candidates: HashSet<(i32, i32)> = HashSet::new();
            

            for (&light2, &coords2) in &coords {
                let dist = get_distance(light, light2, connections);
                let new_candidates = generate_candidates(coords2, dist);
                if candidates.len() == 0 {
                    candidates = new_candidates;
                } else {
                    candidates = &candidates & &new_candidates;
                }

                if candidates.len() == 1 {
                    let &candidate = candidates.iter().next().unwrap();
                    new_coords.insert(light, candidate);
                    break;
                }
            }
            coords.extend(new_coords.clone());
        }
    }

    coords[target]
}

fn generate_candidates(coords: (i32, i32), distance: i32) -> HashSet<(i32, i32)> {
    let mut candidates: HashSet<(i32, i32)> = HashSet::new();
    let (x,y) = coords;

    for (dx, dy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        for i in 0..distance+1 {
            candidates.insert((x+dx*i, y+dy*(distance-i)));
        }
    }

    candidates
}