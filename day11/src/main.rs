use std::cmp::{max, min};

enum Condition {
    GreaterThan(i64),
    LowerThan(i64),
}

enum OperationType {
    Add(i64),
    Substract(i64),
}

struct Operation {
    op: OperationType,
    condition: Option<Condition>,
}

impl Operation {
    fn compute(&self, acc: i64) -> i64 {
        let condition = match self.condition {
            Some(Condition::GreaterThan(i)) => acc > i,
            Some(Condition::LowerThan(i)) => acc < i,
            _ => true,
        };

        if !condition {
            return acc;
        }

        match self.op {
            OperationType::Add(value) => acc + value,
            OperationType::Substract(value) => value - acc,
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct Range {
    min: i64,
    max: i64,
}

enum RangeUpdate {
    Keep,
    Remove,
    Split(Range),
}

impl Range {
    fn intersect(&self, other: Range) -> Option<Range> {
        let min_value = max(self.min, other.min);
        let max_value = min(self.max, other.max);
        match min_value <= max_value {
            true => Some(Range {
                min: min_value,
                max: max_value,
            }),
            false => None,
        }
    }

    fn merge(&mut self, other: Range) -> bool {
        if self.max < other.min && self.max + 1 != other.min {
            return false;
        }

        if other.max < self.min && other.max + 1 != self.min {
            return false;
        }

        self.min = min(self.min, other.min);
        self.max = max(self.max, other.max);
        true
    }

    fn compute_previous_ranges(&mut self, operation: &Operation) -> RangeUpdate {
        // Transform range with the "opposite operation"
        let previous_range = match operation.op {
            OperationType::Add(value) => Range {
                min: self.min - value,
                max: self.max - value,
            },
            OperationType::Substract(value) => Range {
                min: value - self.max,
                max: value - self.min,
            },
        };

        // In place
        let Some(condition) = &operation.condition else {
            self.min = previous_range.min;
            self.max = previous_range.max;
            return RangeUpdate::Keep;
        };

        // Create ranges from condition
        let (matching_condition, missing_condition) = match condition {
            Condition::GreaterThan(value) => (
                Range {
                    min: *value + 1,
                    max: i64::MAX,
                },
                Range {
                    min: i64::MIN,
                    max: *value,
                },
            ),
            Condition::LowerThan(value) => (
                Range {
                    min: i64::MIN,
                    max: *value - 1,
                },
                Range {
                    min: *value,
                    max: i64::MAX,
                },
            ),
        };

        // Intersect matching + not matching ranges
        match (
            previous_range.intersect(matching_condition),
            self.intersect(missing_condition),
        ) {
            (Some(previous_range), None) => {
                self.min = previous_range.min;
                self.max = previous_range.max;
                RangeUpdate::Keep
            }
            (None, Some(missing_range)) => {
                self.min = missing_range.min;
                self.max = missing_range.max;
                RangeUpdate::Keep
            }
            (Some(previous_range), Some(missing_range)) => {
                self.min = previous_range.min;
                self.max = previous_range.max;

                if self.merge(missing_range) {
                    RangeUpdate::Keep
                } else {
                    RangeUpdate::Split(missing_range)
                }
            }
            (None, None) => RangeUpdate::Remove,
        }
    }
}

type Input = Vec<Operation>;

fn parse_input(raw_input: &str) -> Input {
    let re_add = regex::Regex::new(r"acc = acc \+ (-?\d+)").unwrap();
    let re_substract = regex::Regex::new(r"acc = (-?\d+) - acc").unwrap();
    let re_greater_than = regex::Regex::new(r"if acc > (-?\d+)").unwrap();
    let re_lower_than = regex::Regex::new(r"if acc < (-?\d+)").unwrap();

    raw_input
        .lines()
        .map(|line| {
            let trimmed_line = line.trim();

            let mut operation = if let Some(caps) = re_add.captures(trimmed_line) {
                let value = caps[1].parse::<i64>().unwrap();
                Operation {
                    op: OperationType::Add(value),
                    condition: None,
                }
            } else {
                let Some(caps) = re_substract.captures(trimmed_line) else {
                    panic!("Invalid operation")
                };

                let value = caps[1].parse::<i64>().unwrap();
                Operation {
                    op: OperationType::Substract(value),
                    condition: None,
                }
            };

            operation.condition = if let Some(caps) = re_greater_than.captures(trimmed_line) {
                let value = caps[1].parse::<i64>().unwrap();
                Some(Condition::GreaterThan(value))
            } else if let Some(caps) = re_lower_than.captures(trimmed_line) {
                let value = caps[1].parse::<i64>().unwrap();
                Some(Condition::LowerThan(value))
            } else {
                None
            };

            operation
        })
        .collect()
}

fn solve_part1(input: &Input) -> i64 {
    let mut acc = 2026;
    for op in input {
        acc = op.compute(acc);
    }

    acc
}

fn solve_part2(input: &Input) -> i64 {
    let range = Range {
        min: 2026,
        max: 2026,
    };

    let mut ranges = vec![range];
    // let mut count = 0;
    for operation in input.iter().rev() {
        // println!("Operation {} on {}", count + 1, input.len());
        // println!("{} Ranges", ranges.len());
        //count += 1;

        // Reverse order to remove safely
        for i in (0..ranges.len()).rev() {
            // println!("Range {} / {}", ranges[i].min, ranges[i].max);
            match ranges[i].compute_previous_ranges(operation) {
                RangeUpdate::Keep => {}
                RangeUpdate::Remove => {
                    ranges.swap_remove(i);
                }
                RangeUpdate::Split(extra) => {
                    ranges.push(extra);
                }
            }
        }
    }

    // Count the number of possible values
    let mut count = 0;
    for range in &ranges {
        // println!("From {} to {}", range.min, range.max);
        count += range.max - range.min + 1;
    }

    count
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 11:");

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

    const TEST_CASE_INPUT: &str = "acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359";

    // 2385 ou 2383

    #[test]
    fn check_part1_result() {
        let input = parse_input(TEST_CASE_INPUT);
        let result = solve_part1(&input);
        assert_eq!(result, 3545);
    }

    #[test]
    fn check_part2_result() {
        let input = parse_input(TEST_CASE_INPUT);
        let result = solve_part2(&input);
        assert_eq!(result, 40);
    }
}
