use shared::{Grid, Vector};
use std::collections::{HashMap, HashSet};

type Input = Grid<Cell>;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum Cell {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerF,
    Corner7,
    CornerL,
    CornerJ,
}

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

impl Cell {
    fn get_cost(&self, pos: Vector) -> usize {
        let factor = 1 + pos.y as usize + (pos.x as usize) * 1000;
        factor
            * match *self {
                Cell::Vertical => 2,
                Cell::Horizontal => 3,
                Cell::CornerF => 5,
                Cell::Corner7 => 7,
                Cell::CornerL => 11,
                Cell::CornerJ => 13,
                _ => 0,
            }
    }

    fn can_connect_with(&self, dir: Direction) -> bool {
        match self {
            Cell::Damaged => true,
            Cell::Vertical => match dir {
                Direction::Up | Direction::Down => true,
                _ => false,
            },
            Cell::Horizontal => match dir {
                Direction::Left | Direction::Right => true,
                _ => false,
            },
            Cell::CornerF => match dir {
                Direction::Down | Direction::Right => true,
                _ => false,
            },
            Cell::Corner7 => match dir {
                Direction::Down | Direction::Left => true,
                _ => false,
            },
            Cell::CornerL => match dir {
                Direction::Up | Direction::Right => true,
                _ => false,
            },
            Cell::CornerJ => match dir {
                Direction::Up | Direction::Left => true,
                _ => false,
            },
            _ => false,
        }
    }
}

fn parse_input(raw_input: &str) -> Input {
    let rows = raw_input
        .lines()
        .enumerate()
        .map(|(_, line)| {
            let row: Vec<Cell> = line
                .trim()
                .chars()
                .map(|c| match c {
                    '#' => Cell::Obstruction,
                    '.' => Cell::Damaged,
                    '|' => Cell::Vertical,
                    '-' => Cell::Horizontal,
                    'F' => Cell::CornerF,
                    '7' => Cell::Corner7,
                    'L' => Cell::CornerL,
                    'J' => Cell::CornerJ,
                    _ => panic!("Invalid character in input"),
                })
                .collect();

            row
        })
        .collect::<Vec<Vec<Cell>>>();

    Grid::new(rows)
}

fn check_connection(
    dir: Direction,
    cell_pos: &Vector,
    grid: &Input,
    remaining_connections: &mut HashSet<Cell>,
) {
    let (next_pos, connections) = match dir {
        Direction::Up => {
            let next_pos = *cell_pos + Vector { x: 0, y: -1 };
            let connections = [Cell::Vertical, Cell::CornerL, Cell::CornerJ];
            (next_pos, connections)
        }
        Direction::Down => {
            let next_pos = *cell_pos + Vector { x: 0, y: 1 };
            let connections = [Cell::Vertical, Cell::CornerF, Cell::Corner7];
            (next_pos, connections)
        }
        Direction::Left => {
            let next_pos = *cell_pos + Vector { x: -1, y: 0 };
            let connections = [Cell::Horizontal, Cell::Corner7, Cell::CornerJ];
            (next_pos, connections)
        }
        Direction::Right => {
            let next_pos = *cell_pos + Vector { x: 1, y: 0 };
            let connections = [Cell::Horizontal, Cell::CornerF, Cell::CornerL];
            (next_pos, connections)
        }
    };

    let connections = HashSet::from_iter(connections);
    let can_connect = match grid.get(&next_pos) {
        Some(cell) => {
            let can_connect = cell.can_connect_with(dir.opposite());
            if can_connect && *cell != Cell::Damaged {
                // Required connection -> intersection
                *remaining_connections = remaining_connections
                    .intersection(&connections)
                    .into_iter()
                    .cloned()
                    .collect();
            }

            can_connect
        }
        _ => false,
    };

    if !can_connect {
        *remaining_connections = remaining_connections
            .difference(&connections)
            .cloned()
            .collect();
    }
}

fn find_unique_connection(pos: &Vector, grid: &Input) -> Option<Cell> {
    let mut remaining: HashSet<Cell> = HashSet::from_iter(vec![
        Cell::Vertical,
        Cell::Horizontal,
        Cell::CornerF,
        Cell::Corner7,
        Cell::CornerL,
        Cell::CornerJ,
    ]);

    check_connection(Direction::Up, pos, &grid, &mut remaining);
    check_connection(Direction::Down, pos, &grid, &mut remaining);
    check_connection(Direction::Left, pos, &grid, &mut remaining);
    check_connection(Direction::Right, pos, &grid, &mut remaining);

    match remaining.iter().next() {
        Some(cell) if remaining.len() == 1 => Some(*cell),
        _ => None,
    }
}

fn compute_cost(grid: &Grid<Cell>) -> usize {
    let grid_size = grid.size();
    let mut cost = 0;
    for x in 0..grid_size.x {
        for y in 0..grid_size.y {
            let cell_pos = Vector { x, y };
            cost += match grid.get(&cell_pos) {
                Some(cell) => cell.get_cost(cell_pos),
                _ => 0,
            }
        }
    }

    cost
}

fn get_all_possible_connections(pos: &Vector, grid: &Input) -> HashSet<Cell> {
    let mut remaining: HashSet<Cell> = HashSet::from_iter(vec![
        Cell::Vertical,
        Cell::Horizontal,
        Cell::CornerF,
        Cell::Corner7,
        Cell::CornerL,
        Cell::CornerJ,
    ]);

    check_connection(Direction::Up, pos, &grid, &mut remaining);
    check_connection(Direction::Down, pos, &grid, &mut remaining);
    check_connection(Direction::Left, pos, &grid, &mut remaining);
    check_connection(Direction::Right, pos, &grid, &mut remaining);

    remaining
}

fn solve_part1(input: &Input) -> usize {
    let mut grid = input.clone();
    let grid_size = input.size();
    let mut change_count = 0;
    loop {
        let last_change_count = change_count;
        for x in 0..grid_size.x {
            for y in 0..grid_size.y {
                let cell_pos = Vector { x, y };

                if let Some(Cell::Damaged) = grid.get(&cell_pos) {
                    if let Some(trace) = find_unique_connection(&cell_pos, &grid) {
                        let cell = grid.get_mut(&cell_pos).unwrap();
                        *cell = trace;
                        change_count += 1;
                    }
                }
            }
        }

        // No more solutions
        if last_change_count == change_count {
            break;
        }
    }

    compute_cost(&grid)
}

type CellSet = Vec<Cell>;

fn get_set(pos: &Vector, grid: &Grid<Cell>) -> CellSet {
    let set = get_all_possible_connections(pos, grid);
    if set.len() <= 1 {
        panic!("This cell should have a set of of potential values");
    }

    set.iter().cloned().collect()
}

fn get_all_damaged_cell_sets(grid: &Grid<Cell>) -> HashMap<Vector, CellSet> {
    let mut cell_sets: HashMap<Vector, CellSet> = HashMap::new();
    let grid_size = grid.size();
    for x in 0..grid_size.x {
        for y in 0..grid_size.y {
            let cell_pos = Vector { x, y };
            if let Some(cell) = grid.get(&cell_pos)
                && *cell == Cell::Damaged
            {
                let cell_set = get_set(&cell_pos, &grid);
                cell_sets.insert(cell_pos, cell_set);
            }
        }
    }

    cell_sets
}

fn solve_part2(input: &Input) -> usize {
    let mut grid = input.clone();
    let grid_size = input.size();

    // Step 1 - find all unique connections
    let mut grid = input.clone();
    let grid_size = input.size();
    let mut change_count = 0;
    loop {
        let last_change_count = change_count;
        for x in 0..grid_size.x {
            for y in 0..grid_size.y {
                let cell_pos = Vector { x, y };
                if let Some(Cell::Damaged) = grid.get(&cell_pos) {
                    if let Some(trace) = find_unique_connection(&cell_pos, &grid) {
                        let cell = grid.get_mut(&cell_pos).unwrap();
                        *cell = trace;
                        change_count += 1;
                    }
                }
            }
        }

        // No more solutions
        if last_change_count == change_count {
            break;
        }
    }

    // Step 2 - create "sets" on positions which are still damaged
    let mut change_count = 0;
    loop {
        let last_change_count = change_count;
        let mut all_sets = get_all_damaged_cell_sets(&grid);

        // Group sets by "positions"
        for (pos, cell_set) in &all_sets {}

        // No more damaged cells to resolve
        if all_sets.is_empty() {
            break;
        }
    }

    compute_cost(&grid)
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 09:");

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

    const TEST_CASES_PART_01: [TestCase; 3] = [
        TestCase {
            expected: 290521,
            input: "...#..
             ......
             F...F.
             L..7..
             ......
             ...#..",
        },
        TestCase {
            expected: 50104,
            input: "F-7
                 |#|
                 L-J",
        },
        TestCase {
            expected: 1853455,
            input: "..........
                 .|.F..|...
                 ..|....-..
                 ...L.F-..J
                 L...#...-.
                 .....-...|
                 ..7#L..|..
                 |.........
                 ..||..-.-.
                 ..........",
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

    const TEST_CASES_PART_02: [TestCase; 2] = [
        TestCase {
            expected: 662985,
            input: "...#..
             ......
             F...F.
             L..7..
             ......
             ...#..",
        },
        TestCase {
            expected: 2663193,
            input: "..........
                 .|.F..|...
                 ..|....-..
                 ...L.F-..J
                 L...#...-.
                 .....-...|
                 ..7#L..|..
                 |.........
                 ..||..-.-.
                 ..........",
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
