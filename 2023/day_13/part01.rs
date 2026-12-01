const  FILE_DATA : &str = include_str!("./input.txt");

fn find_reflection(grid :&Vec<Vec<char>>) -> usize
{
    let rows = grid.len();
    let cols = grid[0].len();

    //println!("Rows: {}, Cols: {}", rows, cols);

    for row in 1..rows{

        let mut all_match = true;
        for (t, b) in (0..row).rev().zip(row..rows) {

            let top: Vec<char>  = grid[t].clone();
            let bottom: Vec<char> = grid[b].clone();

            if top != bottom {
                all_match = false;
                break;
            }
        }

        if all_match{
            //println!("Found reflection at row {}", row);
            return row * 100;
        }
    }

    for col in 1..cols{

        let mut all_match = true;
        for (l, r) in (0..col).rev().zip(col..cols) {

            let left : Vec<Vec<char>> = grid.iter().map(|row| row[l]).collect();
            let right : Vec<Vec<char>> = grid.iter().map(|row| row[r]).collect();

            if left != right {
                all_match = false;
                break;
            }
        }
        if all_match{
            //println!("Found reflection at col {}", col);
            return col;
        }
    }

    return 0;
}

fn main()
{
    let begin = std::time::Instant::now();

    let mut grid : Vec<Vec<char>> = Vec::new();

    let mut result = 0;

    for line in FILE_DATA.lines()
    {
        if line == ""
        {
            result += find_reflection(&grid);
            grid.clear();
            continue;
        }
        let mut row : Vec<char> = Vec::new();
        line.chars().for_each(|c| row.push(c));

        grid.push(row);
    }
    if grid.len() > 0
    {
        result += find_reflection(&grid);
    }

    println!("{}", result);
    println!("{:?}", begin.elapsed());
}