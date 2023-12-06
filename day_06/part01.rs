use std::cmp::min;

const FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let start = std::time::Instant::now();

    let data : Vec<Vec<usize>> = FILE_DATA.lines().map(|line| {
        line.split(':').nth(1).unwrap().split_whitespace().map(|n| n.parse::<usize>().unwrap()).collect()
    }).collect();

    let time : &Vec<usize> = &data[0];
    let distance : &Vec<usize> = &data[1];
    
    let mut result : i64 = 1;

    for i in 0..time.len()
    {
        let mut unique_ways : i64 = 0;


        let delta_sqrt: f64 = ((time[i] as f64 * time[i] as f64) - (4 as f64 * distance[i] as f64)).sqrt();
        let x1 : f64 = (time[i] as f64 + delta_sqrt) / 2.0;
        let x2 : f64 = (time[i] as f64 - delta_sqrt) / 2.0;
        let x1: i64 = x1.ceil() as i64;
        let x2: i64 = x2.floor() as i64;

        unique_ways += x1 - x2 - 1;

        result *= unique_ways;
    }

    println!("{:?}",result);
    println!("{:?}",start.elapsed());
}