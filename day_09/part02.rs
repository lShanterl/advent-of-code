use std::{collections::HashMap, thread::current, cmp::{max, min}};

const  FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let begin = std::time::Instant::now();

    let mut block : Vec<Vec<i32>> = Vec::new();
    let mut history : i32 = 0;

    for line in FILE_DATA.lines()
    {
        let values = line.split_whitespace().map(|x| x.parse::<i32>().unwrap()).rev().collect::<Vec<i32>>();
        
        block.clear();
        block.push(values);

        let mut i = 0;

        while !block.last().unwrap().iter().all(|&x| x == 0)
        {
            let data : Vec<i32> = block[i].windows(2).map(|x| (x[1] - x[0])).collect();
            //println!("{:?}", data);
            block.push(data);
            i += 1;
        }

        block.reverse();

        history += block.iter().fold(0, |acc, x| acc + x.last().unwrap_or(&0));
    }

    println!("Part 2: {}", history);
    println!("{:?}", begin.elapsed());
}