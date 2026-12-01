use std::cmp::min;

const FILE_DATA : &str = include_str!("./input.txt");

// destination source length

fn main()
{
    let start = std::time::Instant::now();
    let seeds : Vec<usize> = FILE_DATA.lines().nth(0).unwrap_or("").split(':').nth(1).unwrap_or("").split_whitespace().filter_map(|n| n.parse().ok()).collect();

    //println!("{:?}",seeds);

    let mut ranges : Vec<Vec<(usize, usize, usize)>> = Vec::new();
    let mut current_map : usize = 0;

    for line in FILE_DATA.lines().skip(1)
    {
        if line.is_empty()
        {
            continue;
        }
        if !line.chars().next().unwrap_or('n').is_numeric()
        {
            current_map +=1;
            ranges.push(vec![]);
        }
        else
        {
            let numbers : Vec<usize> = line.split_whitespace().filter_map(|n| n.parse().ok()).collect();
            ranges[current_map - 1].push((numbers[0],numbers[1],numbers[2]));
        }
    }

    let mut smallest_num : usize = std::usize::MAX;

     for i in (0..seeds.len()).step_by(2)
     {
         println!("seed");
         let mut number : usize = seeds[i];
         //println!("{}", number);
         for j in 0..seeds[i + 1] - 1
         {
             let mut current_map = 0;

             let mut curr_num : usize = number + j + 1;
             for map in ranges.iter()
             {
                 for range in map.iter()
                 {
                     if curr_num >= range.1 && curr_num <= range.1 + range.2 - 1{
                         curr_num = range.0 + (curr_num - range.1);
                         break;
                     }
                 }

                 if current_map == ranges.len() - 1
                 {
                     smallest_num = min(smallest_num, curr_num);
                 }
                 current_map += 1;
             }
         }
     }

    //println!("{:?}", ranges);

    println!("{}",smallest_num);
    println!("{:?}",start.elapsed());

    
}