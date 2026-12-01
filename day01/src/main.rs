use std::collections::{HashMap};

type IdCount = (usize, usize);

type Input = Vec<usize>;

fn parse_input(raw_input: &str) -> Input {
    raw_input
        .lines()
        .map(|line| {
            line.trim().parse::<usize>().unwrap()
        })
        .collect()
}

fn solve_part1(input: &Input) -> usize {
    let mut ids: HashMap<usize, usize> = HashMap::new();
    let mut best_ids: (IdCount, IdCount, IdCount) = ((0, 0), (0, 0), (0, 0));

    for &id in input.iter() {
        let count = ids.entry(id).and_modify(|e| *e += 1).or_insert(1);
        if *count > best_ids.0.1 {
            best_ids.0 = (id, *count);
            continue;
        }

        if *count > best_ids.1.1 {
            best_ids.1 = (id, *count);
            continue;
        }

        if *count > best_ids.2.1 {
            best_ids.2 = (id, *count);
        }
    }

    best_ids.0.0 * best_ids.1.0 * best_ids.2.0
}

fn get_higher(ids: &mut (IdCount, IdCount, IdCount)) -> &mut IdCount {
    let mut id = &mut ids.0;
    if ids.1.1 > id.1 {
        id = &mut ids.1;
    }

    if ids.2.1 > id.1 {
        id = &mut ids.2;
    }
    id
}

fn solve_part2(input: &Input) -> usize {
    let mut ids: HashMap<usize, usize> = HashMap::new();
    for &id in input.iter() {
        ids.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let total_count = ids.len();
    let mut best_ids: (IdCount, IdCount, IdCount) = ((0, total_count), (0, total_count), (0, total_count));
    for (id, count) in ids.iter() {
        if *count < best_ids.0.1 || *count < best_ids.1.1 || *count < best_ids.2.1 {
            let higher = get_higher(& mut best_ids);
            higher.0 = *id;
            higher.1 = *count;
        }
    }

    best_ids.0.0 * best_ids.1.0 * best_ids.2.0
}

fn main() {
    let raw_data = include_str!("../input/input-01.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 01:");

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

    const RAW_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn check_part1_result() {
        let input = parse_input(RAW_INPUT);
        let result = solve_part1(&input);
        assert_eq!(result, 186276);
    }

    #[test]
    fn check_part2_result() {
        let input = parse_input(RAW_INPUT);
        let result = solve_part2(&input);
        assert_eq!(result, 193050);
    }
}


