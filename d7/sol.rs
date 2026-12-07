use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use z3::{Solver, SatResult, ast::Real};

type LocationID<'a> = &'a str;

#[derive(Debug, Clone, Copy)]
enum Location<'a> {
    At(i64, i64),
    From(LocationID<'a>, i64, i64),
    Between(LocationID<'a>, LocationID<'a>),
}

struct Point {
    x: Real,
    y: Real,
}

impl Point {
    fn new(id: &str) -> Self {
        Self {
            x: Real::new_const(format!("{id}_x")),
            y: Real::new_const(format!("{id}_y")),
        }
    }
}

fn parse<'a>(lines: &'a [String], solver: &Solver) -> HashMap<LocationID<'a>, Location<'a>> {
    let mut map: HashMap<LocationID, Location> = HashMap::new();

    for line in lines {
        let (location_id, mut rest) = line.split_once(" is ").unwrap();
        rest = rest.trim();

        let p = Point::new(location_id);

        if rest.contains("from") {
            let (coords, from_str) = rest.split_once(" from ").unwrap();
            let (x_str, y_str) = coords.split_once(",").unwrap();
            let  x = x_str.parse::<i64>().unwrap();
            let  y = y_str.parse::<i64>().unwrap();

            // part 1
            map.insert(location_id, Location::From(from_str, x, y));

            // part 2
            let from = Point::new(from_str);
            solver.assert(p.x.eq(&from.x + Real::from_rational(x, 1)));
            solver.assert(p.y.eq(&from.y + Real::from_rational(y, 1)));
        } else if rest.contains("between") {
            rest = rest.strip_prefix("between ").unwrap();
            let (first_id, second_id) = rest.split_once(" and ").unwrap();
            // part 1
            map.insert(location_id, Location::Between(first_id, second_id));

            // part 2
            let a = Point::new(first_id);
            let b = Point::new(second_id);

            let two = Real::from_rational(2, 1);

            solver.assert(p.x.eq((&a.x + &b.x) / &two));
            solver.assert(p.y.eq((&a.y + &b.y) / &two));
        } else {
            rest = rest.strip_prefix("at ").unwrap();
            let (x_str, y_str) = rest.split_once(",").unwrap();
            let x = x_str.parse::<i64>().unwrap();
            let y = y_str.parse::<i64>().unwrap();
            // part 1
            map.insert(location_id, Location::At(x, y));

            // part 2
            solver.assert(p.x.eq(Real::from_rational(x, 1)));
            solver.assert(p.y.eq(Real::from_rational(y, 1)));
        }
    }

    map
}



fn resolve(location_id: LocationID, map: &HashMap<LocationID, Location>) -> (i64, i64) {
    match map[location_id] {
        Location::At(x, y) => (x, y),
        Location::From(from_id, dx, dy) => {
            let (from_x, from_y) = resolve(from_id, map);
            (from_x + dx, from_y + dy)
        }
        Location::Between(first_id, second_id) => {
            let (first_x, first_y) = resolve(first_id, map);
            let (second_x, second_y) = resolve(second_id, map);
            ((first_x + second_x) / 2, (first_y + second_y) / 2)
        }
    }
}



fn main() -> io::Result<()> {
    let input = "./d7/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let lines = reader.lines().map(|l| l.unwrap()).collect::<Vec<String>>();
    let solver = Solver::new();
    let map = parse(&lines, &solver);

    println!("Part 1: {:?}", resolve("SHOVEL", &map));

    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();
            let shovel = Point::new("X");
            let x = model.eval(&shovel.x, true).unwrap();
            let y = model.eval(&shovel.y, true).unwrap();
            println!("Part 2: ({}, {})", x, y);
        }
        SatResult::Unsat => {
            println!("No solution found.");
        }
        SatResult::Unknown => {
            println!("Solver returned unknown.");
        }
    }


    Ok(())
}
