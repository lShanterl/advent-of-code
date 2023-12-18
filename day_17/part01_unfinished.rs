use std::cmp::Ordering;
use std::collections::{HashMap, VecDeque};
use std::collections::BinaryHeap;


const FILE_DATA : &str = include_str!("input.txt");

const MAX_STEPS : usize = 3;


#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq)]
enum Direction{
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, PartialEq, PartialOrd, Eq)]
struct Node{
    x : usize,
    y : usize,
    distance : usize,
    consecutive_steps : usize,
    direction : Direction,
    edges : Vec<(usize, usize)>
}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.distance.cmp(&self.distance)
    }
}
impl Node{
    fn new(x : usize, y : usize, distance : usize, consecutive_steps : usize, direction : Direction) -> Self{
        Self{
            x,
            y,
            distance,
            consecutive_steps,
            direction,
            edges : Vec::new()
        }
    }
}


fn add_edges (graph : &mut Vec<Vec<usize>>, processed : &mut Vec<Vec<usize>>, node : &mut Node)
{
    let mut edges : Vec<(usize, usize)> = Vec::new();

    if node.x > 0 && processed[node.x-1][node.y] == 0{
        edges.push((node.x-1, node.y));
    }

    if node.x < graph.len()-1 && processed[node.x+1][node.y] == 0{
        edges.push((node.x+1, node.y));
    }

    if node.y > 0 && processed[node.x][node.y-1] == 0{
        edges.push((node.x, node.y-1));
    }

    if node.y < graph[0].len()-1 && processed[node.x][node.y+1] == 0{
        edges.push((node.x, node.y+1));
    }

    node.edges = edges;
}

fn get_dir((x1, y1) : (usize, usize), (x2, y2) : (usize, usize)) -> Direction
{
    if x1 == x2{
        if y1 > y2{
            return Direction::Left;
        }
        else{
            return Direction::Right;
        }
    }
    else{
        if x1 > x2{
            return Direction::Up;
        }
        else{
            return Direction::Down;
        }
    }
}

fn main()
{
    let begin = std::time::Instant::now();
    
    let mut graph : Vec<Vec<usize>> = Vec::new();

    graph = FILE_DATA.lines().map(|line|{
        line.chars().map(|c|{
            c.to_digit(10).unwrap() as usize
        }).collect()
    }).collect();


    let start = (0,0);
    let end = (graph.len()-1, graph[0].len()-1);

    let mut processed : Vec<Vec<usize>> = vec![vec![0; graph[0].len()]; graph.len()];
    let mut queue : BinaryHeap<Node> = BinaryHeap::new();

    let mut starting_node = Node::new(start.0, start.1, 0, 0,Direction::Up);
    add_edges(&mut graph, &mut processed, &mut starting_node);

    queue.push(starting_node);

    while !queue.is_empty(){

        let node = queue.pop().unwrap();

        if node.x == end.0 && node.y == end.1{
            println!("Distance: {}", node.distance);
            break;
        }

        processed[node.x][node.y] = 1;

        for edge in node.edges.iter(){

            let mut new_dir : Direction = node.direction;
            let mut new_consecutive_steps : usize = node.consecutive_steps;

            if node.direction != get_dir((node.x, node.y), *edge){
                new_dir = get_dir((node.x, node.y), *edge);
                new_consecutive_steps = 0;
            }

            if node.consecutive_steps == MAX_STEPS{
                continue;
            }

            let new_distance = node.distance + graph[edge.0][edge.1];
            

            let mut new_node = Node::new(edge.0, edge.1, node.distance + graph[edge.0][edge.1], new_consecutive_steps, new_dir);
            add_edges(&mut graph, &mut processed, &mut new_node);
            queue.push(new_node);
        }

        // for line in processed.iter(){
        //     println!("{:?}", line);
        // }
    }

    println!("{:?}", begin.elapsed());
}