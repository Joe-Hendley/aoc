use std::collections::HashMap;

use crate::Solution;

// This is all somewhat fucked.

// TODO: genericise with d3
fn new_empty_grid(height: usize, width: usize, default: i32) -> Grid {
    return Grid {
        height: height,
        width: width,
        contents: vec![default; height * width],
    };
}

struct Grid {
    height: usize,
    width: usize,
    contents: Vec<i32>,
}

impl Grid {
    fn insert(&mut self, x: usize, y: usize, value: i32) {
        if x >= self.width {
            panic!("insert x oob x:{x} y:{y} v:{value}")
        }

        if y >= self.height {
            panic!("insert y oob x:{x} y:{y} v:{value}")
        }

        self.contents[x + (y * self.width)] = value
    }

    fn element_at(&self, x: usize, y: usize) -> i32 {
        return self.contents[x + (y * self.width)];
    }

    fn width(&self) -> usize {
        return self.width;
    }

    fn height(&self) -> usize {
        return self.height;
    }

    fn to_string(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        for y in 0..self.height() {
            let mut line = Vec::new();
            for x in 0..self.width() {
                line.push(format!("[{}]", self.element_at(x, y)))
            }
            lines.push(line.join(" "));
        }

        return lines.join("\n");
    }
}

pub struct D6 {}

struct Node {
    id: i32,
    conns: HashMap<i32, bool>,
}

fn parse_node(s: String) -> Node {
    let mut split = s.split("-");
    let id = split.next().unwrap().parse::<i32>().unwrap();
    let mut conns = HashMap::new();

    split
        .next()
        .unwrap()
        .split(",")
        .map(|s| s.parse::<i32>().unwrap())
        .for_each(|c| {
            conns.insert(c, true);
        });

    return Node {
        id: id,
        conns: conns,
    };
}

fn parse_nodes_and_build_connections(input: &String) -> HashMap<i32, HashMap<i32, bool>> {
    // parse all connections
    let mut nodes: HashMap<i32, HashMap<i32, bool>> = HashMap::new();
    input.lines().for_each(|l| {
        let node = parse_node(l.to_string());
        nodes
            .entry(node.id)
            .and_modify(|existing_conns| {
                node.conns.keys().for_each(|c| {
                    existing_conns.insert(*c, true);
                });
            })
            .or_insert(node.conns);
    });

    let mut new_nodes: HashMap<i32, HashMap<i32, bool>> = HashMap::new();

    // backfill connections
    nodes.iter().for_each(|(id, conns)| {
        new_nodes
            .entry(*id)
            .and_modify(|existing_conns| {
                conns.keys().for_each(|c| {
                    existing_conns.insert(*c, true);
                });
            })
            .or_insert(conns.clone());

        conns.iter().for_each(|(c, _)| {
            new_nodes
                .entry(*c)
                .and_modify(|existing_conns| {
                    existing_conns.insert(*id, true);
                })
                .or_insert((|| {
                    let mut m = HashMap::new();
                    m.insert(*id, true);
                    return m;
                })());
        })
    });

    return new_nodes;
}

fn insert_and_track_if_empty(
    grid: &mut Grid,
    placed: &mut HashMap<i32, bool>,
    x: usize,
    y: usize,
    v: i32,
) {
    if placed.contains_key(&v) {
        return;
    }

    if grid.element_at(x, y) != -1 {
        return;
    }

    grid.insert(x, y, v);
    placed.insert(v, true);
}

impl Solution for D6 {
    fn solve_part_1(&self, input: &String) -> String {
        let global_conns = parse_nodes_and_build_connections(input);
        // according to the problem, the lighting system is square, so conns.len() should be a square of the sides
        let side_length = (global_conns.len() as f32).sqrt() as usize;
        let mut grid = new_empty_grid(side_length, side_length, -1);

        // find a corner, and use that to start building the grid somewhat arbitrarily (rotation is unimportant)
        let first_corner = global_conns
            .iter()
            .filter(|(_id, node_conns)| node_conns.len() == 2)
            .next()
            .unwrap();

        let mut placed = HashMap::new();

        grid.insert(0, 0, *first_corner.0);
        placed.insert(*first_corner.0, true);

        for y in 0..grid.height() {
            for x in 0..grid.width() {
                match global_conns.get(&grid.element_at(x, y)) {
                    Some(_) => (),
                    None => {
                        println!("placed: {:?}", placed.keys());
                        println!("");
                        println!("{}", grid.to_string());
                        panic!(
                            "element at x:{} y:{} v:{} not in global conns",
                            x,
                            y,
                            grid.element_at(x, y)
                        )
                    }
                }
                // println!(
                //     "x: {} y: {} v:{} conns: {:?}",
                //     x,
                //     y,
                //     grid.element_at(x, y),
                //     global_conns[&grid.element_at(x, y)].keys()
                // );
                // println!("{}", grid.to_string());
                let mut conns_to_ignore = vec![];
                if x > 0 {
                    conns_to_ignore.push(grid.element_at(x - 1, y))
                }
                if y > 0 {
                    conns_to_ignore.push(grid.element_at(x, y - 1))
                }

                // println!("ignoring {:?}", conns_to_ignore);

                let mut conns_to_place: Vec<&i32> = global_conns[&grid.element_at(x, y)]
                    .keys()
                    .filter(|n| !conns_to_ignore.contains(&n))
                    .filter(|n| !placed.contains_key(&n))
                    .collect();

                conns_to_place.sort_by(|a, b| {
                    global_conns[a]
                        .keys()
                        .filter(|n| !conns_to_ignore.contains(n))
                        .count()
                        .cmp(
                            &global_conns[b]
                                .keys()
                                .filter(|n| !conns_to_ignore.contains(n))
                                .count(),
                        )
                });

                // println!("{:?}", conns);

                match conns_to_place.len() {
                    2 => {
                        if x == 0 && y == 0 {
                            // if we're at the origin, place arbitrarily
                            insert_and_track_if_empty(
                                &mut grid,
                                &mut placed,
                                x + 1,
                                y,
                                *conns_to_place[0],
                            );
                            insert_and_track_if_empty(
                                &mut grid,
                                &mut placed,
                                x,
                                y + 1,
                                *conns_to_place[1],
                            );
                        } else if y == 0 {
                            // if we're on the LHS, we need to validate which one goes left and which one goes down
                            let lhs_conns = global_conns.get(&grid.element_at(x + 1, y));
                            if lhs_conns != None
                                && lhs_conns.unwrap().contains_key(conns_to_place[0])
                            {
                                insert_and_track_if_empty(
                                    &mut grid,
                                    &mut placed,
                                    x + 1,
                                    y,
                                    *conns_to_place[0],
                                );
                                insert_and_track_if_empty(
                                    &mut grid,
                                    &mut placed,
                                    x,
                                    y + 1,
                                    *conns_to_place[1],
                                );
                            } else {
                                insert_and_track_if_empty(
                                    &mut grid,
                                    &mut placed,
                                    x + 1,
                                    y,
                                    *conns_to_place[1],
                                );
                                insert_and_track_if_empty(
                                    &mut grid,
                                    &mut placed,
                                    x,
                                    y + 1,
                                    *conns_to_place[0],
                                );
                            }
                        } else
                        // otherwise, we can blindly place the one with fewer conns to the right and the other down
                        // println!("{}", placed.contains_key(conns[0]));
                        if !placed.contains_key(conns_to_place[0])
                            && grid.element_at(x + 1, y) == -1
                        {
                            // println!("placing {}", conns[0]);
                            grid.insert(x + 1, y, *conns_to_place[0]);
                            placed.insert(*conns_to_place[0], true);
                        }

                        if !placed.contains_key(conns_to_place[1])
                            && grid.element_at(x, y + 1) == -1
                        {
                            // println!("placing {}", conns[1]);
                            grid.insert(x, y + 1, *conns_to_place[1]);
                            placed.insert(*conns_to_place[1], true);
                        }
                    }

                    1 => {
                        if !placed.contains_key(conns_to_place[0]) {
                            // println!("placing {}", conns[0]);
                            if y == side_length - 1 {
                                // at bottom, so only option is right
                                grid.insert(x + 1, y, *conns_to_place[0])
                            } else if x == side_length - 1 {
                                // at right, so only option is down
                                grid.insert(x, y + 1, *conns_to_place[0]);
                            } else {
                                // check for empty spaces
                                if grid.element_at(x + 1, y) == -1 {
                                    grid.insert(x + 1, y, *conns_to_place[0]);
                                } else if grid.element_at(x, y + 1) == -1 {
                                    grid.insert(x, y + 1, *conns_to_place[0]);
                                } else {
                                    panic!("can't insert 1 conn!")
                                }
                            }
                        }
                    }

                    0 => {
                        if x == side_length - 1 && y != side_length - 1 {
                            panic!("inserting 0 but not at last corner")
                        }
                    }
                    _ => {
                        println!("ignored: {:?}", conns_to_ignore);
                        println!("placed: {:?}", placed.keys());
                        println!("");
                        println!("{}", grid.to_string());
                        panic!(
                            "we have many connections! how! x:{x} y:{y} {:?}",
                            conns_to_place
                        )
                    }
                }
            }
        }

        // print!("{:?}", grid.contents);

        return grid
            .element_at(side_length / 2, side_length / 2)
            .to_string();
    }

    fn solve_part_2(&self, _input: &String) -> String {
        return 0.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 6)?;

        let solver = D6 {};

        assert_eq!(solver.solve_part_1(&input), "6");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 6)?;

        let solver = D6 {};

        assert_eq!(solver.solve_part_2(&input), "0");
        Ok(())
    }
}
