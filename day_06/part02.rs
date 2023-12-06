
const FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let time_start = std::time::Instant::now();

    let data : Vec<Vec<usize>> = FILE_DATA.lines().map(|line| {
        line.split(':').nth(1).unwrap().split_whitespace().map(|n| n.parse::<usize>().unwrap()).collect()
    }).collect();

    let time : &str = &data[0].iter().map(|n| n.to_string()).collect::<Vec<String>>().join("");
    let distance : &str = &data[1].iter().map(|n| n.to_string()).collect::<Vec<String>>().join("");
    
    let time : f64 = time.parse::<f64>().unwrap();
    let dist : f64 = distance.parse::<f64>().unwrap();

    let delta_sqrt: f64 = ((time * time) - (4 as f64 * dist)).sqrt();

    let x1 : f64 = (time + delta_sqrt) / 2.0;
    let x2 : f64 = (time - delta_sqrt) / 2.0;

    let x1: i64 = x1.ceil() as i64;
    let x2: i64 = x2.floor() as i64;

    let unique_ways : i64 = x1 - x2 - 1;

    println!("{}",unique_ways);
    println!("{:?}",time_start.elapsed());
}