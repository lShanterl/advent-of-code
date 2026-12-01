use std::{collections::HashMap, vec};

const  FILE_DATA : &str = include_str!("./input.txt");

fn get_hash(line : &str) -> usize{
    let mut hash :usize = 0;

    for c in line.chars(){
        hash += c as usize;
        hash *= 17;
        hash %= 256;
    }

    hash
}

fn main()
{
    let begin = std::time::Instant::now();

    let mut sum : usize = 0;

    let lines : Vec<&str> = FILE_DATA.split(',').collect();

    let mut box_map : HashMap<usize, Vec<(&str, usize)>> = HashMap::new();

    for line in lines{
        let mut hash :usize = 0;

        let is_dash = line.find('-').and(Some(true)).unwrap_or(false);

        if !is_dash{
            let (label, focal_length) = line.split_at(line.find('=').unwrap());
            let focal_length = focal_length.strip_prefix('=').unwrap().parse::<usize>().unwrap();

            let hash = get_hash(label);

            let vec = box_map.entry(hash).or_insert(Vec::new());

            if let Some(found_element) = vec.iter_mut().find(|x| x.0 == label) {
                found_element.1 = focal_length;
            } else {
                vec.push((label, focal_length));
            }
        }
        else
        {
            let (label, _) = line.split_at(line.find('-').unwrap());

            let hash = get_hash(label);

            let vec = box_map.entry(hash).or_insert(Vec::new());

            if let Some((index,_)) = vec.iter().enumerate().find(|(_,x)| x.0 == label) {
                vec.remove(index);
            }
        }
    }

    for (box_idx, vec) in box_map{
        for (vec_idx, (label, focal_length)) in vec.iter().enumerate(){
            sum += (box_idx + 1) * focal_length * (vec_idx + 1);
        }
    }

    println!("{}", sum);
    println!("{:?}", begin.elapsed());
}