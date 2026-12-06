use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn parse(line: &str) -> Vec<Button> {
    let mut buttons = Vec::new();

    for button_str in line.split_whitespace() {
        if button_str.starts_with('[') && button_str.ends_with(']') {
            let inner = &button_str[1..button_str.len() - 1];
            if inner.starts_with('*') {
                let num = inner[1..].parse::<usize>().unwrap();
                buttons.push(Button::Multiply(num));
            } else if inner.starts_with('/') {
                let num = inner[1..].parse::<usize>().unwrap();
                buttons.push(Button::Divide(num));
            } else if inner.contains("->") {
                let parts: Vec<&str> = inner.split("->").collect();
                let from = parts[0].parse::<usize>().unwrap();
                let to = parts[1].parse::<usize>().unwrap();
                buttons.push(Button::Replace(from, to));
            } else if inner == "oct" {
                buttons.push(Button::Octal);
            } else if inner == "bksp" {
                buttons.push(Button::Backspace);
            } else {
                let num = inner.parse::<usize>().unwrap();
                buttons.push(Button::Append(num));
            }
        }
    }

    buttons
}

fn apply_button(num: usize, button: Button) -> usize {
    return match button {
        Button::Append(digit) => {
            if num == 0 {
                digit
            } else {
                num * 10 + digit
            }
        }
        Button::Multiply(factor) => num * factor,
        Button::Divide(divisor) => num / divisor,
        Button::Replace(from, to) => {
            let mut digits: Vec<usize> = num
                .to_string()
                .chars()
                .map(|c| c.to_digit(10).unwrap() as usize)
                .collect();
            for d in digits.iter_mut() {
                if *d == from {
                    *d = to;
                }
            }
            digits.iter().fold(0, |acc, &d| acc * 10 + d)
        }
        Button::Octal => {
            let mut octal = 0;
            let mut base = 1;
            let mut n = num;
            while n > 0 {
                octal += (n % 8) * base;
                n /= 8;
                base *= 10;
            }
            octal
        }
        Button::Backspace => num / 10,
    };
}

fn solve(buttons: &[Button], is_part2: bool) -> usize {
    let mut visited: HashSet<usize> = HashSet::new();
    visited.insert(0);


    let mut frontier: HashSet<usize> = HashSet::new();
    frontier.insert(0);

    if is_part2 {
        while !frontier.is_empty() {
            let mut new_frontier: HashSet<usize> = HashSet::new();

            for &num in &frontier {
                for &button in buttons {
                    let new_num = apply_button(num, button);
                    if new_num <= 9999 && !visited.contains(&new_num) {
                        visited.insert(new_num);
                        new_frontier.insert(new_num);
                    }
                }
            }

            frontier = new_frontier;
        }
    } else {
        for _ in 0..3 {
            let mut new_frontier: HashSet<usize> = HashSet::new();

            for &num in &frontier {
                for &button in buttons {
                    let new_num = apply_button(num, button);
                    if !visited.contains(&new_num) {
                        visited.insert(new_num);
                        new_frontier.insert(new_num);
                    }
                }
            }

            frontier = new_frontier;
        }
    }

    return visited.iter().sum::<usize>();
}

fn main() -> io::Result<()> {
    let input = "./d5/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let line = reader.lines().next().unwrap().unwrap();
    let buttons = parse(&line);

    println!("Part 1: {}", solve(&buttons, false));
    println!("Part 2: {}", solve(&buttons, true));

    Ok(())
}
