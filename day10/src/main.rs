use shared::{Grid, Vector};
use std::collections::{HashSet, VecDeque};

pub static LEFT: Vector = Vector { x: -1, y: 0 };
pub static RIGHT: Vector = Vector { x: 1, y: 0 };
pub static UP: Vector = Vector { x: 0, y: -1 };
pub static DOWN: Vector = Vector { x: 0, y: 1 };
pub static DIRECTIONS: [Vector; 4] = [LEFT, RIGHT, UP, DOWN];

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
enum Cell {
    Empty,
    Crystal,
    Shelter,
}

struct PathContext {
    robot: Vector,
    score: usize,
}

impl PathContext {
    fn new(pos: Vector) -> PathContext {
        PathContext {
            robot: pos,
            score: 0,
        }
    }

    fn add_position(&self, next_pos: &Vector) -> PathContext {
        PathContext {
            robot: *next_pos,
            score: self.score + 1,
        }
    }
}

struct BroadcastContext {
    robots: Vec<Vector>,
    score: usize,
}

impl BroadcastContext {
    fn new(robots: Vec<Vector>) -> BroadcastContext {
        BroadcastContext {
            robots: robots,
            score: 0,
        }
    }

    fn add_positions(&self, next_positions: Vec<Vector>) -> BroadcastContext {
        BroadcastContext {
            robots: next_positions,
            score: self.score + 1,
        }
    }
}

struct Region {
    robots: Vec<Vector>,
    grid: Grid<Cell>,
}

impl Region {
    fn compute_instructions(&self) -> usize {
        let mut instructions = 0;
        for robot_pos in &self.robots {
            instructions += self.compute_robot_instructions(&robot_pos);
        }

        instructions
    }

    fn compute_robot_instructions(&self, robot_pos: &Vector) -> usize {
        let mut visited = HashSet::new();

        let mut remaining_paths = VecDeque::new();
        remaining_paths.push_back(PathContext::new(*robot_pos));
        loop {
            let Some(path_context) = remaining_paths.pop_front() else {
                continue;
            };

            for move_dir in DIRECTIONS {
                let next_pos = path_context.robot + move_dir;
                if visited.contains(&next_pos) {
                    continue;
                }

                let next_cell = self.grid.get(&next_pos);
                if let Some(Cell::Shelter) = next_cell {
                    return path_context.score + 1;
                }

                if let Some(Cell::Empty) = next_cell {
                    let next_path_context = path_context.add_position(&next_pos);
                    visited.insert(next_pos);
                    remaining_paths.push_back(next_path_context);
                }
            }
        }
    }

    // My pc had hard time to solve this one :)
    fn compute_broadcast_instructions(&self) -> usize {
        let mut visited = HashSet::new();

        let mut remaining_paths = VecDeque::new();
        remaining_paths.push_back(BroadcastContext::new(self.robots.clone()));
        loop {
            let Some(path_context) = remaining_paths.pop_front() else {
                continue;
            };

            for move_dir in DIRECTIONS {
                // Compute all next positions, next cells and if we moved
                let next_state: Vec<(Vector, Cell, bool)> = path_context
                    .robots
                    .iter()
                    .map(|pos| {
                        let next_pos = *pos + move_dir;
                        match self.grid.get(&next_pos) {
                            Some(cell) if *cell != Cell::Crystal => (next_pos, *cell, true),
                            _ => (*pos, *self.grid.get(pos).unwrap(), false),
                        }
                    })
                    .collect();

                if visited.contains(&next_state) {
                    continue;
                }

                let all_blocked = next_state.iter().all(|(_, _, moved)| *moved == false);
                if all_blocked {
                    continue;
                }

                let all_on_shelters = next_state.iter().all(|(_, cell, _)| *cell == Cell::Shelter);
                if all_on_shelters {
                    return path_context.score + 1;
                }

                let next_positions = next_state.iter().map(|(pos, _, _)| *pos).collect();
                let next_path_context = path_context.add_positions(next_positions);
                visited.insert(next_state);
                remaining_paths.push_back(next_path_context);
            }
        }
    }
}

type Input = Vec<Region>;

fn parse_input(raw_input: &str) -> Input {
    let normalized = raw_input.replace("\r\n", "\n");
    let regions_input = normalized.split("\n\n").collect::<Vec<&str>>();

    regions_input
        .iter()
        .map(|region_input| {
            let mut robots_pos = vec![];
            let rows = region_input
                .lines()
                .enumerate()
                .map(|(y, line)| {
                    let row: Vec<Cell> = line
                        .trim()
                        .chars()
                        .enumerate()
                        .map(|(x, c)| match c {
                            '#' => Cell::Crystal,
                            '.' => Cell::Empty,
                            'S' => Cell::Shelter,
                            '@' => {
                                robots_pos.push(Vector {
                                    x: x as i64,
                                    y: y as i64,
                                });
                                Cell::Empty
                            }
                            _ => panic!("Invalid character in input"),
                        })
                        .collect();

                    row
                })
                .collect::<Vec<Vec<Cell>>>();

            Region {
                robots: robots_pos,
                grid: Grid::new(rows),
            }
        })
        .collect()
}

fn solve_part1(input: &Input) -> usize {
    let mut result = 1;
    for region in input {
        let instructions = region.compute_instructions();
        result *= instructions;
    }

    result
}

fn solve_part2(input: &Input) -> usize {
    let mut result = 1;
    for region in input {
        let instructions = region.compute_broadcast_instructions();
        result *= instructions;
    }

    result
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 10:");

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

    const TEST_CASES_PART_01: [TestCase; 4] = [
        TestCase {
            expected: 28,
            input: "###################
                    #@#...#@....#@....#
                    #.#.#.#.###.#.#####
                    #...#.#.#.#.#.#...#
                    #.#####.#.#.#.#.#.#
                    #....S#...#S#...#S#
                    ###################",
        },
        TestCase {
            expected: 36,
            input: "#########################
                    #@..#.#@....#@..#.#@....#
                    #.###.#.#####.#.#.#####.#
                    #.....#.#...#.#.#.#.#...#
                    #####.#.#.###.###.#.#.###
                    #....S#....S#....S#....S#
                    #########################",
        },
        TestCase {
            expected: 48,
            input: "#########################
                    #@..#...#@....#.#@......#
                    #.#.#.#.#.#####.#.#.#####
                    #.#...#.#.#.....#.#.....#
                    #.#######.#.###.#.#####.#
                    #...#...#.#...#.#.#...#.#
                    #.#.#.###.###.#.#.###.#.#
                    #.#....S#.....#S#...#..S#
                    #########################",
        },
        TestCase {
            expected: 48384,
            input: "###################
                    #@#...#@....#@....#
                    #.#.#.#.###.#.#####
                    #...#.#.#.#.#.#...#
                    #.#####.#.#.#.#.#.#
                    #....S#...#S#...#S#
                    ###################

                    #########################
                    #@..#.#@....#@..#.#@....#
                    #.###.#.#####.#.#.#####.#
                    #.....#.#...#.#.#.#.#...#
                    #####.#.#.###.###.#.#.###
                    #....S#....S#....S#....S#
                    #########################

                    #########################
                    #@..#...#@....#.#@......#
                    #.#.#.#.#.#####.#.#.#####
                    #.#...#.#.#.....#.#.....#
                    #.#######.#.###.#.#####.#
                    #...#...#.#...#.#.#...#.#
                    #.#.#.###.###.#.#.###.#.#
                    #.#....S#.....#S#...#..S#
                    #########################",
        },
    ];

    #[test]
    fn check_part1_result() {
        for test_case in TEST_CASES_PART_01 {
            let input = parse_input(test_case.input);
            let result = solve_part1(&input);
            assert_eq!(result, test_case.expected);
        }
    }

    const TEST_CASES_PART_02: [TestCase; 4] = [
        TestCase {
            expected: 21,
            input: "###################
                    #@#...#@....#@....#
                    #.#.#.#.###.#.#####
                    #...#.#.#.#.#.#...#
                    #.#####.#.#.#.#.#.#
                    #....S#...#S#...#S#
                    ###################",
        },
        TestCase {
            expected: 16,
            input: "#########################
                    #@..#.#@....#@..#.#@....#
                    #.###.#.#####.#.#.#####.#
                    #.....#.#...#.#.#.#.#...#
                    #####.#.#.###.###.#.#.###
                    #....S#....S#....S#....S#
                    #########################",
        },
        TestCase {
            expected: 34,
            input: "#########################
                    #@..#...#@....#.#@......#
                    #.#.#.#.#.#####.#.#.#####
                    #.#...#.#.#.....#.#.....#
                    #.#######.#.###.#.#####.#
                    #...#...#.#...#.#.#...#.#
                    #.#.#.###.###.#.#.###.#.#
                    #.#....S#.....#S#...#..S#
                    #########################",
        },
        TestCase {
            expected: 11424,
            input: "###################
                    #@#...#@....#@....#
                    #.#.#.#.###.#.#####
                    #...#.#.#.#.#.#...#
                    #.#####.#.#.#.#.#.#
                    #....S#...#S#...#S#
                    ###################

                    #########################
                    #@..#.#@....#@..#.#@....#
                    #.###.#.#####.#.#.#####.#
                    #.....#.#...#.#.#.#.#...#
                    #####.#.#.###.###.#.#.###
                    #....S#....S#....S#....S#
                    #########################

                    #########################
                    #@..#...#@....#.#@......#
                    #.#.#.#.#.#####.#.#.#####
                    #.#...#.#.#.....#.#.....#
                    #.#######.#.###.#.#####.#
                    #...#...#.#...#.#.#...#.#
                    #.#.#.###.###.#.#.###.#.#
                    #.#....S#.....#S#...#..S#
                    #########################",
        },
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
