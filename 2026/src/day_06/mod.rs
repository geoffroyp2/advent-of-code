use std::{
    cmp,
    collections::{HashMap, VecDeque},
    vec,
};

use crate::utils;

const NODE_1: u32 = 1;
const NODE_2: u32 = 2;
const NODE_3: u32 = 3;
const NODE_1_IDX: usize = 0;
const NODE_2_IDX: usize = 1;
const NODE_3_IDX: usize = 2;
const NO_DIST: u32 = u32::MAX;
const NO_COORD: u32 = u32::MAX;

fn parse_int(input: &str) -> u32 {
    u32::from_str_radix(&input, 10).unwrap()
}

#[derive(Debug, Clone)]
struct Coord {
    x: u32,
    y: u32,
}

#[derive(Debug)]
struct Node {
    id: u32,
    dist: [u32; 3], // part1: dist from corners (2&3 unused), part2: Dist from (1, 2, 3)
    l: Vec<u32>,
    coord: Coord,
}

impl Node {
    fn new(id: u32) -> Self {
        Node {
            id,
            l: vec![],
            dist: [NO_DIST, NO_DIST, NO_DIST],
            coord: Coord {
                x: NO_COORD,
                y: NO_COORD,
            },
        }
    }
}

#[derive(Debug)]
struct NodeList {
    nodes: HashMap<u32, Node>,
}

impl NodeList {
    fn new() -> Self {
        NodeList {
            nodes: HashMap::new(),
        }
    }

    fn get_node(&self, id: u32) -> &Node {
        self.nodes.get(&id).unwrap()
    }

    fn insert_if_not_exists(&mut self, id: u32) {
        if !self.nodes.contains_key(&id) {
            self.nodes.insert(id, Node::new(id));
        }
    }

    fn add_link(&mut self, id1: u32, id2: u32) {
        let n1 = self.nodes.get_mut(&id1).unwrap();
        n1.l.push(id2);
        let n2 = self.nodes.get_mut(&id2).unwrap();
        n2.l.push(id1);
    }

    fn get_filtered_nodes(&self, predicate: fn(&Node) -> bool) -> Vec<u32> {
        self.nodes
            .values()
            .filter(|el| predicate(el))
            .map(|el| el.id)
            .collect()
    }

    fn set_dist(&mut self, id: u32, dist: u32, dist_idx: usize) {
        assert!(dist_idx < 3);
        let node = self.nodes.get_mut(&id).unwrap();
        node.dist[dist_idx] = dist;
    }

    fn get_dist(&self, id: u32, dist_idx: usize) -> u32 {
        assert!(dist_idx < 3);
        let node = self.nodes.get(&id).unwrap();
        node.dist[dist_idx]
    }

    fn set_coord(&mut self, id: u32, x: u32, y: u32) {
        let node = self.nodes.get_mut(&id).unwrap();
        node.coord.x = x;
        node.coord.y = y;
    }

    fn get_coord(&mut self, id: u32) -> Coord {
        let node = self.nodes.get_mut(&id).unwrap();
        node.coord.clone()
    }

    fn get_links(&self, id: u32) -> Vec<u32> {
        let node = self.nodes.get(&id).unwrap();
        node.l.clone()
    }

    fn get_max_dist(&self, dist_idx: usize) -> u32 {
        let max = self
            .nodes
            .values()
            .max_by_key(|n| n.dist[dist_idx])
            .unwrap();
        max.id
    }

    fn get_adj_nodes(&self, id: u32) -> Vec<&Node> {
        let node = self.nodes.get(&id).unwrap();
        node.l
            .iter()
            .map(|id_next| self.nodes.get(id_next).unwrap())
            .collect()
    }
}

fn get_parsed_lines() -> Vec<(u32, Vec<u32>)> {
    let lines = utils::get_lines(6);
    lines
        .iter()
        .map(|l| l.split("-").map(|s| s.to_owned()).collect::<Vec<String>>())
        .map(|seg| {
            assert!(seg.len() == 2);
            let val = parse_int(&seg[0]);
            let links: Vec<u32> = seg[1].split(",").map(|n| parse_int(n)).collect();
            return (val, links);
        })
        .collect::<Vec<_>>()
}

fn build_nodes(lines: &Vec<(u32, Vec<u32>)>, nodes: &mut NodeList) {
    for line in lines {
        nodes.insert_if_not_exists(line.0);
        for l in &line.1 {
            nodes.insert_if_not_exists(*l);
        }
    }
    for line in lines {
        for l in &line.1 {
            nodes.add_link(line.0, *l);
        }
    }
}

fn record_dist_from(nodes: &mut NodeList, origin: u32, dist_idx: usize) {
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(origin);

    loop {
        if queue.len() == 0 {
            break;
        }
        let id = queue.pop_front().unwrap();
        let dist = nodes.get_dist(id, dist_idx);
        let next = nodes.get_links(id);

        for &id_next in &next {
            if nodes.get_dist(id_next, dist_idx) > dist + 1 {
                nodes.set_dist(id_next, dist + 1, dist_idx);
                queue.push_back(id_next);
            }
        }
    }
}

fn part_01() {
    let parsed = get_parsed_lines();
    let mut nodes = NodeList::new();
    build_nodes(&parsed, &mut nodes);

    let corners = nodes.get_filtered_nodes(|n| n.l.len() == 2);
    corners.iter().for_each(|&id| {
        nodes.set_dist(id, 0, 0);
        record_dist_from(&mut nodes, id, 0);
    });

    let max = nodes.get_max_dist(0);
    println!("{:?}", max);
}

fn part_02() {
    let parsed = get_parsed_lines();
    let mut nodes = NodeList::new();
    build_nodes(&parsed, &mut nodes);

    // Node 1
    nodes.set_dist(NODE_1, 0, NODE_1_IDX);
    nodes.set_coord(1, 47, 30);
    record_dist_from(&mut nodes, NODE_1, NODE_1_IDX);

    // Node 2
    nodes.set_dist(NODE_2, 0, NODE_2_IDX);
    nodes.set_coord(2, 29, 59);
    record_dist_from(&mut nodes, NODE_2, NODE_2_IDX);

    // Node 3
    nodes.set_dist(NODE_3, 0, NODE_3_IDX);
    nodes.set_coord(3, 56, 35);
    record_dist_from(&mut nodes, NODE_3, NODE_3_IDX);

    // ....1....
    // .......3. -> NODE_3 as the greater x, and & y between NODE_1 & NODE_2
    // ..2......
    //
    // In order to walk horizontally to the left
    // - From a Node, look at adjacent nodes
    //      - 3 are equidistant to NODE_3 (left, top & bottom)
    //      - 1 is strictly closest to NODE_3 (we come from here)
    // - Looking at the 3 equidistant nodes
    //      - 2 have at least 1 neighbor that is closer to NODE_3 than themselves
    //          - 1 is strictly closer to NODE_1 (top)
    //          - 1 is strictly closer to NODE_2 (bottom)
    //      - 1 has no neighbor closer to NODE_3 than themselves (left, next node to explore)

    // For first step, directly from NODE_3, the node to the left is one closer to NODE_1 & NODE_2
    let origin = nodes.get_node(NODE_3);
    let origin_coord = origin.coord.clone();
    let origin_dist = origin.dist.clone();
    let first_step_left = {
        let adj = nodes.get_adj_nodes(NODE_3);
        let left = adj
            .iter()
            .min_by(|a, b| {
                if a.dist[NODE_1_IDX] < origin_dist[NODE_1_IDX]
                    && a.dist[NODE_2_IDX] < origin_dist[NODE_2_IDX]
                {
                    return cmp::Ordering::Less;
                }
                if b.dist[NODE_1_IDX] < origin_dist[NODE_1_IDX]
                    && b.dist[NODE_2_IDX] < origin_dist[NODE_2_IDX]
                {
                    return cmp::Ordering::Greater;
                }
                cmp::Ordering::Equal
            })
            .unwrap();
        left.id
    };
    nodes.set_coord(first_step_left, origin_coord.x - 1, origin_coord.y);

    // Then we walk to the left
    let mut left_point = first_step_left;
    loop {
        let n = nodes.get_node(left_point);
        let n_coord = n.coord.clone();

        // Get adjacent points & sort the by distance to NODE_3
        let sorted_next: Vec<u32> = {
            let adj = nodes.get_adj_nodes(left_point);
            let mut adj_with_neighbors: Vec<_> =
                adj.iter().map(|x| (x, nodes.get_adj_nodes(x.id))).collect();
            adj_with_neighbors.sort_by(|a, b| {
                let a_dist = a.0.dist[NODE_3_IDX];
                let b_dist = b.0.dist[NODE_3_IDX];

                // Last element after sort is the one we come from (only one closest)
                if a_dist != b_dist {
                    return b_dist.cmp(&a_dist);
                }

                // If a node has a neighbor that is closer than itself, it is either top or bottom
                let a_has_closer =
                    a.1.iter()
                        .find(|x| x.id != left_point && x.dist[NODE_3_IDX] < a_dist)
                        .is_some();
                let b_has_closer =
                    b.1.iter()
                        .find(|x| x.id != left_point && x.dist[NODE_3_IDX] < b_dist)
                        .is_some();

                // Top & bottom both have a closer node
                if a_has_closer && b_has_closer {
                    return cmp::Ordering::Equal;
                }

                if a_has_closer {
                    return cmp::Ordering::Greater;
                }
                cmp::Ordering::Less
            });
            adj_with_neighbors.iter().map(|x| x.0.id).collect()
        };

        if sorted_next.len() == 4 {
            // element furthest away is the next node to explore
            left_point = sorted_next[0];
            nodes.set_coord(left_point, n_coord.x - 1, n_coord.y);

            // next 2 elements are top & bottom
            let n1 = nodes.get_node(sorted_next[1]);
            let n2 = nodes.get_node(sorted_next[2]);

            // Top is closest to NODE_1
            if n1.dist[NODE_1_IDX] < n2.dist[NODE_1_IDX] {
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y - 1);
                nodes.set_coord(sorted_next[2], n_coord.x, n_coord.y + 1);
            } else {
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y + 1);
                nodes.set_coord(sorted_next[2], n_coord.x, n_coord.y - 1);
            }
        } else {
            // Only 3 neighbors: we reached the left border
            // first 2 elements are top & bottom
            let n1 = nodes.get_node(sorted_next[0]);
            let n2 = nodes.get_node(sorted_next[1]);

            // Top is closest to NODE_1
            if n1.dist[NODE_1_IDX] < n2.dist[NODE_1_IDX] {
                nodes.set_coord(sorted_next[0], n_coord.x, n_coord.y - 1);
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y + 1);
            } else {
                nodes.set_coord(sorted_next[0], n_coord.x, n_coord.y + 1);
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y - 1);
            }

            break;
        }
    }

    // left_point is now on the left border, we can go back to NODE_3 & walk to the right
    // to complete the horizontal line & the 2 lines directly above & below
    let first_step_right = {
        let adj = nodes.get_adj_nodes(NODE_3);
        let right = adj
            .iter()
            .min_by(|a, b| {
                if a.dist[NODE_1_IDX] > origin_dist[NODE_1_IDX]
                    && a.dist[NODE_2_IDX] > origin_dist[NODE_2_IDX]
                {
                    return cmp::Ordering::Less;
                }
                if b.dist[NODE_1_IDX] > origin_dist[NODE_1_IDX]
                    && b.dist[NODE_2_IDX] > origin_dist[NODE_2_IDX]
                {
                    return cmp::Ordering::Greater;
                }
                cmp::Ordering::Equal
            })
            .unwrap();
        right.id
    };
    nodes.set_coord(first_step_right, origin_coord.x + 1, origin_coord.y);

    // Then we walk to the right
    let mut right_point = first_step_right;
    loop {
        let n = nodes.get_node(right_point);
        let n_coord = n.coord.clone();

        // Get adjacent points & sort the by distance to NODE_3
        let sorted_next: Vec<u32> = {
            let adj = nodes.get_adj_nodes(right_point);
            let mut adj_with_neighbors: Vec<_> =
                adj.iter().map(|x| (x, nodes.get_adj_nodes(x.id))).collect();
            adj_with_neighbors.sort_by(|a, b| {
                let a_dist = a.0.dist[NODE_3_IDX];
                let b_dist = b.0.dist[NODE_3_IDX];

                // Last element after sort is the one we come from (only one closest)
                if a_dist != b_dist {
                    return b_dist.cmp(&a_dist);
                }

                // If a node has a neighbor that is closer than itself, it is either top or bottom
                let a_has_closer =
                    a.1.iter()
                        .find(|x| x.id != right_point && x.dist[NODE_3_IDX] < a_dist)
                        .is_some();
                let b_has_closer =
                    b.1.iter()
                        .find(|x| x.id != right_point && x.dist[NODE_3_IDX] < b_dist)
                        .is_some();

                // Top & bottom both have a closer node
                if a_has_closer && b_has_closer {
                    return cmp::Ordering::Equal;
                }

                if a_has_closer {
                    return cmp::Ordering::Greater;
                }
                cmp::Ordering::Less
            });
            adj_with_neighbors.iter().map(|x| x.0.id).collect()
        };

        if sorted_next.len() == 4 {
            // element furthest away is the next node to explore
            right_point = sorted_next[0];
            nodes.set_coord(right_point, n_coord.x + 1, n_coord.y);

            // next 2 elements are top & bottom
            let n1 = nodes.get_node(sorted_next[1]);
            let n2 = nodes.get_node(sorted_next[2]);

            // Top is closest to NODE_1
            if n1.dist[NODE_1_IDX] < n2.dist[NODE_1_IDX] {
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y - 1);
                nodes.set_coord(sorted_next[2], n_coord.x, n_coord.y + 1);
            } else {
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y + 1);
                nodes.set_coord(sorted_next[2], n_coord.x, n_coord.y - 1);
            }
        } else {
            // Only 3 neighbors: we reached the right border
            // first 2 elements are top & bottom
            let n1 = nodes.get_node(sorted_next[0]);
            let n2 = nodes.get_node(sorted_next[1]);
            // Top is closest to NODE_1
            if n1.dist[NODE_1_IDX] < n2.dist[NODE_1_IDX] {
                nodes.set_coord(sorted_next[0], n_coord.x, n_coord.y - 1);
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y + 1);
            } else {
                nodes.set_coord(sorted_next[0], n_coord.x, n_coord.y + 1);
                nodes.set_coord(sorted_next[1], n_coord.x, n_coord.y - 1);
            }

            break;
        }
    }

    // We still need to set coordinates for points top & bottom from NODE_3
    {
        let origin_adj = nodes.get_adj_nodes(NODE_3);
        let unset: Vec<_> = {
            let mut filtered: Vec<_> = origin_adj
                .iter()
                .filter(|x| x.coord.x == NO_COORD)
                .collect();
            filtered.sort_by(|a, b| a.dist[NODE_1_IDX].cmp(&b.dist[NODE_1_IDX]));
            filtered.iter().map(|x| x.id).collect()
        };

        nodes.set_coord(unset[0], origin_coord.x, origin_coord.y - 1);
        nodes.set_coord(unset[1], origin_coord.x, origin_coord.y + 1);
    }

    // Now we complete all lines from left to right
    // starting with the first horizontal line & going up
    let mut scan_origin_up = {
        let n = nodes.get_node(left_point);
        let adj = nodes.get_adj_nodes(left_point);
        adj.iter().find(|x| x.coord.y < n.coord.y).unwrap().id
    };
    loop {
        let n_left = nodes.get_node(scan_origin_up);
        if n_left.l.len() < 3 {
            // Only 2 neighbors: we reached the top left corner
            break;
        }

        // Get point directly above: only one that does not have a Coord set yet
        let left_adj = nodes.get_adj_nodes(scan_origin_up);
        let above = left_adj.iter().find(|x| x.coord.x == NO_COORD).unwrap().id;

        // Set its coordinates
        nodes.set_coord(above, n_left.coord.x, n_left.coord.y - 1);
        scan_origin_up = above; // Set start line for next iteration 

        // Travel horizontally to the right
        let mut scan_point = above;
        loop {
            let n = nodes.get_node(scan_point);

            // Find point that does not have coordinates, and is also adjacent to a visited node
            let adj = nodes.get_adj_nodes(scan_point);
            let right_node = {
                let mut right_node_id = Option::None;
                for a in &adj {
                    if a.coord.x == n.coord.x + 1 {
                        // Coord is already set for 1st 3 points
                        right_node_id = Option::Some(a.id);
                        break;
                    }
                    if a.coord.x != NO_COORD {
                        continue;
                    }
                    let adj2 = nodes.get_adj_nodes(a.id);
                    for a2 in &adj2 {
                        // Already visited node has to be below (to avoid confusion with initial 3 nodes)
                        if a2.id != n.id && a2.coord.y == n.coord.y + 1 {
                            right_node_id = Option::Some(a.id);
                            break;
                        }
                    }
                }
                right_node_id
            };

            if right_node.is_none() {
                // We reached the right border
                break;
            }

            // Set right node coordinates
            let right_node_id = right_node.unwrap();
            nodes.set_coord(right_node_id, n.coord.x + 1, n.coord.y);

            // Set node for next iteration
            scan_point = right_node_id;
        }
    }

    // And now same thing, going down
    let mut scan_origin_down = {
        let n = nodes.get_node(left_point);
        let adj = nodes.get_adj_nodes(left_point);
        adj.iter().find(|x| x.coord.y > n.coord.y).unwrap().id
    };
    loop {
        let n_left = nodes.get_node(scan_origin_down);
        if n_left.l.len() < 3 {
            // Only 2 neighbors: we reached the bottom left corner
            break;
        }

        // Get point directly below: only one that does not have a Coord set yet
        let left_adj = nodes.get_adj_nodes(scan_origin_down);
        let below = left_adj.iter().find(|x| x.coord.x == NO_COORD).unwrap().id;

        // Set its coordinates
        nodes.set_coord(below, n_left.coord.x, n_left.coord.y + 1);
        scan_origin_down = below; // Set start line for next iteration 

        // Travel horizontally to the right
        let mut scan_point = below;
        loop {
            let n = nodes.get_node(scan_point);

            // Find point that does not have coordinates, and is also adjacent to a visited node
            let adj = nodes.get_adj_nodes(scan_point);
            let right_node = {
                let mut right_node_id = Option::None;
                for a in &adj {
                    if a.coord.x == n.coord.x + 1 {
                        // Coord is already set for 1st 3 points
                        right_node_id = Option::Some(a.id);
                        break;
                    }
                    if a.coord.x != NO_COORD {
                        continue;
                    }
                    let adj2 = nodes.get_adj_nodes(a.id);
                    for a2 in &adj2 {
                        // Already visited node has to be above (to avoid confusion with initial 3 nodes)
                        if a2.id != n.id && a2.coord.y == n.coord.y - 1 {
                            right_node_id = Option::Some(a.id);
                            break;
                        }
                    }
                }
                right_node_id
            };

            if right_node.is_none() {
                // We reached the right border
                break;
            }

            // Set right node coordinates
            let right_node_id = right_node.unwrap();
            nodes.set_coord(right_node_id, n.coord.x + 1, n.coord.y);

            // Set node for next iteration
            scan_point = right_node_id;
        }
    }

    println!("{:?}", nodes.get_coord(2026));
}

pub fn solve() {
    part_01();
    part_02();
}
