use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};

fn sol(path: &str, is_part2: bool) -> io::Result<()> {
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);

    let mut map = HashMap::new();

    for line in reader.lines() {
        let number: i32 = line?.trim().parse().unwrap();
        *map.entry(number).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = map.into_iter().collect();
    if is_part2 {
        entries.sort_unstable_by_key(|(_, v)| *v);
    } else {
        entries.sort_unstable_by_key(|(_, v)| Reverse(*v));
    }

    let mut total = 1;

    for i in 0..3 {
        total *= entries[i].0;
    }

    println!("Part{}: Total: {}", if is_part2 { 2 } else { 1 }, total);

    Ok(())
}

fn main() {
    let input = "./d1/input.txt";
    let _ = sol(input, false);
    let _ = sol(input, true);
}
