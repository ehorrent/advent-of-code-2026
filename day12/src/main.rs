use shared::{Grid, Vector};
use std::collections::{HashMap, HashSet, VecDeque};

pub static LEFT: Vector = Vector { x: -1, y: 0 };
pub static RIGHT: Vector = Vector { x: 1, y: 0 };
pub static UP: Vector = Vector { x: 0, y: -1 };
pub static DOWN: Vector = Vector { x: 0, y: 1 };

pub static DIRECTIONS: [Vector; 4] = [LEFT, RIGHT, UP, DOWN];

enum Cell {
    Wall,
    Space,
}

fn compute_path_cost(grid: &Grid<Cell>, start_pos: &Vector, exit_pos: &Vector) -> Option<usize> {
    let mut visited = HashSet::new();

    let mut remaining_paths = VecDeque::new();
    remaining_paths.push_back((*start_pos, 0));
    loop {
        let Some((path_pos, score)) = remaining_paths.pop_front() else {
            break;
        };

        for move_dir in DIRECTIONS {
            let next_pos = path_pos + move_dir;
            if visited.contains(&next_pos) {
                continue;
            }

            let next_cell = grid.get(&next_pos);
            if next_pos == *exit_pos {
                return Some(score + 1);
            }

            if let Some(Cell::Space) = next_cell {
                visited.insert(next_pos);
                remaining_paths.push_back((next_pos, score + 1));
            }
        }
    }

    None
}

fn get_endpoint_location(grid: &Grid<Cell>, endpoint: Endpoint) -> Vector {
    let size = grid.size().x;
    let half_size = size / 2;
    match endpoint {
        Endpoint::Up => Vector { x: half_size, y: 0 },
        Endpoint::Down => Vector {
            x: half_size,
            y: size - 1,
        },
        Endpoint::Left => Vector { x: 0, y: half_size },
        Endpoint::Right => Vector {
            x: size - 1,
            y: half_size,
        },
    }
}

fn compute_mundane_costs(grid: &Grid<Cell>) -> HashMap<(Endpoint, Endpoint), usize> {
    let mut costs = HashMap::new();
    for (index, entry) in ENTRY_POINTS.iter().enumerate() {
        for exit in ENTRY_POINTS[index + 1..].iter() {
            let entry_location = get_endpoint_location(grid, *entry);
            let exit_location = get_endpoint_location(grid, *exit);
            if let Some(cost) = compute_path_cost(grid, &entry_location, &exit_location) {
                costs.insert((*entry, *exit), cost);
            }
        }
    }

    costs
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Endpoint {
    Up,
    Down,
    Left,
    Right,
}

const ENTRY_POINTS: [Endpoint; 4] = [
    Endpoint::Up,
    Endpoint::Down,
    Endpoint::Left,
    Endpoint::Right,
];

struct Room {
    name: char,
    recursive: Grid<char>,
    mundane: Grid<Cell>,

    costs: HashMap<(Endpoint, Endpoint), usize>,
}

impl Room {
    fn new(name: char, recursive: Grid<char>, mundane: Grid<Cell>) -> Room {
        // Compute cost for all possible paths in the mundane grind
        // (there is only 4 entry points each at the middle of row/column
        let costs = compute_mundane_costs(&mundane);

        Room {
            name,
            recursive,
            mundane,
            costs,
        }
    }
}

struct Workshop {
    rooms: HashMap<char, Room>,
}

impl Workshop {
    fn get_shortest_path(&self, start_room: char, recursive_count: usize) -> usize {
        0
    }
}

type Input = Workshop;

fn parse_input(raw_input: &str) -> Input {
    let re_name = regex::Regex::new(r#"Room "(.)":"#).unwrap();

    let normalized = raw_input.replace("\r\n", "\n");
    let input_per_region = normalized.split("\n\n\n").collect::<Vec<&str>>();

    let rooms_by_name: HashMap<char, Room> = input_per_region
        .iter()
        .map(|input| {
            let parts: Vec<&str> = input.split("\n\n").collect();
            if parts.len() != 3 {
                panic!("Missing part for region: {}", input);
            }

            // Name
            let Some(caps) = re_name.captures(parts[0].trim()) else {
                panic!("No name found for region")
            };

            let name = &caps[1].chars().next().unwrap();

            // Recursive grid
            let rec_grid_rows = parts[1]
                .lines()
                .map(|line| line.trim().chars().collect())
                .collect::<Vec<Vec<char>>>();

            // Mundane grid
            let mun_grid_rows = parts[2]
                .lines()
                .map(|line| {
                    line.trim()
                        .chars()
                        .map(|c| match c {
                            '.' => Cell::Space,
                            '#' => Cell::Wall,
                            _ => panic!("Invalid character in mundane grid input"),
                        })
                        .collect()
                })
                .collect::<Vec<Vec<Cell>>>();

            (
                *name,
                Room::new(*name, Grid::new(rec_grid_rows), Grid::new(mun_grid_rows)),
            )
        })
        .collect();

    Workshop {
        rooms: rooms_by_name,
    }
}

fn solve_part1(workshop: &Input) -> usize {
    workshop.get_shortest_path('T', 8)
}

fn solve_part2(_input: &Input) -> usize {
    0
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 12:");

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

    const TEST_CASE_INPUT: &str = "Room \"T\":

        92tt9
        2929t
        TTt2T
        ttt29
        99t9t

        ##.##
        ##..#
        ..#..
        #...#
        ##.##


        Room \"t\":

        t9tt9
        9t2tt
        t9t9t
        tt22t
        9tt29

        ##.##
        ##..#
        ..#..
        #..##
        ##.##


        Room \"9\":

        92229
        ttt9t
        t2ttt
        t9t29
        9tt9t

        ##.##
        ###.#
        ..#..
        #.###
        ##.##


        Room \"2\":

        92299
        222t2
        222t2
        9t222
        29229

        ##.##
        #..##
        ..#..
        ##..#
        ##.##";

    #[test]
    fn check_part1_0_rec_result() {
        let input = parse_input(TEST_CASE_INPUT);
        let result = solve(&input, 'T', 0);
        assert_eq!(result, 40);
    }

    #[test]
    fn check_part1_2_rec_result() {
        let input = parse_input(TEST_CASE_INPUT);
        let result = solve(&input, 'T', 8);
        assert_eq!(result, 19472200);
    }

    #[test]
    fn check_part2_result() {
        let input = parse_input(TEST_CASE_INPUT);
        let result = solve_part2(&input);
        assert_eq!(result, 0);
    }
}
