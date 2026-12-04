use std::collections::HashSet;

struct BarCode<'a> {
    raw: &'a str,
    colors: HashSet<char>,
}

type Input<'a> = Vec<BarCode<'a>>;

fn modulo(value: usize, n: usize) -> usize {
    (value % n + n) % n
}

fn get_colors(barcode: &str) -> HashSet<char> {
    barcode.chars().filter(|c| *c != '?').collect()
}

fn parse_input(raw_input: &str) -> Input<'_> {
    raw_input
        .lines()
        .map(|line| {
            let cleaned_line = line.trim();
            let colors = get_colors(cleaned_line);
            BarCode {
                raw: cleaned_line,
                colors,
            }
        })
        .collect()
}

fn get_barcode_cost(barcode: &BarCode) -> usize {
    if barcode.colors.len() <= 1 {
        return 1;
    }

    let min_len = barcode.colors.len();
    let max_len = barcode.raw.len();
    for bar_code_len in min_len..max_len {
        let mut is_matching = true;
        for (index, color) in barcode.raw.chars().enumerate() {
            if color == '?' {
                continue;
            }

            let mut next_index = modulo(index, bar_code_len);
            loop {
                if let Some(color_at_pos) = barcode.raw.chars().nth(next_index) {
                    if color_at_pos != color && color_at_pos != '?' {
                        is_matching = false;
                        break;
                    }
                } else {
                    // End of the barcode
                    break;
                }

                next_index += bar_code_len;
            }

            if !is_matching {
                break;
            }
        }

        if (is_matching) {
            return bar_code_len;
        }
    }

    // Worst case, length of the sequence
    max_len
}

fn solve_part1(input: &Input) -> usize {
    let mut result = 0;
    for barcode in input {
        let cost = get_barcode_cost(barcode);
        result += cost;
    }

    result
}

fn solve_part2(input: &Input) -> usize {
    let mut merged_barcodes = String::new();
    for barcode in input {
        merged_barcodes.push_str(barcode.raw);
    }

    let colors = get_colors(&merged_barcodes);
    let barcode = BarCode {
        raw: &merged_barcodes,
        colors,
    };

    get_barcode_cost(&barcode)
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 04:");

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
    use shared::TestCase;

    const TEST_CASES_PART_01: TestCase = TestCase {
        expected: 16,
        input: "rgbrgbrgbr
                ?rv
                o??v???y
                ??bg?v??
                ??b?????
                ???",
    };

    #[test]
    fn check_part1_result() {
        let input = parse_input(TEST_CASES_PART_01.input);
        let result = solve_part1(&input);
        assert_eq!(result, TEST_CASES_PART_01.expected);
    }

    const TEST_CASES_PART_02: TestCase = TestCase {
        expected: 16,
        input: "rro??
                ?g
                ?g???
                ??r?????
                ??g?
                ??
                yy?v?o
                ???v
                b?g??
                ?y??v?or
                ????r?o
                ??
                ?????
                ?r??v?r",
    };

    #[test]
    fn check_part2_result() {
        let input = parse_input(TEST_CASES_PART_02.input);
        let result = solve_part2(&input);
        assert_eq!(result, TEST_CASES_PART_02.expected);
    }
}
