use std::fs::File;
use std::io::{self, BufRead};

#[derive(Debug)]
enum Cond {
    Gt(isize),
    Lt(isize),
}

#[derive(Debug)]
enum Op {
    Add(isize),
    Sub(isize),
    If(Cond, Box<Op>),
}

type Interval = (isize, isize);

fn parse_binop(op_str: &str) -> Op {
    if op_str.contains("acc +") {
        let value = op_str
            .trim_prefix("acc = acc + ")
            .trim()
            .parse::<isize>()
            .unwrap();
        Op::Add(value)
    } else if op_str.contains("- acc") {
        let value = op_str
            .trim_prefix("acc = ")
            .trim_suffix(" - acc")
            .trim()
            .parse::<isize>()
            .unwrap();
        Op::Sub(value)
    } else {
        panic!("Unknown operation: {}", op_str);
    }
}

fn parse(lines: &[String]) -> Vec<Op> {
    let mut ops = Vec::new();

    for line in lines {
        if line.contains("if") {
            let (op_str, cond_str) = line.split_once(" if acc ").unwrap();

            let op = parse_binop(op_str);

            if cond_str.contains(">") {
                let value = cond_str
                    .trim_start_matches("> ")
                    .trim()
                    .parse::<isize>()
                    .unwrap();
                ops.push(Op::If(Cond::Gt(value), Box::new(op)));
            } else if cond_str.contains("<") {
                let value = cond_str
                    .trim_start_matches("< ")
                    .trim()
                    .parse::<isize>()
                    .unwrap();
                ops.push(Op::If(Cond::Lt(value), Box::new(op)));
            } else {
                panic!("Unknown condition: {}", cond_str);
            }
        } else {
            let op = parse_binop(line);
            ops.push(op);
        }
    }

    ops
}

fn part1(ops: &[Op]) -> isize {
    let mut acc = 2026;

    for op in ops {
        match op {
            Op::Add(value) => acc += value,
            Op::Sub(value) => acc = value - acc,
            Op::If(cond, inner_op) => {
                let condition_met = match cond {
                    Cond::Gt(value) => acc > *value,
                    Cond::Lt(value) => acc < *value,
                };

                if condition_met {
                    match **inner_op {
                        Op::Add(inner_value) => acc += inner_value,
                        Op::Sub(inner_value) => acc = inner_value - acc,
                        _ => panic!("Nested conditions are not supported"),
                    }
                }
            }
        }
    }

    acc
}

fn part2(ops: &[Op]) -> usize {
    count_possibilites(ops, 2026)
}


fn count_possibilites(ops: &[Op], acc: isize) -> usize {
    let mut current: Vec<Interval> = vec![(acc, acc)];
    let mut next: Vec<Interval> = Vec::new();

    for op in ops.iter().rev() {
        next.clear();

        for &(lo, hi) in &current {
            match op {
                Op::Add(value) => {
                    next.push((lo - value, hi - value));
                }
                Op::Sub(value) => {
                    next.push((value - hi, value - lo));
                }
                Op::If(cond, inner_op) => {
                    // assume the condition was true.
                    let (prev_lo, prev_hi) = match inner_op.as_ref() {
                        Op::Add(value) => (lo - value, hi - value),
                        Op::Sub(value) => (value - hi, value - lo),
                        Op::If(..) => unreachable!(),
                    };

                    let (true_lo, true_hi) = match cond {
                        Cond::Gt(value) => (prev_lo.max(value + 1), prev_hi),
                        Cond::Lt(value) => (prev_lo, prev_hi.min(value - 1)),
                    };

                    if true_lo <= true_hi {
                        next.push((true_lo, true_hi));
                    }

                    // assume the condition was false.
                    let (false_lo, false_hi) = match cond {
                        Cond::Gt(value) => (lo, hi.min(*value)),
                        Cond::Lt(value) => (lo.max(*value), hi),
                    };

                    if false_lo <= false_hi {
                        next.push((false_lo, false_hi));
                    }
                }
            }
        }

        next.sort_unstable();

        current.clear();

        // merging overlapping intervals
        for &(lo, hi) in &next {
            if let Some(last) = current.last_mut() {
                if lo <= last.1.saturating_add(1) {
                    last.1 = last.1.max(hi);
                    continue;
                }
            }

            current.push((lo, hi));
        }
    }

    current
        .iter()
        .map(|&(lo, hi)| (hi - lo + 1) as usize)
        .sum()
}


fn main() -> io::Result<()> {
    let input = "./d11/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let lines = reader
        .lines()
        .map(|line| line.unwrap())
        .collect::<Vec<String>>();

    let ops = parse(&lines);

    println!("Part 1: {}", part1(&ops));
    println!("Part 2: {}", part2(&ops));

    Ok(())
}
