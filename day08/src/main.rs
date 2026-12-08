struct Input {
    seed: Vec<char>,
    start: usize,
    length: usize,
}

fn parse_input(raw_input: &str) -> Input {
    let mut seed: Option<Vec<char>> = None;
    let mut start: Option<usize> = None;
    let mut length: Option<usize> = None;

    for (index, line) in raw_input.lines().enumerate() {
        let trimmed = line.trim();
        if 0 == index {
            let parts = trimmed.split(" ").collect::<Vec<&str>>();
            seed = Some(parts[1].chars().collect::<Vec<char>>());
        } else if 1 == index {
            let parts = trimmed.split(" ").collect::<Vec<_>>();
            let value = parts[2].parse::<usize>().unwrap();
            start = Some(value);
        } else if 2 == index {
            let parts = trimmed.split(" ").collect::<Vec<_>>();
            let value = parts[2].parse::<usize>().unwrap();
            length = Some(value);
        }
    }

    Input {
        seed: seed.unwrap(),
        start: start.unwrap() - 1,
        length: length.unwrap(),
    }
}

fn build_buffer(input: &Input, min_len: usize) -> Vec<char> {
    let mut buffer: Vec<char> = Vec::with_capacity(min_len * 10);
    buffer.append(&mut input.seed.clone());
    for step in 0.. {
        if buffer.len() >= min_len {
            break;
        }

        let last_index = 2 * step;
        for char_index in (step..=last_index).rev() {
            let char = buffer[char_index];
            buffer.push(char);
        }
    }

    buffer
}

fn solve_part1(input: &Input) -> String {
    let min_len = input.start + input.length;
    let buffer = build_buffer(input, min_len);
    let password = &buffer[input.start..min_len].iter().collect::<String>();
    password.to_string()
}

fn compute_char_at(pos: usize, seed: &Vec<char>) -> char {
    // Get the required step to get a char at 'pos'
    let mut start_step_index = seed.len();
    let mut step = 0;
    loop {
        start_step_index += step;
        if start_step_index <= pos && start_step_index + step >= pos {
            break;
        }

        step += 1;
    }

    let offset = pos - start_step_index;

    // Compute distance between start_step_index and last previous mirrored position
    let mirrored_last_index = step * 2;

    // Compute previous "mirrored" location
    let previous_pos = mirrored_last_index - offset;
    if previous_pos < seed.len() {
        seed[previous_pos]
    } else {
        compute_char_at(previous_pos, seed)
    }
}

fn solve_part2(input: &Input) -> String {
    let seed_len = input.seed.len();
    let start_index = input.start + 100000000000000;

    let mut result: Vec<char> = Vec::with_capacity(input.length);
    for pos in start_index..start_index + input.length {
        let c = compute_char_at(pos, &input.seed);
        result.push(c);
    }

    result.iter().collect()
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 08:");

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
            "Seed: abcde
            Password start: 60
            Password length: 8",
        );
        let result = solve_part1(&input);
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn check_part2_result() {
        let input = parse_input(
            "Seed: abcde
            Password start: 60
            Password length: 8",
        );
        let result = solve_part2(&input);
        assert_eq!(result, "edebcaac");
    }
}
