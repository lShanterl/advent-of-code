const  FILE_DATA : &str = include_str!("./input.txt");
fn main()
{
    let begin = std::time::Instant::now();

    let mut galaxies : Vec<(usize,usize)> = Vec::new();

    let map : Vec<&str> = FILE_DATA.lines().collect();

    let mut empty_horizontal : usize = 0;
    let mut empty_vertical : Vec<usize> = Vec::new();

    let mut is_empty_horizontal : bool;

    let mut current_vertical_value : usize = 0;

    for i in 0..map.len()
    {
        let mut is_empty_vertical : bool = true;
        for j in 0..map.len()
        {
            if map[j].chars().nth(i).unwrap() == '#'
            {
                is_empty_vertical = false;
                break;
            }
        }

        if is_empty_vertical
        {
            current_vertical_value += 999999 ;
        }
        empty_vertical.push(current_vertical_value);
    }

    for (i, row) in map.iter().enumerate()
    {
        is_empty_horizontal = false;
        if !row.contains('#')
        {
            empty_horizontal += 999999 ;
            is_empty_horizontal = true;
        }

        if !is_empty_horizontal
        {
            for(j, c) in row.chars().enumerate()
            {
                if c == '#'
                {
                    galaxies.push((i + empty_horizontal, j + empty_vertical[j]));
                }
            }
        }
    }

    let mut result : usize = 0;

    for i in 0..galaxies.len()
    {
        for j in 0..galaxies.len()
        {
            if i != j
            {
                let x = (galaxies[i].0 as i32 - galaxies[j].0 as i32).abs() as usize;
                let y = (galaxies[i].1 as i32 - galaxies[j].1 as i32).abs() as usize;
                
                result += x + y;
            }
        }
    }

    println!("Result: {}", result / 2);

    println!("{:?}", begin.elapsed());
}