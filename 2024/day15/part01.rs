use std::iter;

const FILE_DATA: &str = include_str!("./input.txt");

fn move_in_direction(x: i32, y: i32, direction: char) -> (i32, i32) {
    match direction {
        '^' => (x, y - 1),
        '>' => (x + 1, y),
        'v' => (x, y + 1),
        '<' => (x - 1, y),
        _ => (x, y),
    }
}

fn move_block(x: i32, y: i32, grid: &mut Vec<Vec<char>>, direction: char) -> bool {
    let (new_x, new_y) = move_in_direction(x, y, direction);

    if new_x < 0 || new_y < 0 || new_y as usize >= grid.len() || new_x as usize >= grid[0].len() {
        return false;
    }

    let new_pos_symbol = grid[new_y as usize][new_x as usize];

    if new_pos_symbol == '#' {
        return false; 
    }

    if new_pos_symbol == 'O' {
        while !move_block(new_x, new_y, grid, direction) {
            return false;
        }
    }

    grid[new_y as usize][new_x as usize] = 'O';
    grid[y as usize][x as usize] = '.';
    return true;
}

fn move_player(x: &mut i32, y: &mut i32, grid: &mut Vec<Vec<char>>, direction: char) {
    let (new_x, new_y) = move_in_direction(*x, *y, direction);

    if new_x < 0 || new_y < 0 || new_y as usize >= grid.len() || new_x as usize >= grid[0].len() {
        return;
    }

    let new_pos_symbol = grid[new_y as usize][new_x as usize];

    if new_pos_symbol == '#' {
        return;
    }

    if new_pos_symbol == 'O' {
        if !move_block(new_x, new_y, grid, direction) {
            return; 
        }
    }

    grid[*y as usize][*x as usize] = '.';
    grid[new_y as usize][new_x as usize] = '@';
    *x = new_x;
    *y = new_y;
}

fn print_grid(grid: &Vec<Vec<char>>) {
    println!("-------------------");
    for row in grid {
        println!("{}", row.iter().collect::<String>());
    }
    println!("-------------------");
}

fn main() {
    let start = std::time::Instant::now();

    let parts: Vec<&str> = FILE_DATA.split("\r\n\r\n").map(|x| x.trim()).collect();

    let mut grid = parts[0].lines().map(|x| x.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
    let sequence: Vec<char> = parts[1].lines().flat_map(|line| line.chars()).collect();

    let starting_point = grid.iter().enumerate().find_map(|(y, row)| row.iter().position(|&x| x == '@').map(|x| (x as i32, y as i32))).unwrap();

    let (mut x, mut y) = starting_point;

    for direction in sequence {
        move_player(&mut x, &mut y, &mut grid, direction);
    }

    //print_grid(&grid);


    let sum: i32 = grid.iter()
    .enumerate()
    .map(|(y, row)| {
        row.iter()
            .enumerate()
            .filter_map(|(x, &c)| if c == 'O' { Some((x, c)) } else { None })
            .fold(0, |acc, (x, _)| acc + y as i32 * 100 + x as i32)
    })
    .sum();

    println!("Time: {}us", start.elapsed().as_micros());
    println!("Sum {}", sum);
}
