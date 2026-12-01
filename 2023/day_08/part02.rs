use std::{collections::HashMap, thread::current, cmp::{max, min}};
use num::integer::lcm;

const  FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let begin = std::time::Instant::now();
    let sequence = FILE_DATA.lines().nth(0).unwrap_or("");
    let mut paths : HashMap<&str,(&str,&str)> = HashMap::new();

    let mut start_values : Vec<&str> = Vec::new();

    for line in FILE_DATA.lines().skip(2)
    {
        let value = line.split(" ").nth(0).unwrap_or("");

        let left = line.split(" ").nth(2).unwrap_or("").strip_prefix('(').unwrap_or("").strip_suffix(',').unwrap_or("");
        let right = line.split(" ").nth(3).unwrap_or("").strip_suffix(')').unwrap_or("");

        if value.ends_with('A'){
            start_values.push(value);
        }

        paths.insert(value,(left,right));
    }

    let mut sequence_num = 0;

    let mut steps_arr : Vec<u128> = Vec::new();

    for mut value in start_values.iter(){

        let mut steps = 0;

        while !value.ends_with('Z'){

            steps += 1;
        
            let c = sequence.chars().nth(sequence_num).unwrap();
            sequence_num += 1;
    
            if sequence_num >= sequence.len(){
                sequence_num = 0;
            }
    
            value = paths.get(value).and_then(|(left,right)| {
                if c == 'L'{
                    Some(left)
                }else{
                    Some(right)
                }
            }).unwrap_or(&"");

        }
        steps_arr.push(steps);

        sequence_num = 0;
    }
    println!("{:?}",steps_arr);

    let result: u128 = steps_arr.iter().fold( 1, |x, &y| lcm(x,y));

    println!("Result: {}", result);
    println!("{:?}", begin.elapsed());
}