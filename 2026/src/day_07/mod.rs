use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Debug,
    format,
    hash::Hash,
    println, vec, write,
};

use crate::utils::{self};

fn parse_int(input: &str) -> i32 {
    i32::from_str_radix(&input, 10).unwrap()
}

const COORD_NONE: i32 = i32::MAX;

#[derive(Clone)]
struct Coord {
    x: i32,
    y: i32,
}

impl Coord {
    fn new() -> Self {
        Coord {
            x: COORD_NONE,
            y: COORD_NONE,
        }
    }

    fn is_none(&self) -> bool {
        self.x == COORD_NONE && self.y == COORD_NONE
    }
}

impl Debug for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:},{:})", self.x, self.y)
    }
}

#[derive(Debug, Clone)]
enum Link {
    Relative(Coord, String),
    Between(String, String),
    Symmetric(String, String), // Reverse of "Between". First element is center of symmetry
}

#[derive(Debug, Clone)]
struct Point {
    id: String,
    coord: Coord,
    links: Vec<Link>,
}

impl Point {
    fn new(id: &str) -> Self {
        Point {
            id: id.to_owned(),
            coord: Coord {
                x: COORD_NONE,
                y: COORD_NONE,
            },
            links: vec![],
        }
    }

    fn set_coord(&mut self, x: i32, y: i32) {
        self.coord.x = x;
        self.coord.y = y;
    }
}

fn parse_line(input: &str) -> Vec<Point> {
    let mut points: Vec<Point> = vec![];
    let mut vals = input.split(" is ");
    let name = vals.nth(0).unwrap();
    let desc = vals.nth(0).unwrap();

    if desc.starts_with("at") {
        let mut s2 = desc.split(" ");
        let mut c = s2.nth(1).unwrap().split(",");
        let x = parse_int(c.nth(0).unwrap());
        let y = parse_int(c.nth(0).unwrap());
        points.push(Point {
            id: name.to_owned(),
            coord: Coord { x, y },
            links: vec![],
        });
    } else if desc.starts_with("between") {
        let mut s2 = desc.split(" ");
        let n2 = s2.nth(1).unwrap(); // skip 1
        let n3 = s2.nth(1).unwrap(); // skip 1
        points.push(Point {
            id: name.to_owned(),
            coord: Coord::new(),
            links: vec![Link::Between(n2.to_owned(), n3.to_owned())],
        });
        points.push(Point {
            id: n2.to_owned(),
            coord: Coord::new(),
            links: vec![Link::Symmetric(name.to_owned(), n3.to_owned())],
        });
        points.push(Point {
            id: n3.to_owned(),
            coord: Coord::new(),
            links: vec![Link::Symmetric(name.to_owned(), n2.to_owned())],
        });
    } else {
        let mut s2 = desc.split(" from ");
        let mut c = s2.nth(0).unwrap().split(",");
        let n2 = s2.nth(0).unwrap();
        let x = parse_int(c.nth(0).unwrap());
        let y = parse_int(c.nth(0).unwrap());
        points.push(Point {
            id: name.to_owned(),
            coord: Coord::new(),
            links: vec![Link::Relative(Coord { x, y }, n2.to_owned())],
        });
        points.push(Point {
            id: n2.to_owned(),
            coord: Coord::new(),
            links: vec![Link::Relative(Coord { x: -x, y: -y }, name.to_owned())],
        });
    };

    points
}

#[derive(Debug)]
struct PointList {
    points: HashMap<String, Point>,
    sorted: Vec<String>,
}

impl PointList {
    fn new() -> Self {
        return PointList {
            points: HashMap::new(),
            sorted: vec![],
        };
    }

    fn get_point(&self, id: &str) -> &Point {
        self.points.get(id).unwrap()
    }

    fn get_point_mut(&mut self, id: &str) -> &mut Point {
        self.points.get_mut(id).unwrap()
    }

    fn fill(&mut self, lines: &Vec<String>) {
        self.create_points(lines);
        self.fill_all_coordinates();
        // self.create_missing_points();
        // self.topo_sort();
        // self.fill_all_coordinates();
    }

    fn create_points(&mut self, lines: &Vec<String>) {
        lines.iter().for_each(|l| {
            let np = parse_line(&l);
            for p in np {
                if !self.points.contains_key(&p.id) {
                    self.points.insert(p.id.clone(), p);
                } else {
                    let existing = self.points.get_mut(&p.id).unwrap();
                    if existing.coord.is_none() && !p.coord.is_none() {
                        existing.coord.x = p.coord.x;
                        existing.coord.y = p.coord.y;
                    }
                    for l in p.links {
                        existing.links.push(l.clone());
                    }
                }
            }
        });
    }

    fn fill_all_coordinates(&mut self) {
        let mut remaining: HashSet<String> = HashSet::new();
        let mut with_coordinates: HashSet<String> = HashSet::new();

        for (id, _) in &self.points {
            remaining.insert(id.to_owned());
        }

        let mut to_remove: VecDeque<String> = VecDeque::new();
        loop {
            for pid in &remaining {
                let (p_coord, p_links) = {
                    let p = self.get_point(pid);
                    (p.coord.clone(), p.links.clone())
                };

                if !p_coord.is_none() {
                    with_coordinates.insert(pid.to_owned());
                    to_remove.push_back(pid.to_owned());
                    continue;
                }

                for l in &p_links {
                    match l {
                        Link::Between(p2, p3) => {
                            let p2_coord = self.get_point(p2).coord.clone();
                            let p3_coord = self.get_point(p3).coord.clone();
                            if !p2_coord.is_none() && !p3_coord.is_none() {
                                let p = self.get_point_mut(pid);
                                p.set_coord(
                                    (p2_coord.x + p3_coord.x) / 2,
                                    (p2_coord.y + p3_coord.y) / 2,
                                );
                                with_coordinates.insert(pid.to_owned());
                                to_remove.push_back(pid.to_owned());
                                continue;
                            }
                        }
                        Link::Symmetric(p2, p3) => {
                            let p2_coord = self.get_point(p2).coord.clone();
                            let p3_coord = self.get_point(p3).coord.clone();
                            if !p2_coord.is_none() && !p3_coord.is_none() {
                                let p = self.get_point_mut(pid);
                                // P --- P2 ------- P3
                                // P2 = (P + P3) / 2
                                // 2 * P2 - P3 = P
                                p.set_coord(
                                    2 * p2_coord.x - p3_coord.x,
                                    2 * p2_coord.y - p3_coord.y,
                                );
                                with_coordinates.insert(pid.to_owned());
                                to_remove.push_back(pid.to_owned());
                                continue;
                            }
                        }
                        Link::Relative(c2, p2) => {
                            let p2_coord = self.get_point(p2).coord.clone();
                            if !p2_coord.is_none() {
                                let p = self.get_point_mut(pid);
                                p.set_coord(p2_coord.x + c2.x, p2_coord.y + c2.y);
                                with_coordinates.insert(pid.to_owned());
                                to_remove.push_back(pid.to_owned());
                                continue;
                            }
                        }
                    }
                }
            }

            if to_remove.len() == 0 {
                // No change
                break;
            }

            for p in &to_remove {
                remaining.remove(p);
            }
            to_remove.clear();
        }
    }

    fn print(&self) {
        for (_, p) in &self.points {
            if !p.coord.is_none() {
                println!("{p:?}");
            }
        }
        for (_, p) in &self.points {
            if p.coord.is_none() {
                println!("{p:?}");
            }
        }

        // for p in &self.sorted {
        //     println!("{p:?}");
        // }
        // for p in &self.points {
        //     println!("({:?},{:?})", p.1.coord.x, p.1.coord.y);
        // }
    }

    fn print_path(&self, id: &str) {
        fn rec(s: &PointList, id: &str, depth: usize, visited: &mut HashMap<String, usize>) {
            let p = s.get_point(&id);
            println!("{:}{id} {:?}", " ".repeat(depth), p.coord);

            for l in &p.links {
                match l {
                    Link::Between(p2, p3) | Link::Symmetric(p2, p3) => {
                        if !visited.contains_key(p2) {
                            visited.insert(p2.clone(), depth + 1);
                            rec(s, p2, depth + 1, visited);
                        }
                        if !visited.contains_key(p3) {
                            visited.insert(p3.clone(), depth + 1);
                            rec(s, p3, depth + 1, visited);
                        }
                    }
                    Link::Relative(_, p2) => {
                        if !visited.contains_key(p2) {
                            visited.insert(p2.clone(), depth + 1);
                            rec(s, p2, depth + 1, visited);
                        }
                    }
                }
            }
        }

        let mut visited: HashMap<String, usize> = HashMap::new();
        rec(self, id, 0, &mut visited);

        // let mut visited: HashMap<String, usize> = HashMap::new();
        // let mut visited: HashSet<String> = HashSet::new();s
        // let mut queue: VecDeque<String> = VecDeque::new();
        // visited.insert(id.to_owned(), 0);
        // // queue.push_back(id.to_owned());
        // while queue.len() > 0 {
        //     let pid = queue.pop_front().unwrap();
        //     let p = self.get_point(&pid);
        //     let depth = *visited.get(&pid).unwrap();
        //     for l in &p.links {
        //         match l {
        //             Link::Between(p2, p3) | Link::Symmetric(p2, p3) => {
        //                 if !visited.contains_key(p2) {
        //                     queue.push_back(p2.clone());
        //                     visited.insert(p2.clone(), depth + 1);
        //                 }
        //                 if !visited.contains_key(p3) {
        //                     queue.push_back(p3.clone());
        //                     visited.insert(p3.clone(), depth + 1);
        //                 }
        //             }
        //             Link::Relative(_, p2) => {
        //                 if !visited.contains_key(p2) {
        //                     queue.push_back(p2.clone());
        //                     visited.insert(p2.clone(), depth + 1);
        //                 }
        //             }
        //         }
        //     }
        // }

        // let mut entries: Vec<_> = visited.iter().collect();
        // entries.sort_by(|a, b| a.1.cmp(b.1));
        // for (id, depth) in entries {
        //     let p = self.get_point(id);
        //     println!("{:}{id} {:?}", " ".repeat(*depth as usize), p.coord)
        // }
    }
}

fn part_01() {
    let lines = utils::get_lines(7);
    let mut points = PointList::new();
    points.fill(&lines);

    // points.print_path("FF");

    // points.print();

    let shovel = points.get_point("SHOVEL");
    println!("{:?}", shovel.coord);
}

fn part_02() {}

pub fn solve() {
    part_01();
    part_02();
}
