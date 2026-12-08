use crate::day6::Direction::{Down, Left, Right, Up};
use anyhow::{Context, Error, Result, bail};
use aoc_runner_derive::aoc;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

#[derive(Debug, Clone)]
struct Light {
    id: usize,
    connections: HashSet<usize>,
}

impl FromStr for Light {
    type Err = Error;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (id_str, rest) = line.trim().split_once('-').context("missing dash")?;

        let id: usize = id_str.parse().context("failed to parse Light id")?;

        let connections = rest
            .split(',')
            .map(|part| {
                if part.is_empty() {
                    bail!("empty connection id in Light");
                }
                part.parse::<usize>()
                    .with_context(|| format!("failed to parse connection id '{part}'"))
            })
            .collect::<Result<HashSet<_>, _>>()?;

        Ok(Self { id, connections })
    }
}

#[aoc(day6, part1)]
fn part1(input: &str) -> usize {
    let lights = input
        .trim()
        .lines()
        .map(Light::from_str)
        .collect::<Result<Vec<Light>>>()
        .unwrap();

    let lights = add_layers(lights);

    println!("DONE");
    for (id, (connections, layer)) in &lights {
        println!("{layer}: {id} => {connections:?}");
    }

    lights
        .into_iter()
        .max_by_key(|(_, (_, layer))| *layer)
        .unwrap()
        .0
}

#[aoc(day6, part2)]
fn part2(input: &str) -> String {
    solve_part2(input, (47, 30), (29, 59), (56, 35), 2026)
}

fn solve_part2(
    input: &str,
    light_one_actual_pos: (i32, i32),
    light_two_actual_pos: (i32, i32),
    light_three_actual_pos: (i32, i32),
    target_light: usize,
) -> String {
    let lights = input
        .trim()
        .lines()
        .map(Light::from_str)
        .collect::<Result<Vec<Light>>>()
        .unwrap();
    let lights = add_layers(lights);
    //todo!("lights: {lights:?}");

    assert_eq!(
        lights
            .iter()
            .filter_map(|(id, (connections, _))| {
                if connections.len() == 2 {
                    Some(id)
                } else {
                    None
                }
            })
            .count(),
        4
    );
    let grids = create_grids(&lights);

    for grid in grids {
        let light_one_pos = grid
            .iter()
            .filter_map(|((row, col), light)| {
                if light.id == 1 {
                    Some((row, col))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(light_one_pos.len(), 1);
        let light_one_pos = light_one_pos[0];

        let light_two_pos = grid
            .iter()
            .filter_map(|((row, col), light)| {
                if light.id == 2 {
                    Some((row, col))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(light_two_pos.len(), 1);
        let light_two_pos = light_two_pos[0];

        let light_three_pos = grid
            .iter()
            .filter_map(|((row, col), light)| {
                if light.id == 3 {
                    Some((row, col))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(light_three_pos.len(), 1);
        let light_three_pos = light_three_pos[0];

        println!("light1 pos: {light_one_pos:?}. expected: {light_one_actual_pos:?}");
        println!("light2 pos: {light_two_pos:?}. expected: {light_two_actual_pos:?}");
        println!("light3 pos: {light_three_pos:?}. expected: {light_three_actual_pos:?}");
        if light_one_actual_pos.1 - light_one_pos.0 == light_two_actual_pos.1 - light_two_pos.0
            && light_one_actual_pos.1 - light_one_pos.0
                == light_three_actual_pos.1 - light_three_pos.0
            && light_one_actual_pos.0 - light_one_pos.1 == light_two_actual_pos.0 - light_two_pos.1
            && light_one_actual_pos.0 - light_one_pos.1
                == light_three_actual_pos.0 - light_three_pos.1
        {
            //were done? find id 2026
            let delta_col = light_one_actual_pos.0 - light_one_pos.1;
            let delta_row = light_one_actual_pos.1 - light_one_pos.0;
            let coordinates = grid
                .iter()
                .find_map(|((row, col), light)| {
                    if light.id == target_light {
                        Some((row, col))
                    } else {
                        None
                    }
                })
                .unwrap();
            return format!(
                "{},{}",
                coordinates.1 + delta_col,
                coordinates.0 + delta_row
            );
            // not 14,26 not 26,14
        }
    }

    todo!()
}

fn create_grids(
    lights: &HashMap<usize, (HashSet<usize>, usize)>,
) -> Vec<HashMap<(i32, i32), Light>> {
    // let border = create_border(lights, false);

    // length of a side = border/4 + 1
    //let length_of_side = border.len()/4+1;

    let mut grids = vec![];

    // lets build the border first

    let mut border = create_border(lights, false);
    let length_of_side = border.len() / 4 + 1;
    println!(
        "1. Border: {:?}",
        border.iter().map(|l| l.id).collect::<Vec<_>>()
    );

    // print_grid(&grid);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);

    let mut border = create_border(lights, true);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);
    grids.push(create_border_grid(&border));
    border.rotate_right(length_of_side - 1);

    let mut filled_grids = vec![];
    for grid in grids {
        println!();
        print_grid(&grid);
        let filled_grid = fill_grid(grid, lights);
        println!("----");
        print_grid(&filled_grid);
        filled_grids.push(filled_grid);
    }

    // can now generate all borders, time to fill them and then try to align

    filled_grids
}

fn fill_grid(
    mut grid: HashMap<(i32, i32), Light>,
    lights: &HashMap<usize, (HashSet<usize>, usize)>,
) -> HashMap<(i32, i32), Light> {
    let row_max = *grid.keys().map(|(row, _)| row).max().unwrap();
    let col_max = *grid.keys().map(|(_, col)| col).max().unwrap();

    for row in 0..row_max {
        for col in 0..=col_max {
            let neighbours = [
                grid.get(&(row, col - 1)),
                grid.get(&(row - 1, col)),
                grid.get(&(row, col + 1)),
            ];
            let current_light = grid.get(&(row, col));
            // println!("\tLooking at {:?} at {row},{col}.\t\tneighbours: {:?}", current_light, neighbours.iter().map(|n|n.map(|l|l.id)).collect::<Vec<_>>());
            // println!("\t\tSouth neighbour: {:?}", grid.get(&(row+1, col)).map(|l|l.id));

            //look into changing south neighbour
            if grid.contains_key(&(row + 1, col)) {
                continue;
            }
            let neighbours = neighbours
                .iter()
                .filter_map(|n| n.map(|l| l.id))
                .collect::<Vec<_>>();
            let south_connection = current_light
                .unwrap()
                .connections
                .iter()
                .filter(|c| !neighbours.contains(c))
                .collect::<Vec<_>>();
            // println!("\t\t\tCandidates for south neighbour: {south_connection:?}");
            if south_connection.len() == 1 {
                let new_light = south_connection[0];
                grid.insert(
                    (row + 1, col),
                    Light {
                        id: *new_light,
                        connections: lights[new_light].0.clone(),
                    },
                );
            }
        }
    }

    grid
}

fn print_grid(grid: &HashMap<(i32, i32), Light>) {
    let row_max = *grid.keys().map(|(row, _)| row).max().unwrap();
    let col_max = *grid.keys().map(|(_, col)| col).max().unwrap();
    // if let (Some(row_min), Some(row_max), Some(col_min), Some(col_max)) = grid.keys()
    //     .fold((None, None, None, None),|(row_min, row_max, col_min, col_max), (row, col)|{
    //         (
    //             Some(row_min.unwrap_or(row).min(row)),
    //             Some(row_max.unwrap_or(row).max(row)),
    //             Some(col_min.unwrap_or(col).min(col)),
    //             Some(col_min.unwrap_or(col).min(col)),
    //         )
    // }) {
    //     println!("grid: {grid:?}");
    for row in 0..=row_max {
        for col in 0..=col_max {
            print!("{} ", grid.get(&(row, col)).map_or(0, |l| l.id));
        }
        println!("\n");
    }

    // }
}

#[derive(Debug)]
enum Direction {
    Right,
    Down,
    Left,
    Up,
}

fn create_border_grid(border: &[Light]) -> HashMap<(i32, i32), Light> {
    let length_of_side = border.len() / 4 + 1;
    let mut result = HashMap::new();
    let mut row = 0;
    let mut column = 0;
    let mut steps = 0;
    let mut direction = Right;
    for light in border {
        // println!("Processing {}", light.id);
        result.insert((row, column), light.clone());
        // println!("\tinserted {} at {row} {column}.", light.id);
        steps += 1;
        if (steps > length_of_side - 1 && row == 0) || (steps > length_of_side - 2 && row != 0) {
            direction = match direction {
                Right => Down,
                Down => Left,
                Left => Up,
                Up => Right,
            };
            // println!("\t\tSteps is {steps}, time to go {direction:?}");
            steps = 0;
        }
        match direction {
            Right => {
                column += 1;
            }
            Down => {
                row += 1;
            }
            Left => {
                column -= 1;
            }
            Up => {
                row -= 1;
            }
        }
    }

    result
}

fn create_border(lights: &HashMap<usize, (HashSet<usize>, usize)>, reverse: bool) -> Vec<Light> {
    let mut corners = lights
        .iter()
        .filter_map(|(id, (connections, _))| {
            if connections.len() == 2 {
                Some(id)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    corners.sort_unstable();
    assert_eq!(corners.len(), 4);
    println!("There are {} corners: {corners:?}", corners.len());

    let edge_pieces = lights
        .iter()
        .filter_map(|(id, (connections, layer))| {
            if *layer == 0 {
                Some(Light {
                    id: *id,
                    connections: connections.clone(),
                })
            } else {
                None
            }
        })
        .map(|light| (light.id, light))
        .collect::<HashMap<usize, Light>>();

    // println!("Border pieces: {edge_pieces:?}");
    let mut result = vec![];
    let first_corner = corners[2];
    result.push(edge_pieces[first_corner].clone());
    if reverse {
        result
            .push(edge_pieces[edge_pieces[first_corner].connections.iter().min().unwrap()].clone());
    } else {
        result
            .push(edge_pieces[edge_pieces[first_corner].connections.iter().max().unwrap()].clone());
    }

    loop {
        let head = result.last().unwrap().clone();
        let neck = result[result.len() - 2].clone();
        let next_light = head
            .connections
            .iter()
            .filter(|c| **c != neck.id)
            .find(|c| edge_pieces.contains_key(*c))
            .unwrap_or_else(|| panic!("dead end: {neck:?}->{head:?}"));
        // println!("neck: {} -> head: {}. next: {}", neck.id, head.id, next_light);
        result.push(edge_pieces[next_light].clone());

        if result
            .last()
            .unwrap()
            .connections
            .contains(&result.first().unwrap().id)
        {
            break;
        }
    }
    // todo!("edge: {:?}", result.iter().map(|e| e.id).collect::<Vec<_>>());

    //todo!("Border: {:?}", result.iter().map(|l|l.id).collect::<Vec<_>>());

    result
}

fn add_layers(lights: Vec<Light>) -> HashMap<usize, (HashSet<usize>, usize)> {
    let mut lights: HashMap<usize, (HashSet<usize>, usize)> = lights
        .into_iter()
        .map(|light| (light.id, (HashSet::from_iter(light.connections), 1337)))
        .collect::<HashMap<_, _>>();
    let mut new_connections = Vec::new();
    // make all connections bi-directional
    {
        for (id, (connections, _)) in &lights {
            for connection in connections {
                new_connections.push((*connection, *id));
            }
        }

        for (id, new_connection) in new_connections {
            lights
                .entry(id)
                .or_insert_with(|| (HashSet::new(), 1337))
                .0
                .insert(new_connection);
        }
    }

    // make corners layer zero
    {
        let mut additional_layer_zero = vec![];
        for (connections, layer) in lights.values_mut() {
            if connections.len() == 2 {
                *layer = 0;
                for connection in connections.iter() {
                    additional_layer_zero.push(*connection);
                }
            }
        }

        for additional in additional_layer_zero {
            lights.get_mut(&additional).unwrap().1 = 0;
        }
    }

    //make all 3 connection lights layer 0
    {
        for (connections, layer) in lights.values_mut() {
            if connections.len() == 3 {
                *layer = 0;
            }
        }
    }

    let mut current_layer = 0;
    let mut candidates_for_next_layer = vec![];
    loop {
        // println!("\tWorking on layer {}", current_layer);
        for (connections, layer) in lights.values_mut() {
            if *layer == current_layer {
                for connection in connections.iter() {
                    candidates_for_next_layer.push(*connection);
                }
            }
        }
        // only keep candidates that have no layer
        candidates_for_next_layer.retain(|&id| lights.get(&id).unwrap().1 == 1337);
        if candidates_for_next_layer.is_empty() {
            break;
        }
        current_layer += 1;
        for candidate in &candidates_for_next_layer {
            lights.get_mut(candidate).unwrap().1 = current_layer;
        }
    }
    lights
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_part1() {
        let input = include_str!("../input/2026/day6.txt");
        assert_eq!(part1(input), 1024);
    }

    #[test]
    fn verify_part2() {
        let input = include_str!("../input/2026/day6.txt");
        assert_eq!(part2(input), "34,52".to_string());
    }

    #[test]
    fn part1_provided_example() {
        let result = part1(
            r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#,
        );

        assert_eq!(result, 6)
    }

    #[test]
    fn part2_provided_example() {
        let result = solve_part2(
            r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#,
            (11, 20),
            (10, 22),
            (12, 20),
            7,
        );

        assert_eq!(result, "12,22".to_string())
    }
}
