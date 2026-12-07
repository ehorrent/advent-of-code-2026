use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy)]
enum Action {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

type Input = Vec<Action>;

struct ScreenValue {
    number: usize,
}

impl ScreenValue {
    fn from_digit(number: usize) -> Self {
        Self { number }
    }

    fn from_string(number_str: &str) -> Self {
        Self {
            number: number_str.parse().unwrap(),
        }
    }

    fn execute(&self, action: &Action) -> Self {
        match action {
            Action::Append(n) => {
                let next_value = self.number * 10 + n;
                ScreenValue::from_digit(next_value)
            }
            Action::Multiply(n) => {
                let next_value = self.number * n;
                ScreenValue::from_digit(next_value)
            }
            Action::Divide(n) => {
                let next_value = self.number / n;
                ScreenValue::from_digit(next_value)
            }
            Action::Replace(old, new) => {
                let number_str = self.number.to_string();
                let next_value = number_str.replace(&old.to_string(), &new.to_string());
                ScreenValue::from_string(&next_value)
            }
            Action::Oct => {
                let next_value = format!("{:o}", self.number);
                ScreenValue::from_string(&next_value)
            }
            Action::Backspace => {
                let next_value = self.number / 10;
                ScreenValue::from_digit(next_value)
            }
        }
    }
}

fn parse_input(raw_input: &str) -> Input {
    let re = regex::Regex::new(r"\[([^]]+)]").unwrap();

    re.captures_iter(raw_input)
        .map(|capture| {
            let value = capture.get(1).unwrap().as_str();
            if value == "oct" {
                Action::Oct
            } else if value == "bksp" {
                Action::Backspace
            } else if let Some((a, b)) = value.split_once("->") {
                Action::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else if let Some(n) = value.strip_prefix('*') {
                Action::Multiply(n.parse().unwrap())
            } else if let Some(n) = value.strip_prefix('/') {
                Action::Divide(n.parse().unwrap())
            } else {
                Action::Append(value.parse().unwrap())
            }
        })
        .collect()
}

fn solve_rec(
    input: &Input,
    screen: ScreenValue,
    iterations: usize,
    acc: &mut HashSet<usize>,
) -> () {
    for action in input.iter() {
        let next_screen = screen.execute(action);
        acc.insert(next_screen.number);

        if iterations > 1 {
            solve_rec(input, next_screen, iterations - 1, acc);
        }
    }
}

fn solve_part1(input: &Input) -> usize {
    let mut result = HashSet::new();
    solve_rec(input, ScreenValue::from_digit(0), 3, &mut result);
    result.iter().sum()
}

fn solve_part2(input: &Input) -> usize {
    // "flat" version to avoid stack overflow...
    let mut result = HashSet::new();
    let mut queue = VecDeque::from([ScreenValue::from_digit(0)]);
    while let Some(screen) = queue.pop_front() {
        for action in input {
            let next_screen = screen.execute(action);
            if next_screen.number <= 9999 && result.insert(next_screen.number) {
                queue.push_back(next_screen);
            }
        }
    }

    result.iter().sum()
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 05:");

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
        let input = parse_input("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let result = solve_part1(&input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn check_part2_result() {
        let input = parse_input("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let result = solve_part2(&input);
        assert_eq!(result, 35332647);
    }
}
