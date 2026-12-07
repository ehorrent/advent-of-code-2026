use petgraph::graph::{NodeIndex, UnGraph};
use petgraph::{Graph, Undirected};
use std::collections::VecDeque;

type LightId = u32;
type Connection = (LightId, LightId);
type Input = Vec<Connection>;

fn parse_input(raw_input: &str) -> Input {
    raw_input
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.trim().split('-').collect();
            if parts.len() != 2 {
                panic!("Invalid input line: {}", line);
            }

            let light_id = parts[0].parse::<LightId>().unwrap();
            let connections = parts[1]
                .split(',')
                .map(|id| id.parse::<LightId>().unwrap())
                .map(|id| (light_id, id))
                .collect::<Vec<Connection>>();

            connections
        })
        .flatten()
        .collect()
}

fn find_center(graph: &mut Graph<LightId, (), Undirected>) -> Option<NodeIndex> {
    let node_count = graph.node_count();
    let mut min_eccentricity = usize::MAX;
    let mut center_node = None;

    for start in graph.node_indices() {
        let mut distances = vec![usize::MAX; node_count];
        let mut queue = VecDeque::new();

        distances[start.index()] = 0;
        queue.push_back(start);

        let mut eccentricity = 0;

        // BFS (breadth-first search)...
        while let Some(node) = queue.pop_front() {
            let distance = distances[node.index()];
            eccentricity = eccentricity.max(distance);
            for neighbor in graph.neighbors(node) {
                if distances[neighbor.index()] == usize::MAX {
                    distances[neighbor.index()] = distance + 1;
                    queue.push_back(neighbor);
                }
            }
        }

        // Update center
        if eccentricity < min_eccentricity && eccentricity > 0 {
            min_eccentricity = eccentricity;
            center_node = Some(start);
        }
    }

    center_node
}

fn solve_part1(input: &Input) -> usize {
    let edges = input
        .iter()
        .map(|(a, b)| (*a - 1, *b - 1))
        .collect::<Input>();
    let graph = UnGraph::<LightId, ()>::from_edges(edges);

    let center_node = find_center(&mut graph.clone());
    if let Some(node) = center_node {
        return node.index() + 1;
    }

    panic!("No center found")
}

fn distances_from(graph: &UnGraph<LightId, ()>, start: NodeIndex) -> Vec<usize> {
    let mut distances = vec![usize::MAX; graph.node_count()];
    let mut queue = VecDeque::new();

    distances[start.index()] = 0;
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        for neighbor in graph.neighbors(node) {
            if distances[neighbor.index()] == usize::MAX {
                distances[neighbor.index()] = distances[node.index()] + 1;
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn coordinates(
    graph: &UnGraph<LightId, ()>,
    target_id: LightId,
    anchors: [(LightId, (i32, i32)); 3],
) -> Option<(i32, i32)> {
    let corners = graph
        .node_indices()
        .filter(|&node| {
            let mut neighbors = graph.neighbors(node).collect::<Vec<_>>();
            neighbors.sort_unstable();
            neighbors.dedup();
            neighbors.len() == 2
        })
        .collect::<Vec<_>>();
    if corners.len() != 4 {
        return None;
    }

    let mut corner_pair = None;
    let mut side_length = usize::MAX;
    for &corner in &corners {
        let distances = distances_from(graph, corner);
        for &other in &corners {
            if corner != other && distances[other.index()] < side_length {
                side_length = distances[other.index()];
                corner_pair = Some((corner, other));
            }
        }
    }
    let (origin, x_corner) = corner_pair?;
    if side_length == usize::MAX {
        return None;
    }

    let origin_distances = distances_from(graph, origin);
    let x_distances = distances_from(graph, x_corner);
    let side = i64::try_from(side_length).ok()?;
    let mut local_coordinates = vec![(0, 0); graph.node_count()];
    for node in graph.node_indices() {
        if graph.neighbors(node).next().is_none() {
            continue;
        }
        let origin_distance = origin_distances[node.index()];
        let x_distance = x_distances[node.index()];
        if origin_distance == usize::MAX || x_distance == usize::MAX {
            return None;
        }
        let from_origin = i64::try_from(origin_distance).ok()?;
        let from_x_corner = i64::try_from(x_distance).ok()?;
        let x_numerator = from_origin - from_x_corner + side;
        let y_numerator = from_origin + from_x_corner - side;
        if x_numerator < 0 || y_numerator < 0 || x_numerator % 2 != 0 || y_numerator % 2 != 0 {
            return None;
        }
        local_coordinates[node.index()] = ((x_numerator / 2) as i32, (y_numerator / 2) as i32);
    }

    let anchor_nodes = anchors.map(|(id, _)| NodeIndex::new((id - 1) as usize));
    let target_node = NodeIndex::new((target_id - 1) as usize);
    if anchor_nodes
        .iter()
        .chain(std::iter::once(&target_node))
        .any(|node| graph.node_weight(*node).is_none() || graph.neighbors(*node).next().is_none())
    {
        return None;
    }

    let mut results = Vec::new();
    for swap_axes in [false, true] {
        for sign_x in [-1, 1] {
            for sign_y in [-1, 1] {
                let transform = |(x, y): (i32, i32)| {
                    if swap_axes {
                        (sign_x * y, sign_y * x)
                    } else {
                        (sign_x * x, sign_y * y)
                    }
                };
                let transformed_anchor = transform(local_coordinates[anchor_nodes[0].index()]);
                let offset = (
                    anchors[0].1.0 - transformed_anchor.0,
                    anchors[0].1.1 - transformed_anchor.1,
                );
                let matches_anchors = (0..anchors.len()).all(|index| {
                    let position = transform(local_coordinates[anchor_nodes[index].index()]);
                    (position.0 + offset.0, position.1 + offset.1) == anchors[index].1
                });
                if matches_anchors {
                    let position = transform(local_coordinates[target_node.index()]);
                    results.push((position.0 + offset.0, position.1 + offset.1));
                }
            }
        }
    }

    results.sort_unstable();
    results.dedup();
    if results.len() == 1 {
        Some(results[0])
    } else {
        None
    }
}

fn solve_part2(input: &Input) -> String {
    let edges = input
        .iter()
        .map(|(a, b)| (*a - 1, *b - 1))
        .collect::<Input>();
    let graph = UnGraph::<LightId, ()>::from_edges(edges);
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = coordinates(&graph, 2026, anchors)
        .expect("Could not orient the grid using the three anchor lights");
    format!("{x},{y}")
}

fn main() {
    let raw_data = include_str!("../input/input.txt");
    let input = parse_input(raw_data);

    println!("Solver - day 06:");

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
        let input = parse_input(
            "7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3",
        );
        let result = solve_part1(&input);
        assert_eq!(result, 6);
    }
}
