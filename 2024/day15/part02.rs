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

fn move_block_horizontally(x: i32, y: i32, grid: &mut Vec<Vec<char>>, direction: char) -> bool {
    let (new_x, new_y) = move_in_direction(x, y, direction);

    if new_x < 0 || new_y < 0 || new_y as usize >= grid.len() || new_x as usize >= grid[0].len() || grid[new_y as usize][new_x as usize] == '#' {
        return false;
    }

    let current_pos_symbol = grid[y as usize][x as usize];
    let opposite_pos_symbol = match current_pos_symbol {
        '[' => ']',
        ']' => '[',
        _ => '.',
    };

    let new_pos_symbol = grid[new_y as usize][new_x as usize];

    if new_pos_symbol == '#' {
        return false;
    }

    if new_pos_symbol == '[' || new_pos_symbol == ']' {
        while !move_block_horizontally(new_x, new_y, grid, direction) {
            return false;
        }
    }

    grid[new_y as usize][new_x as usize] = current_pos_symbol;
    grid[y as usize][x as usize] = '.';

    true
}

#[derive(Debug)]
struct Box {
    start: (i32, i32),
    end: (i32, i32),
}

fn get_box(x: i32, y: i32, grid: &Vec<Vec<char>>) -> Box {
    let symbol = grid[y as usize][x as usize];

    let (start, end) = if symbol == '[' {
        ((x, y), (x + 1, y))
    } else {
        ((x - 1, y), (x, y))
    };

    Box {
        start,
        end,
    }
}

fn can_box_move(bx: &Box, grid: &mut Vec<Vec<char>>, direction: char ) -> bool {
    move_block_vertically(bx, &mut grid.clone(), direction)
}

fn move_block_vertically(bx: &Box, grid: &mut Vec<Vec<char>>, direction: char) -> bool {
    let (new_x_start, new_y_start) = move_in_direction(bx.start.0, bx.start.1, direction);
    let (new_x_end, new_y_end) = move_in_direction(bx.end.0, bx.end.1, direction);

    if new_x_start < 0 || new_y_start < 0 || new_y_start as usize >= grid.len() || new_x_start as usize >= grid[0].len() {
        return false;
    }

    let (new_pos_symbol_start, new_pos_symbol_end) = (grid[new_y_start as usize][new_x_start as usize], grid[new_y_end as usize][new_x_end as usize]);

    if new_pos_symbol_start == '#' || new_pos_symbol_end == '#' {
        return false;
    }

    let mut boxes: Vec<Box> = vec![];

    if new_pos_symbol_end == '[' {
        let bx = get_box(new_x_end, new_y_end, grid);
        boxes.push(bx);
    }
    if new_pos_symbol_start == ']' {
        let bx = get_box(new_x_start, new_y_start, grid);
        boxes.push(bx);
    }

    //println!("len: {}", boxes.len());

    for bx in boxes.iter() {
        if !can_box_move(bx, grid, direction) {
            return false;
        }
    }
    for bx in boxes.iter() {
        if !move_block_vertically(bx, grid, direction) {
            return false;
        }
    }

    if new_pos_symbol_start == '[' && new_pos_symbol_end == ']' {
        let bx = get_box(new_x_start, new_y_start, grid);
        if grid[bx.start.1 as usize][bx.start.0 as usize] == '#' || grid[bx.end.1 as usize][bx.end.0 as usize] == '#' {
            return false;
        }
        while !move_block_vertically(&bx, grid, direction) {
            return false;
        }
    }

    grid[new_y_start as usize][new_x_start as usize] = '[';
    grid[new_y_end as usize][new_x_end as usize] = ']';
    grid[bx.start.1 as usize][bx.start.0 as usize] = '.';
    grid[bx.end.1 as usize][bx.end.0 as usize] = '.';

    true
}

fn move_player(x: &mut i32, y: &mut i32, grid: &mut Vec<Vec<char>>, direction: char) {
    let (new_x, new_y) = move_in_direction(*x, *y, direction);

    if new_x < 0 || new_y < 0 || new_y as usize >= grid.len() || new_x as usize >= grid[0].len() || grid[new_y as usize][new_x as usize] == '#' {
        return;
    }

    let new_pos_symbol = grid[new_y as usize][new_x as usize];

    if new_pos_symbol == '[' || new_pos_symbol == ']' {
        if direction == '<' || direction == '>' {
            if !move_block_horizontally(new_x, new_y, grid, direction) {
                return;
            }
        } else if direction == '^' || direction == 'v' {
            let bx = get_box(new_x, new_y, grid);
            if !move_block_vertically(&bx, grid, direction) {
                return;
            }
        }
    }

    grid[*y as usize][*x as usize] = '.';
    grid[new_y as usize][new_x as usize] = '@';
    *x = new_x;
    *y = new_y;

    //print_grid(grid);
}

fn print_grid(grid: &Vec<Vec<char>>) {
    println!("-------------------");
    for row in grid {
        println!("{}", row.iter().collect::<String>());
    }
    println!("-------------------");
}

fn stretch_grid(grid: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut new_grid = vec![vec!['.'; grid[0].len() * 2]; grid.len()];

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let (left, right) = match grid[y][x] {
                '#' => ('#', '#'),
                '@' => ('@', '.'),
                'O' => ('[', ']'),
                _ => ('.', '.'),
            };
            new_grid[y][x * 2] = left;
            new_grid[y][x * 2 + 1] = right;
        }
    }
    new_grid
}

fn main() {
    let start = std::time::Instant::now();

    let parts: Vec<&str> = FILE_DATA.split("\r\n\r\n").map(|x| x.trim()).collect();

    let mut grid = stretch_grid(&parts[0].lines().map(|x| x.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>());
    let sequence: Vec<char> = parts[1].lines().flat_map(|line| line.chars()).collect();

    let starting_point = grid.iter().enumerate().find_map(|(y, row)| row.iter().position(|&x| x == '@').map(|x| (x as i32, y as i32))).unwrap();

    let (mut x, mut y) = starting_point;

    //print_grid(&grid);

    for direction in sequence {
        //println!("Direction: {}", direction);
        move_player(&mut x, &mut y, &mut grid, direction);
    }

    //print_grid(&grid);

    let sum: i32 = grid.iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(x, &c)| if c == '[' { Some((x, c)) } else { None })
                .fold(0, |acc, (x, _)| acc + y as i32 * 100 + x as i32)
        })
        .sum();

    println!("Time: {}us", start.elapsed().as_micros());
    println!("Sum {}", sum);
}
