use std::collections::HashMap;

type Path = Vec<Color>;

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Count = 6,
}

impl Color {
    fn from_char(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid color value: {}", value),
        }
    }

    fn get_previous_color(&self) -> Color {
        match self {
            Color::Red => Color::Violet,
            Color::Orange => Color::Red,
            Color::Yellow => Color::Orange,
            Color::Green => Color::Yellow,
            Color::Blue => Color::Green,
            Color::Violet => Color::Blue,
            _ => panic!("Invalid color value: {:?}", self),
        }
    }

    fn distance_to(&self, other: &Color) -> usize {
        let self_value = *self as usize;
        let other_value = *other as usize;
        if other_value > self_value {
            other_value - self_value
        } else {
            Self::Count as usize + other_value - self_value
        }
    }
}

fn parse_input(raw_input: &str) -> Path {
    raw_input.chars().map(Color::from_char).collect()
}

fn solve_part1(input: &Path) -> usize {
    let mut dist: usize = 0;
    let mut current_color = Color::Red;
    for next_color in input.iter() {
        dist += current_color.distance_to(next_color);
        current_color = *next_color;
    }

    dist
}

fn get_next_furthest_color(
    mut current_color: Color,
    remaining_colors: &mut HashMap<Color, i32>,
) -> Option<Color> {
    for _ in 0..Color::Count as usize {
        if let Some(count) = remaining_colors.get_mut(&current_color) {
            if *count > 0 {
                *count -= 1;

                if *count == 0 {
                    remaining_colors.remove(&current_color);
                }

                return Some(current_color);
            }
        }

        current_color = current_color.get_previous_color()
    }

    None
}

fn solve_part2(input: &Path) -> usize {
    let mut remaining_colors: HashMap<Color, i32> = HashMap::new();
    for color in input {
        remaining_colors
            .entry(*color)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut current_color = Color::Red;
    let mut dist: usize = 0;
    loop {
        if let Some(next_color) = get_next_furthest_color(current_color, &mut remaining_colors) {
            dist += current_color.distance_to(&next_color);
            current_color = next_color;
        } else {
            break;
        }
    }

    dist
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 02:");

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
        let test_cases = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];
        for (input_str, expected) in test_cases {
            let input = parse_input(input_str);
            let result = solve_part1(&input);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn check_part2_result() {
        let test_cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (input_str, expected) in test_cases {
            let input = parse_input(input_str);
            let result = solve_part2(&input);
            assert_eq!(result, expected);
        }
    }
}
