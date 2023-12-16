use std::collections::HashMap;

const FILE_DATA : &str = include_str!("input.txt");

fn up(position : (usize, usize)) -> Option<(usize, usize)>
{
    if position.0 > 0{
        Some((position.0 - 1, position.1))
    }
    else{
        None
    }
}
fn down(position : (usize, usize)) -> Option<(usize, usize)>
{
    Some((position.0 + 1, position.1))
}
fn left(position : (usize, usize)) -> Option<(usize, usize)>
{
    if position.1 > 0{
        Some((position.0, position.1 - 1))
    }
    else{
        None
    }
}
fn right(position : (usize, usize)) -> Option<(usize, usize)>
{
    Some((position.0, position.1 + 1))
}

fn traverse<F>(map : &Vec<Vec<char>>, visited : &mut Vec<Vec<char>>, current_position : Option<(usize, usize)>, mut previous_position :(usize,usize), dir : F, hash : &mut HashMap<(usize, usize), (usize,usize)>)
where F : Fn((usize,usize)) -> Option<(usize, usize)>
{
    let mut current_position = match current_position {
        Some(position) => position,
        None => return,
    };

    if current_position.0 >= map.len() || current_position.1 >= map[0].len(){
        return;
    }

    visited[current_position.0][current_position.1] = '#';  

    let mut new_position: Option<(usize, usize)> = dir(current_position);

    while let Some(pos) = new_position {
        if pos.0 >= map.len() || pos.1 >= map[0].len() || map[current_position.0][current_position.1] != '.' {
            break;
        }
        current_position = pos;

        visited[current_position.0][current_position.1] = '#';
        
        new_position = dir(pos);
    }
    if hash.contains_key(&previous_position)
    {
        if hash[&previous_position] == current_position{
            return;
        }
    }

    hash.insert(previous_position, current_position);

    if current_position.0 >= map.len() || current_position.1 >= map[0].len(){
        return;
    }

    let ch = map[current_position.0][current_position.1];

    let (x, y) = current_position;
    let (x_1, y_1) = previous_position;
    
    match ch {
        '|' =>{
            if y != y_1{
                traverse(map, visited,up(current_position), current_position, up,hash);
                traverse(map, visited,down(current_position), current_position, down,hash);
            }
            else{
                traverse(map,visited,dir(current_position), current_position, dir,hash);
            }    
        }
        '-' =>{

            if x != x_1{
                traverse(map, visited,left(current_position), current_position, left,hash);
                traverse(map, visited,right(current_position),current_position, right,hash);
            }
            else{
                traverse(map,visited,dir(current_position),current_position, dir,hash);
            }       
        }
        '/' =>{

            if y > y_1{
                traverse(map, visited,up(current_position),current_position, up,hash);
            }
            else if y < y_1{
                traverse(map, visited, down(current_position),current_position, down,hash);
            }
            else if x > x_1{
                traverse(map, visited, left(current_position),current_position, left,hash);
            }
            else if x < x_1{
                traverse(map, visited, right(current_position),current_position, right,hash);
            }
        }
        '\\' =>{
            if y > y_1{
                traverse(map, visited,down(current_position),current_position, down,hash);
            }
            else if y < y_1{
                traverse(map, visited, up(current_position),current_position, up,hash);
            }
            else if x > x_1{
                traverse(map, visited, right(current_position),current_position, right,hash);
            }
            else if x < x_1{
                traverse(map, visited, left(current_position),current_position, left,hash);
            }
            else {
                traverse(map, visited, down(current_position),current_position, down,hash);
            }
        }
        _=> {
            
        }
    }
}


fn main()
{
    let begin = std::time::Instant::now();
    
    let map : Vec<Vec<char>> = FILE_DATA.lines().map(|line| {
        line.chars().collect::<Vec<char>>()
    }).collect::<Vec<Vec<char>>>();

    let mut visited : Vec<Vec<char>> = vec![vec!['.'; map[0].len()]; map.len()];
    let mut hash : HashMap<(usize, usize), (usize, usize)> = HashMap::new();



    traverse(&map, &mut visited, Some((0, 0)), (0, 0), right, &mut hash);

     for line in visited.iter(){
        for ch in line.iter(){
             print!("{} ", ch);
        }
         println!();
    }

    let sum = visited.iter().map(|line|{
        line.iter().filter(|ch| **ch == '#').count()
    }).sum::<usize>();

    println!("Sum: {}", sum);
    println!("{:?}", begin.elapsed());
}