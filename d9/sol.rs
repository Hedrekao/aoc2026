use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};

const TOP: (isize, isize) = (-1, 0);
const BOTTOM: (isize, isize) = (1, 0);
const LEFT: (isize, isize) = (0, -1);
const RIGHT: (isize, isize) = (0, 1);


fn part1(grid: &mut [Vec<char>]) {
    let mut evolved = true;
    let mut changes = Vec::new();

    while evolved {
        evolved = evolve(grid, &mut changes).expect("no valid pipe layout found");
    }
}

fn part2(grid: &mut [Vec<char>]) {
    let mut evolved = true;
    let mut changes = Vec::new();

    // initial evolution up until no more changes occur it is expected to fail as we run out of
    // options
    while evolved {
        evolved = evolve(grid, &mut changes).expect("no valid pipe layout found");
    }

    let mut options_map: HashMap<(usize, usize), Vec<char>> = HashMap::new();

    // initial pass to find all options for each empty cell
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] != '.' {
                continue;
            }

            let entry = options_map.entry((i, j)).or_insert_with(Vec::new);
            update_options(grid, i, j, entry);
        }
    }

    changes.clear();
    // pipe count is just used when checking if a closed loop is valid, so we can ignore the empty cells
    let full_loop_length = grid.iter().flatten().filter(|&&pipe| pipe != '#').count();

    assert!(
        try_options(grid, &mut options_map, &mut changes, full_loop_length),
        "no connected pipe layout found"
    );
}

fn connections(pipe: char) -> &'static [(isize, isize)] {
    match pipe {
        '|' => &[TOP, BOTTOM],
        '-' => &[LEFT, RIGHT],
        'F' => &[BOTTOM, RIGHT],
        '7' => &[BOTTOM, LEFT],
        'L' => &[TOP, RIGHT],
        'J' => &[TOP, LEFT],
        _ => &[],
    }
}

fn update_options(grid: &[Vec<char>], i: usize, j: usize, options: &mut Vec<char>) {
    options.clear();

    let is_top_blocked = i == 0 || matches!(grid[i - 1][j], '#' | 'J' | 'L' | '-');
    let is_bottom_blocked = i == grid.len() - 1 || matches!(grid[i + 1][j], '#' | 'F' | '7' | '-');
    let is_left_blocked = j == 0 || matches!(grid[i][j - 1], '#' | 'J' | '7' | '|');
    let is_right_blocked =
        j == grid[i].len() - 1 || matches!(grid[i][j + 1], '#' | 'F' | 'L' | '|');

    let is_top_required = !is_top_blocked && matches!(grid[i - 1][j], '|' | 'F' | '7');
    let is_bottom_required = !is_bottom_blocked && matches!(grid[i + 1][j], '|' | 'L' | 'J');
    let is_left_required = !is_left_blocked && matches!(grid[i][j - 1], '-' | 'F' | 'L');
    let is_right_required = !is_right_blocked && matches!(grid[i][j + 1], '-' | '7' | 'J');

    // both ends must be open, and no required connection can be left out
    if !is_top_blocked && !is_bottom_blocked && !is_left_required && !is_right_required {
        options.push('|');
    }

    if !is_left_blocked && !is_right_blocked && !is_top_required && !is_bottom_required {
        options.push('-');
    }

    if !is_bottom_blocked && !is_right_blocked && !is_top_required && !is_left_required {
        options.push('F');
    }

    if !is_bottom_blocked && !is_left_blocked && !is_top_required && !is_right_required {
        options.push('7');
    }

    if !is_top_blocked && !is_right_blocked && !is_bottom_required && !is_left_required {
        options.push('L');
    }

    if !is_top_blocked && !is_left_blocked && !is_bottom_required && !is_right_required {
        options.push('J');
    }
}

fn try_options(
    grid: &mut [Vec<char>],
    options_map: &mut HashMap<(usize, usize), Vec<char>>,
    changes: &mut Vec<(usize, usize)>,
    full_loop_length: usize,
) -> bool {
    let checkpoint = changes.len();
    let mut evolved = true;

    while evolved {
        let Ok(changed) = evolve(grid, changes) else {
            return false;
        };
        evolved = changed;
    }

    for (&(i, j), options) in options_map.iter_mut() {
        if grid[i][j] != '.' {
            continue;
        }

        update_options(grid, i, j, options);
    }

    for &(i, j) in &changes[checkpoint..] {
        if !path_is_valid(grid, (i, j), full_loop_length) {
            return false;
        }
    }

    let next = options_map
        .iter()
        .filter(|&(&(i, j), _)| grid[i][j] == '.')
        .min_by_key(|&(&(i, j), options)| (options.len(), i, j));

    let Some((&(i, j), _)) = next else {
        return all_connected(grid);
    };

    // keep this cell's options while deeper calls refresh the rest
    let options = options_map.remove(&(i, j)).unwrap();
    for &pipe in &options {
        let checkpoint = changes.len();
        grid[i][j] = pipe;
        changes.push((i, j));

        if path_is_valid(grid, (i, j), full_loop_length)
            && try_options(grid, options_map, changes, full_loop_length)
        {
            return true;
        }

        // undo this guess and its forced cells before trying the next option
        for (i, j) in changes.drain(checkpoint..) {
            grid[i][j] = '.';
        }
    }

    options_map.insert((i, j), options);
    false
}


fn all_connected(grid: &[Vec<char>]) -> bool {
    let mut start = None;
    let mut full_loop_length = 0;

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == '.' {
                return false;
            }

            if grid[i][j] == '#' {
                continue;
            }

            start = Some((i, j));
            full_loop_length += 1;
        }
    }

    let Some(start) = start else {
        return false;
    };

    path_is_valid(grid, start, full_loop_length)
}

fn path_is_valid(grid: &[Vec<char>], start: (usize, usize), full_loop_length: usize) -> bool {
    let mut previous = start;
    let mut current = start;

    for visited in 1..=full_loop_length {
        let (i, j) = current;
        let next = connections(grid[i][j]).iter().find_map(|&(di, dj)| {
            let next = ((i as isize + di) as usize, (j as isize + dj) as usize);
            (next != previous).then_some((next, di, dj))
        });
        let Some((next, di, dj)) = next else {
            return false;
        };
        let Some(&pipe) = grid.get(next.0).and_then(|row| row.get(next.1)) else {
            return false;
        };

        if pipe == '.' {
            return true;
        }

        if !connections(pipe).contains(&(-di, -dj)) {
            return false;
        }

        if next == start {
            return visited == full_loop_length;
        }

        previous = current;
        current = next;
    }

    false
}

fn evolve(grid: &mut [Vec<char>], changes: &mut Vec<(usize, usize)>) -> Result<bool, ()> {
    let mut evolved = false;
    let mut options = Vec::new();

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] != '.' {
                continue;
            }

            update_options(grid, i, j, &mut options);
            if options.is_empty() {
                return Err(());
            }

            if options.len() != 1 {
                continue;
            }

            grid[i][j] = options[0];
            changes.push((i, j));
            evolved = true;
        }
    }

    Ok(evolved)
}

fn score(grid: &[Vec<char>]) -> usize {
    let mut total = 0;

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            let pos_multiplier = 1 + i + 1000 * j;
            match cell {
                '|' => total += 2 * pos_multiplier,
                '-' => total += 3 * pos_multiplier,
                'F' => total += 5 * pos_multiplier,
                '7' => total += 7 * pos_multiplier,
                'L' => total += 11 * pos_multiplier,
                'J' => total += 13 * pos_multiplier,
                _ => {}
            }
        }
    }

    total
}

fn main() -> io::Result<()> {
    let input = "./d9/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let mut grid: Vec<Vec<char>> = reader
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    part1(&mut grid);
    println!("Part 1: {}", score(&grid));

    part2(&mut grid);
    println!("Part 2: {}", score(&grid));

    Ok(())
}
