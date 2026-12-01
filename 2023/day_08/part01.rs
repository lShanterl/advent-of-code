use std::{collections::HashMap, thread::current};



const  FILE_DATA : &str = include_str!("./input.txt");


fn main()
{
    let begin = std::time::Instant::now();
    let sequence = FILE_DATA.lines().nth(0).unwrap_or("");
    let mut paths : HashMap<&str,(&str,&str)> = HashMap::new();

    for line in FILE_DATA.lines().skip(2)
    {
        let value = line.split(" ").nth(0).unwrap_or("");

        let left = line.split(" ").nth(2).unwrap_or("").strip_prefix('(').unwrap_or("").strip_suffix(',').unwrap_or("");
        let right = line.split(" ").nth(3).unwrap_or("").strip_suffix(')').unwrap_or("");

        paths.insert(value,(left,right));
    }

    let mut steps = 0;
    let mut sequence_num = 0;

    let mut current_value = "AAA";

    while current_value != "ZZZ"{

        
        let c = sequence.chars().nth(sequence_num).unwrap();
        sequence_num += 1;

        if sequence_num >= sequence.len(){
            sequence_num = 0;
        }

        current_value = paths.get(current_value).and_then(|(left,right)| {
            if c == 'L'{
                Some(left)
            }else{
                Some(right)
            }
        }).unwrap_or(&"");
        steps += 1;
        
    }
    println!("{}", current_value);

    println!("Steps: {}",steps);

    println!("{:?}", begin.elapsed());
}