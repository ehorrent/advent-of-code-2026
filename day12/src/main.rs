use petgraph::algo::dijkstra;
use petgraph::graph::{NodeIndex, UnGraph};
use petgraph::visit::NodeRef;
use petgraph::{Graph, Undirected};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Endpoint {
    Up,
    Down,
    Left,
    Right,
}

const ENDPOINTS: [Endpoint; 4] = [
    Endpoint::Left,
    Endpoint::Right,
    Endpoint::Up,
    Endpoint::Down,
];

impl Endpoint {
    // Double initial cell pos to get integer values for all endpoints...
    fn get_graph_location(&self, cell_pos: &Vector) -> Vector {
        match &self {
            Endpoint::Up => Vector {
                x: 2 * cell_pos.x,
                y: 2 * cell_pos.y - 1,
            },
            Endpoint::Down => Vector {
                x: 2 * cell_pos.x,
                y: 2 * cell_pos.y + 1,
            },
            Endpoint::Left => Vector {
                x: 2 * cell_pos.x - 1,
                y: 2 * cell_pos.y,
            },
            Endpoint::Right => Vector {
                x: 2 * cell_pos.x + 1,
                y: 2 * cell_pos.y,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct EndpointLink {
    endpoints: [Endpoint; 2],
    cost: usize,
}

struct Room {
    name: char,
    recursive: Grid<char>,
    mundane_links: Vec<EndpointLink>,
}

impl Room {
    fn new(name: char, recursive: Grid<char>, mundane: Grid<Cell>) -> Room {
        let mundane_links = Self::compute_mundane_links(&mundane);

        Room {
            name,
            recursive,
            mundane_links,
        }
    }

    fn get_mundane_position(grid: &Grid<Cell>, endpoint: Endpoint) -> Vector {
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

    /// Compute links for all possible paths in the mundane grind
    /// (there is only 4 entry points each at the middle of row/column)
    fn compute_mundane_links(grid: &Grid<Cell>) -> Vec<EndpointLink> {
        let mut costs = vec![];
        for (index, entry_endpoint) in ENDPOINTS.iter().enumerate() {
            for exit_endpoint in ENDPOINTS[index + 1..].iter() {
                let entry_pos = Self::get_mundane_position(grid, *entry_endpoint);
                let exit_pos = Self::get_mundane_position(grid, *exit_endpoint);
                if let Some(cost) = Self::compute_mundane_path_cost(grid, &entry_pos, &exit_pos) {
                    costs.push(EndpointLink {
                        endpoints: [*entry_endpoint, *exit_endpoint],
                        cost: cost + 1,
                    })
                }
            }
        }

        costs
    }

    fn compute_mundane_path_cost(
        grid: &Grid<Cell>,
        start_pos: &Vector,
        exit_pos: &Vector,
    ) -> Option<usize> {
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

    fn get_rec_graph_node(
        &self,
        endpoint: Endpoint,
        nodes: &HashMap<Vector, NodeIndex>,
    ) -> NodeIndex {
        let size = self.recursive.size();
        let half_size = size.x / 2;

        let cell_pos = match endpoint {
            Endpoint::Up => Vector { x: half_size, y: 0 },
            Endpoint::Down => Vector {
                x: half_size,
                y: size.y - 1,
            },
            Endpoint::Left => Vector { x: 0, y: half_size },
            Endpoint::Right => Vector {
                x: size.x - 1,
                y: half_size,
            },
        };

        let pos = endpoint.get_graph_location(&cell_pos);
        *nodes.get(&pos).unwrap()
    }
}

struct Workshop {
    rooms: Vec<Room>,
}

impl Workshop {
    fn get_shortest_path(&self, recursive_count: usize) -> usize {
        // Level 0 - mundane mode
        // Store all possible links per room
        let mut links_per_room: HashMap<char, Vec<EndpointLink>> = HashMap::new();
        for room in &self.rooms {
            links_per_room.insert(room.name, room.mundane_links.clone());
        }

        // Perform recursions in reverse order (level 0 last recursion -> level 1 previous recursion .. -> first recursion)
        // Compute links for each room and use it for the "parent" n+1 recursion
        for _ in 0..recursive_count {
            // For each recursive iteration, it seems valid endpoints are always located at the middle of the edges
            // We try to compute the 4 possible links for each room at this recursion level
            let mut new_links_per_room = HashMap::new();
            for room in &self.rooms {
                let links = self.compute_rec_links(&room, &links_per_room);
                new_links_per_room.insert(room.name, links);
            }

            links_per_room = new_links_per_room;
        }

        // Compute final cost for the first recursion
        let start_room = self
            .rooms
            .iter()
            .filter(|room| room.name == 'T')
            .next()
            .unwrap();

        let (graph, nodes) = self.build_rec_graph(&start_room.recursive, &links_per_room);
        let entry_node = start_room.get_rec_graph_node(Endpoint::Left, &nodes);
        let exit_node = start_room.get_rec_graph_node(Endpoint::Right, &nodes);
        if let Some(cost) = self.compute_rec_path_cost(&graph, &entry_node, &exit_node) {
            cost - 1 // -1 because we have to exclude "start position cost"
        } else {
            0
        }
    }

    fn build_rec_graph(
        &self,
        rec_grid: &Grid<char>,
        child_rooms_links: &HashMap<char, Vec<EndpointLink>>,
    ) -> (Graph<Vector, u64, Undirected>, HashMap<Vector, NodeIndex>) {
        let mut graph = UnGraph::<Vector, u64>::new_undirected();
        let mut nodes = HashMap::new();
        let grid_size = rec_grid.size();
        for x in 0..grid_size.x {
            for y in 0..grid_size.y {
                let cell_pos = Vector { x, y };
                let Some(room_name) = rec_grid.get(&cell_pos) else {
                    continue;
                };

                for endpoint in ENDPOINTS {
                    let node_pos = endpoint.get_graph_location(&cell_pos);
                    if !nodes.contains_key(&node_pos) {
                        let node = graph.add_node(node_pos);
                        nodes.insert(node_pos, node);
                    }
                }

                let links = child_rooms_links.get(&room_name).unwrap();
                for link in links {
                    let [entry_node, exit_node] = link.endpoints.map(|endpoint| {
                        let pos = endpoint.get_graph_location(&cell_pos);
                        nodes.get(&pos).unwrap()
                    });

                    graph.add_edge(*entry_node, *exit_node, link.cost as u64);
                }
            }
        }

        (graph, nodes)
    }

    fn compute_rec_links(
        &self,
        room: &Room,
        child_rooms_links: &HashMap<char, Vec<EndpointLink>>,
    ) -> Vec<EndpointLink> {
        let mut result = vec![];

        // Build graph for this recursion level
        let (graph, nodes) = self.build_rec_graph(&room.recursive, child_rooms_links);

        // Compute costs for all possible links in the current room
        for (i, entry) in ENDPOINTS.iter().enumerate() {
            for exit in ENDPOINTS.iter().skip(i + 1) {
                let entry_node = room.get_rec_graph_node(*entry, &nodes);
                let exit_node = room.get_rec_graph_node(*exit, &nodes);

                if let Some(cost) = self.compute_rec_path_cost(&graph, &entry_node, &exit_node) {
                    result.push(EndpointLink {
                        endpoints: [*entry, *exit],
                        cost,
                    })
                }
            }
        }

        result
    }

    fn compute_rec_path_cost(
        &self,
        graph: &Graph<Vector, u64, Undirected>,
        entry: &NodeIndex,
        exit: &NodeIndex,
    ) -> Option<usize> {
        let distances = dijkstra(&graph, entry.id(), Some(exit.id()), |edge| *edge.weight());
        if let Some(cost) = distances.get(&exit.id()) {
            Some(*cost as usize)
        } else {
            None
        }
    }
}

type Input = Workshop;

fn parse_input(raw_input: &str) -> Input {
    let re_name = regex::Regex::new(r#"Room "(.)":"#).unwrap();

    let normalized = raw_input.replace("\r\n", "\n");
    let input_per_region = normalized.split("\n\n\n").collect::<Vec<&str>>();

    let rooms = input_per_region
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

            Room::new(*name, Grid::new(rec_grid_rows), Grid::new(mun_grid_rows))
        })
        .collect();

    Workshop { rooms }
}

fn solve_part1(workshop: &Input) -> usize {
    workshop.get_shortest_path(8)
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 12:");

    // Part 1
    let result = solve_part1(&input);
    println!("  Part 1 - Final code: {}", result);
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
        let result = input.get_shortest_path(0);
        assert_eq!(result, 40);
    }

    #[test]
    fn check_part1_2_rec_result() {
        let input = parse_input(TEST_CASE_INPUT);
        let result = solve_part1(&input);
        assert_eq!(result, 19472200);
    }
}
