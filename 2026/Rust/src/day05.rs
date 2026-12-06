use crate::helper::read_data;
use std::collections::HashSet;

pub fn main() {
    let data: String = read_data("../Data/Day05.txt");
    let instructions: Vec<&str> = data.split(" ").map(|s| s.strip_prefix("[").unwrap().strip_suffix("]").unwrap()).collect();

    let p1 = three_commands(&instructions);
    let p2 = explore(&instructions);

    println!("{p1}\n{p2}");
}

fn execute_instruction(instruction: &str, state: i32) -> i32 {
    if let Ok(num) = instruction.parse::<i32>() {
        return state*10+num;
    } else if instruction.starts_with("*") {
        let num: i32 = instruction[1..].parse::<i32>().unwrap();
        return state*num;
    } else if instruction.starts_with("/") {
        let num: i32 = instruction[1..].parse::<i32>().unwrap();
        return state/num
    } else if instruction.contains("->") {
        let mut nums = instruction.split("->");
        let num1 = nums.next().unwrap();
        let num2 = nums.next().unwrap();
        return format!("{}", state).replace(num1, num2).parse::<i32>().unwrap();
    } else if instruction == "oct" {
        return format!("{:o}", state).parse::<i32>().unwrap();
    } else if instruction == "bksp" {
        return state / 10;
    }

    state
}

fn three_commands(instructions: &Vec<&str>) -> i32 {
    let mut results: HashSet<i32> = HashSet::new();

    for &i1 in instructions {
        for &i2 in instructions {
            for &i3 in instructions {
                results.insert(
                    execute_instruction(i3, 
                        execute_instruction(i2, 
                            execute_instruction(i1, 0)
                        )
                    )
                );
            }
        }
    }

    results.iter().sum()
}

fn explore(instructions: &Vec<&str>) -> i32 {
    let mut visited: HashSet<i32> = HashSet::new();

    let mut nodes: Vec<i32> = vec![0];

    while nodes.len() > 0 {
        let node = nodes.pop().unwrap();

        for &instruction in instructions {
            let state2 = execute_instruction(instruction, node);
            if state2 > 9999 {
                continue;
            }
            if !visited.contains(&state2) {
                visited.insert(state2);
                nodes.push(state2);

            }
        }
            
    }

    visited.iter().sum()
}