use std::fs::File;
use std::io::{self, BufRead};

fn parse(lines: &[String]) -> (String, usize, usize) {
    let seed = lines[0].trim_prefix("Seed: ").to_string();
    let start = lines[1]
        .trim_prefix("Password start: ")
        .parse::<usize>()
        .unwrap();
    let len = lines[2]
        .trim_prefix("Password length: ")
        .parse::<usize>()
        .unwrap();

    (seed, start, len)
}

fn get_password(seed: &str, start: usize, len: usize) -> String {
    let mut password = vec![' '; len];

    let seed_len = seed.len();
    for index in 0..len {
        let mut target_index = start - 1 + index;

        while target_index >= seed_len {
            let n_iter =
                ((((1 + 8 * (target_index - seed_len + 1)) as f32).sqrt() - 1.0) / 2.0).ceil() as usize;
            let prev_len = seed_len + (n_iter * (n_iter - 1) / 2);
            let offset = target_index - prev_len;
            target_index = 2 * n_iter - 2 - offset;
        }

        password[index] = seed.chars().nth(target_index).unwrap();
    }

    return password.iter().collect();
}

fn main() -> io::Result<()> {
    let input = "./d8/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let lines = reader.lines().map(|l| l.unwrap()).collect::<Vec<String>>();
    let (seed, start, len) = parse(&lines);

    println!("Part 1: {}", get_password(&seed, start, len));
    println!("Part 2: {}", get_password(&seed, start + 100000000000000, len));

    Ok(())
}
