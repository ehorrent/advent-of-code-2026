use std::cmp::max;
use shared::{Grid, Vector};

#[derive(Copy, Clone, PartialEq)]
enum Cell {
    Empty,
    Tree,
}

fn parse_input(raw_input: &str) -> Grid<Cell> {
    let rows = raw_input
        .lines()
        .enumerate()
        .map(|(_, line)| {
            let row: Vec<Cell> = line
                .trim()
                .chars()
                .map(|c| match c {
                    '.' | 'S' => Cell::Empty,
                    '#' => Cell::Tree,
                    _ => panic!("Invalid character in input"),
                })
                .collect();

            row
        })
        .collect::<Vec<Vec<Cell>>>();

    Grid::new(rows)
}

fn contains_trees(map: &Grid<Cell>, corners: &[Vector; 3]) -> bool {
    corners.iter().all(|corner| {
        match map.get(&corner) {
            Some(Cell::Tree) => true,
            _ => false,
        }
    })
}

fn solve_part1(map: &Grid<Cell>) -> usize {
    let mut square_count: usize = 0;
    let size = map.size().x;
    for x in 0..size - 1 {
        for y in 0..size - 1 {
            let pos = Vector { x, y };
            if let Some(Cell::Tree) = map.get(&pos) {
                let square_size_max = max(size - pos.x, size - pos.y);
                for square_size in 1..square_size_max {
                    let corners = [
                        Vector { x: pos.x + square_size, y: pos.y },
                        Vector { x: pos.x + square_size, y: pos.y + square_size },
                        Vector { x: pos.x, y: pos.y + square_size },
                    ];

                    if contains_trees(map, &corners) {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

fn solve_part2(map: &Grid<Cell>) -> usize {
    let mut square_count: usize = 0;
    let size = map.size().x;
    for x in 0..size - 1 {
        for y in 0..size - 1
        {
            let pos = Vector { x, y };
            if let Some(Cell::Tree) = map.get(&pos) {
                for delta_x in 1..size - x {
                    for delta_y in 0..size - y {
                        let corner_01 = pos + Vector { x: delta_x, y: delta_y };
                        let corner_02 = corner_01 + Vector { x: -delta_y, y: delta_x };
                        let corner_03 = corner_02 + Vector { x: -delta_x, y: -delta_y };
                        if contains_trees(map, &[corner_01, corner_02, corner_03]) {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }

    square_count
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 03:");

    // Part 1
    let result = solve_part1(&input);
    println!("  Part 1 - Final code: {}", result);

    // Part 2
    let result = solve_part2(&input);
    println!("  Part 2 - Final code: {}", result);
}

#[cfg(test)]
mod tests {
    use shared::TestCase;
    use super::*;

    const TEST_CASES_PART_01: [TestCase; 10] = [
        TestCase {
            expected: 1,
            input:
            "#...#
             .....
             .....
             .....
             #...#",
        },
        TestCase {
            expected: 1,
            input:
            ".#..#
             .....
             .....
             .#..#
             .....",
        },
        TestCase {
            expected: 1,
            input:
            ".....
             .....
             .##..
             .##..
             .....",
        },
        TestCase {
            expected: 1,
            input:
            "#.###
             .##.#
             ##.##
             .#.#.
             .##.#",
        },
        TestCase {
            expected: 2,
            input:
            "#..#
             .##.
             .##.
             #..#",
        },
        TestCase {
            expected: 2,
            input:
            "#...#
             .....
             ..#.#
             .....
             #.#.#",
        },
        TestCase {
            expected: 2,
            input:
            "#...#..
             .......
             ..#...#
             .......
             #...#..
             .......
             ..#...#",
        },
        TestCase {
            expected: 2,
            input:
            ".##..
             .##.#
             .....
             #.##.
             ..##.",
        },
        TestCase {
            expected: 5,
            input:
            "#.#.#
             .....
             #.#.#
             .....
             #.#.#",
        },
        TestCase {
            expected: 30,
            input:
            "#####
             #####
             #####
             #####
             #####",
        }];

    #[test]
    fn check_part1_result() {
        for test_case in TEST_CASES_PART_01 {
            let input = parse_input(test_case.input);
            let result = solve_part1(&input);
            assert_eq!(result, test_case.expected);
        }
    }

    const TEST_CASES_PART_02: [TestCase; 8] = [
        TestCase {
            expected: 1,
            input:
            "#...#
             .....
             .....
             .....
             #...#",
        },
        TestCase {
            expected: 1,
            input:
            ".#...
             ....#
             .....
             #....
             ...#.",
        },
        TestCase {
            expected: 1,
            input:
            "..#..
             .....
             #...#
             .....
             ..#..",
        },
        TestCase {
            expected: 1,
            input:
            "....#..
             .......
             #......
             .......
             ......#
             .......
             ..#....",
        },
        TestCase {
            expected: 6,
            input:
            "#..#..#
             .......
             .......
             #..#..#
             .......
             .......
             #..#..#",
        },
        TestCase {
            expected: 6,
            input:
            "..#....
             ....#..
             .#....#
             ...#...
             #....#.
             ..#....
             ....#..",
        },
        TestCase {
            expected: 5,
            input:
            "#.###
             .##.#
             ##.##
             .#.#.
             .##.#",
        },
        TestCase {
            expected: 196,
            input:
            "#######
             #######
             #######
             #######
             #######
             #######
             #######",
        }
    ];
    
    #[test]
    fn check_part2_result() {
        for test_case in TEST_CASES_PART_02 {
            let input = parse_input(test_case.input);
            let result = solve_part2(&input);
            assert_eq!(result, test_case.expected);
        }
    }
}
