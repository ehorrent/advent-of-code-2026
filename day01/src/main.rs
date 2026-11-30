type Input = Vec<i32>;

fn parse_input(_raw_input: &str) -> Input {vec![]}

fn solve_part1(_input: &Input) -> i32 {
    todo!()
}

fn solve_part2(_input: &Input) -> i32 {
    todo!()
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

    const RAW_INPUT: &str = "";

    #[test]
    fn check_part1_result() {
        let input = parse_input(RAW_INPUT);
        let result = solve_part1(&input);
        assert_eq!(result, 0);
    }

    #[test]
    fn check_part2_result() {
        let input = parse_input(RAW_INPUT);
        let result = solve_part2(&input);
        assert_eq!(result, 0);
    }
}


