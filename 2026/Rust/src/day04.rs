use crate::helper::read_data;

pub fn main() {
    let data: String = read_data("../Data/Day04.txt");
    let instructions: Vec<&str> = data.lines().collect();
    let long_instruct: String = instructions.join("");

    let p1: usize = instructions.iter().map(|&s| shortest_instruction(s)).sum();
    let p2: usize = shortest_instruction(&long_instruct);

    println!("{p1}\n{p2}")
}

fn match_n(s: &str, n: usize) -> bool {
    let s: Vec<char> = s.chars().collect();
    for i in 0..n {
        let mut c: char = s[i];
        let mut j: usize = i+n;
        while j < s.len() {
            if c == '?' && s[j] != '?' {
                c = s[j];
            } else if c != s[j] && c != '?' && s[j] != '?' {
                return false
            }
            j += n;
        }
    }
    return true
}

fn shortest_instruction(s: &str) -> usize {
    for n in 1..s.len() {
        if match_n(s, n) {
            return n;
        }
    }
    return s.len();
}