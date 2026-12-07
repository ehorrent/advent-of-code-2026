use microlp::{ComparisonOp, OptimizationDirection, Problem, Variable};
use shared::Vector;
use std::collections::HashMap;

#[derive(Clone, Debug)]
enum Instruction {
    Position(Vector),
    From(String, Vector),
    Between(String, String),
}

#[derive(Clone, Debug)]
struct Location {
    name: String,
    instruction: Instruction,
}

impl Location {
    fn resolve_position(&self, locations: &mut HashMap<String, Vector>) -> () {
        let result = match &self.instruction {
            Instruction::Position(p) => Some((self.name.clone(), *p)),
            Instruction::From(from, delta) => {
                if let Some(pos) = locations.get(from) {
                    Some((self.name.clone(), *pos + *delta))
                } else if let Some(pos) = locations.get(&self.name) {
                    Some((from.clone(), *pos - *delta))
                } else {
                    None
                }
            }
            Instruction::Between(a, b) => {
                match (
                    locations.get(a),
                    locations.get(b),
                    locations.get(&self.name),
                ) {
                    (Some(pos_a), Some(pos_b), None) => {
                        let delta = *pos_b - *pos_a;
                        let delta = delta / 2;
                        Some((self.name.clone(), *pos_a + delta))
                    }
                    (Some(pos_a), None, Some(pos_me)) => {
                        let delta = *pos_me - *pos_a;
                        Some((b.clone(), *pos_me + delta))
                    }
                    (None, Some(pos_b), Some(pos_me)) => {
                        let delta = *pos_me - *pos_b;
                        Some((a.clone(), *pos_me + delta))
                    }
                    _ => None,
                }
            }
        };

        if let Some((name, pos)) = result {
            locations.insert(name, pos);
        }
    }
}

type Input = Vec<Location>;

fn parse_input(raw_input: &str) -> Input {
    let re_position = regex::Regex::new(r"(.+) is at (.+),(.+)").unwrap();
    let re_from = regex::Regex::new(r"(.+) is (.+),(.+) from (.+)").unwrap();
    let re_between = regex::Regex::new(r"(.+) is between (.+) and (.+)").unwrap();

    raw_input
        .lines()
        .map(|line| {
            let trimmed_line = line.trim();
            if let Some(caps) = re_position.captures(trimmed_line) {
                let name = &caps[1];
                let x = caps[2].parse::<i64>().unwrap();
                let y = caps[3].parse::<i64>().unwrap();

                Location {
                    name: name.to_string(),
                    instruction: Instruction::Position(Vector { x, y }),
                }
            } else if let Some(caps) = re_from.captures(trimmed_line) {
                let name = &caps[1];
                let x = caps[2].parse::<i64>().unwrap();
                let y = caps[3].parse::<i64>().unwrap();
                let from = caps[4].to_string();

                Location {
                    name: name.to_string(),
                    instruction: Instruction::From(from, Vector { x, y }),
                }
            } else if let Some(caps) = re_between.captures(trimmed_line) {
                let name = &caps[1];
                let a = caps[2].to_string();
                let b = caps[3].to_string();

                Location {
                    name: name.to_string(),
                    instruction: Instruction::Between(a, b),
                }
            } else {
                panic!("Unknown instruction: {}", trimmed_line);
            }
        })
        .collect()
}

// Convert string id into unique integer id (required for microlp variables)
struct LocationIdMapper {
    names: Vec<String>,
    ids: HashMap<String, usize>,
}

impl LocationIdMapper {
    fn new() -> Self {
        LocationIdMapper {
            names: vec![],
            ids: HashMap::new(),
        }
    }

    fn add(&mut self, name: &str) {
        if !self.ids.contains_key(name) {
            let new_id = self.names.len();
            self.names.push(name.to_string());
            self.ids.insert(name.to_string(), new_id);
        }
    }

    fn get_id(&self, name: &str) -> usize {
        *self
            .ids
            .get(name)
            .expect(&format!("Unknown location id: {}", name))
    }

    fn len(&self) -> usize {
        self.names.len()
    }
}

// B plan, use a solver...
fn solve_location(input: &Input, target: &str) -> String {
    let mut id_mapper = LocationIdMapper::new();
    for location in input {
        id_mapper.add(&location.name);
        match &location.instruction {
            Instruction::Position(_) => {}
            Instruction::From(from, _) => id_mapper.add(from),
            Instruction::Between(a, b) => {
                id_mapper.add(a);
                id_mapper.add(b);
            }
        }
    }

    let target_id = id_mapper.get_id(target);

    let mut x_value: f64 = 0.0;
    let mut y_value: f64 = 0.0;
    for x_axis in [true, false] {
        let mut problem = Problem::new(OptimizationDirection::Maximize);
        let variables: Vec<Variable> = (0..id_mapper.len())
            .map(|id| {
                let obj = if id == target_id { 1.0 } else { 0.0 };
                problem.add_var(obj, (f64::NEG_INFINITY, f64::INFINITY))
            })
            .collect();

        for location in input {
            let (terms, rhs): (Vec<(Variable, f64)>, f64) = match &location.instruction {
                Instruction::Position(position) => {
                    let location_var = variables[id_mapper.get_id(&location.name)];
                    // location = position
                    (vec![(location_var, 1.0)], if x_axis { position.x as f64 } else { position.y as f64})
                }
                Instruction::From(from, delta) => {
                    let location_var = variables[id_mapper.get_id(&location.name)];
                    let from_var = variables[id_mapper.get_id(from)];
                    // location - from = delta
                    (
                        vec![(location_var, 1.0), (from_var, -1.0)],
                        if x_axis { delta.x as f64 } else { delta.y as f64},
                    )
                }
                Instruction::Between(a, b) => {
                    let location_var = variables[id_mapper.get_id(&location.name)];
                    let a_var = variables[id_mapper.get_id(a)];
                    let b_var = variables[id_mapper.get_id(b)];
                    // 2*location - a - b = 0
                    (vec![(location_var, 2.0), (a_var, -1.0), (b_var, -1.0)], 0.0)
                }
            };

            problem.add_constraint(&terms, ComparisonOp::Eq, rhs);
        }

        let outcome = problem.solve().expect("Unable to solve");
        let value = outcome
            .solution()
            .expect("Unable to get solution")
            .var_value(variables[target_id]);

        if x_axis {
            x_value += value
        } else {
            y_value += value
        }
    }

    format!("{},{}", x_value, y_value)
}

fn find_location(input: &Input, target: &str) -> String {
    let mut positions = HashMap::new();

    loop {
        let count = positions.len();
        for loc in input.iter() {
            loc.resolve_position(&mut positions);
            if loc.name == target {
                if let Some(pos) = positions.get(&loc.name) {
                    let pos_str = format!("{},{}", pos.x, pos.y);
                    return pos_str;
                }
            }
        }

        if positions.len() == count {
            panic!("No solution found");
        }
    }
}

fn solve_part1(input: &Input) -> String {
    find_location(input, "SHOVEL")
}

fn solve_part2(input: &Input) -> String {
    solve_location(input, "X")
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 07:");

    // Part 1
    let result = solve_part1(&input);
    println!("  Part 1 - Final code: {}", result);

    // Part 2
    let result = solve_part2(&input);
    println!("  Part 2 - Final code: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_part1_result() {
        let input = parse_input(
            "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
        );
        let result = solve_part1(&input);
        assert_eq!(result, "10185,13797");
    }
}
