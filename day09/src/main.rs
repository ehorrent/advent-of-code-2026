use shared::{Grid, Vector};
use std::collections::{HashSet, VecDeque};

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

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

static DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn as_vector(&self) -> Vector {
        match self {
            Direction::Up => Vector::UP,
            Direction::Down => Vector::DOWN,
            Direction::Left => Vector::LEFT,
            Direction::Right => Vector::RIGHT,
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

type Input = Grid<Cell>;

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
    grid: &Grid<Cell>,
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

fn get_all_possible_shapes(pos: &Vector, grid: &Grid<Cell>) -> HashSet<Cell> {
    let mut shapes: HashSet<Cell> = HashSet::from_iter(vec![
        Cell::Vertical,
        Cell::Horizontal,
        Cell::CornerF,
        Cell::Corner7,
        Cell::CornerL,
        Cell::CornerJ,
    ]);

    check_connection(Direction::Up, pos, &grid, &mut shapes);
    check_connection(Direction::Down, pos, &grid, &mut shapes);
    check_connection(Direction::Left, pos, &grid, &mut shapes);
    check_connection(Direction::Right, pos, &grid, &mut shapes);

    shapes
}

fn find_unique_shape(pos: &Vector, grid: &Grid<Cell>) -> Option<Cell> {
    let shapes = get_all_possible_shapes(pos, grid);
    match shapes.iter().next() {
        Some(cell) if shapes.len() == 1 => Some(*cell),
        _ => None,
    }
}

fn compute_cost(grid: &Grid<Cell>) -> usize {
    display_grid(&grid);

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

fn resolve_shapes(input_grid: &Grid<Cell>) -> Grid<Cell> {
    let mut grid = input_grid.clone();
    let grid_size = input_grid.size();
    let mut change_count = 0;
    loop {
        let last_change_count = change_count;
        for x in 0..grid_size.x {
            for y in 0..grid_size.y {
                let cell_pos = Vector { x, y };

                if let Some(Cell::Damaged) = grid.get(&cell_pos) {
                    if let Some(shape) = find_unique_shape(&cell_pos, &grid) {
                        let cell = grid.get_mut(&cell_pos).unwrap();
                        *cell = shape;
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

    grid
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct CellSet {
    shapes: Vec<Cell>,
    pos: Vector,
}

fn count_cells(grid: &Grid<Cell>, cell_type: Cell) -> usize {
    grid.rows
        .iter()
        .flat_map(|row| row)
        .filter(|cell| **cell == cell_type)
        .count()
}

fn display_grid(grid: &Grid<Cell>) {
    let grid_size = grid.size();
    for y in 0..grid_size.y {
        for x in 0..grid_size.x {
            let cell_pos = Vector { x, y };
            match grid.get(&cell_pos) {
                Some(Cell::Obstruction) => print!("#"),
                Some(Cell::Damaged) => print!("."),
                Some(Cell::Vertical) => print!("|"),
                Some(Cell::Horizontal) => print!("-"),
                Some(Cell::CornerF) => print!("F"),
                Some(Cell::Corner7) => print!("7"),
                Some(Cell::CornerL) => print!("L"),
                Some(Cell::CornerJ) => print!("J"),
                None => print!("!"),
            }
        }

        println!();
    }

    println!();
}

/// Get all cells connected to this position
fn get_connected_cells(pos: Vector, grid: &Grid<Cell>) -> Vec<Vector> {
    let Some(cell) = grid.get(&pos) else {
        return vec![];
    };

    if *cell == Cell::Damaged || *cell == Cell::Obstruction {
        return vec![];
    }

    DIRECTIONS
        .iter()
        .filter_map(|direction| {
            let move_dir = direction.as_vector();
            if !cell.can_connect_with(*direction) {
                return None;
            }

            let next_cell_pos = pos + move_dir;
            let next_cell = grid.get(&next_cell_pos)?;
            if *cell == Cell::Damaged || *cell == Cell::Obstruction {
                return None;
            }

            if next_cell.can_connect_with(direction.opposite()) {
                Some(next_cell_pos)
            } else {
                None
            }
        })
        .collect()
}

fn is_closed_loop(grid: &Grid<Cell>, expected_loop_count: usize, start_pos: Vector) -> bool {
    let mut visited = HashSet::new();
    let mut remaining_cells = vec![start_pos];
    while let Some(pos) = remaining_cells.pop() {
        if visited.insert(pos) {
            remaining_cells.extend(get_connected_cells(pos, grid));
        }
    }

    visited.len() == expected_loop_count
}

// Find the shape with the less possible shape candidates
fn find_next_candidate_cell(grid: &Grid<Cell>) -> Option<CellSet> {
    let grid_size = grid.size();
    for x in 0..grid_size.x {
        for y in 0..grid_size.y {
            let pos = Vector { x, y };
            if let Some(Cell::Damaged) = grid.get(&pos) {
                let shapes = get_all_possible_shapes(&pos, grid);

                // Not possible to solve the current grid
                if shapes.is_empty() {
                    return None;
                }

                // Select the first shape with less than 2 candidates
                if shapes.len() <= 2 {
                    return Some(CellSet {
                        shapes: shapes.into_iter().collect(),
                        pos,
                    });
                }
            }
        }
    }

    None
}

/// Propagate changes around
fn propagate_shapes(grid: &mut Grid<Cell>, seeds: Vec<Vector>) -> Option<Vec<Vector>> {
    let mut queue = VecDeque::new();
    for pos in seeds {
        if let Some(cell) = grid.get(&pos)
            && *cell == Cell::Damaged
        {
            queue.push_back(pos);
        }
    }

    let mut updated = vec![];
    while let Some(pos) = queue.pop_front() {
        let cell = grid.get(&pos)?;
        if *cell != Cell::Damaged {
            continue;
        }

        let shapes = get_all_possible_shapes(&pos, grid);
        if shapes.is_empty() {
            return None;
        }

        if 1 != shapes.len() {
            continue;
        }

        // Update the grid
        *grid.get_mut(&pos).unwrap() = *shapes.iter().next().unwrap();
        updated.push(pos);

        // Propagate around this position
        for direction in &DIRECTIONS {
            let neighbor = pos + direction.as_vector();

            if queue.contains(&neighbor) {
                continue;
            }

            if let Some(cell) = grid.get(&neighbor)
                && *cell == Cell::Damaged
            {
                queue.push_back(neighbor);
            }
        }
    }

    Some(updated)
}

fn has_short_closed_loop(start: Vector, grid: &Grid<Cell>, expected_loop_count: usize) -> bool {
    let mut visited = HashSet::new();
    let mut remaining = VecDeque::new();
    remaining.push_back(start);

    while let Some(pos) = remaining.pop_front() {
        if visited.insert(pos) {
            remaining.extend(get_connected_cells(pos, grid));
        }
    }

    let is_closed = visited
        .iter()
        .all(|&pos| get_connected_cells(pos, grid).len() == 2);

    is_closed && visited.len() < expected_loop_count
}

fn solve_rec(grid: Grid<Cell>, expected_loop_count: usize, last_pos: Vector) -> Option<Grid<Cell>> {
    if 0 == count_cells(&grid, Cell::Damaged) {
        return is_closed_loop(&grid, expected_loop_count, last_pos).then_some(grid);
    }

    let candidate = find_next_candidate_cell(&grid)?;
    if candidate.shapes.is_empty() {
        return None;
    }

    let pos = candidate.pos;
    for shape in &candidate.shapes {
        // Update cell and create a new grid
        let mut next_grid = grid.clone();
        let cell = next_grid.get_mut(&pos).unwrap();
        *cell = *shape;

        let neighbors: Vec<Vector> = DIRECTIONS
            .iter()
            .map(|direction| pos + direction.as_vector())
            .collect();

        // Exclude if we are unable to update some cells
        let Some(updated) = propagate_shapes(&mut next_grid, neighbors) else {
            continue;
        };

        // Exclude loop which are too short
        let has_too_short_loop = updated.into_iter().any(|updated_pos| {
            has_short_closed_loop(updated_pos, &next_grid, expected_loop_count)
        });

        if has_too_short_loop {
            continue;
        }

        if let Some(complete_grid) = solve_rec(next_grid, expected_loop_count, pos) {
            return Some(complete_grid);
        }
    }

    None
}

fn solve_part1(input: &Input) -> usize {
    let grid = resolve_shapes(input);
    compute_cost(&grid)
}

fn solve_part2(input: &Input) -> usize {
    // Count the number of expected cells in the closed loop
    let grid_size = input.size().x as usize;
    let loop_count = grid_size * grid_size - count_cells(&input, Cell::Obstruction);

    let grid = resolve_shapes(input);
    let grid = solve_rec(grid, loop_count, Vector::ZERO).expect("No solution found");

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
