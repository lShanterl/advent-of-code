use std::{cmp::min, collections::{HashSet, HashMap}};
use std::cmp::Ordering;
const FILE_DATA : &str = include_str!("./input.txt");

#[derive(Debug)]
enum HandType{
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    FiveOfAKind,
}

fn sort_card(a : &str, b : &str) -> Ordering
{

    for it in a.chars().zip(b.chars())
    {

        let one = match it.0{
        '0' => 0,
        '1' => 1,
        '2' => 2,
        '3' => 3,
        '4' => 4,
        '5' => 5,
        '6' => 6,
        '7' => 7,
        '8' => 8,
        '9' => 9,
        'T' => 10,
        'J' => 0,
        'Q' => 12,
        'K' => 13,
        'A' => 14,
        _ => 0
        };
       
        let two = match it.1{
        '0' => 0,
        '1' => 1,
        '2' => 2,
        '3' => 3,
        '4' => 4,
        '5' => 5,
        '6' => 6,
        '7' => 7,
        '8' => 8,
        '9' => 9,
        'T' => 10,
        'J' => 0,
        'Q' => 12,
        'K' => 13,
        'A' => 14,
        _ => 0
        };

        if one > two{
            return Ordering::Greater
        }
        else if one < two{
            return Ordering::Less
        }
    }
    return Ordering::Equal
}

fn main()
{
    let start = std::time::Instant::now();

    let lines : Vec<(&str, usize)> = FILE_DATA.lines().map(|line| {
        let parts : Vec<&str> = line.split_whitespace().collect();
        let cards : &str = parts[0];
        let bid  : usize = parts[1].parse().unwrap();

        (cards, bid)
    }).collect();

    let mut cards_map : HashMap<usize, Vec<(&str, usize)>> = HashMap::new();

    let mut map : HashMap<char, u32> = HashMap::new();

    for hand in lines
    {
        map.clear();
        let mut joker_count : u32 = 0;
        for c in hand.0.chars()
        {
            if c == 'J'{
                joker_count += 1;
                continue;
            }
            let count: &mut u32 = map.entry(c).or_insert(0);
            *count += 1;
        }
        let n: usize = map.len();

        let (key,_) = map.iter().max_by(|a,b| a.1.cmp(b.1)).unwrap_or((&'0',&0));

        let key = *key;
        map.entry(key).or_insert(0);
        map.entry(key).and_modify(|v| *v += joker_count);

        let highest = map.values().max().unwrap();

        let hand_type : HandType;

        if n == 5{
            hand_type = HandType::HighCard;
        }
        else if n == 4{
            hand_type = HandType::OnePair;
        }
        else if n == 3{
            if *highest == 2{
                hand_type = HandType::TwoPair;
            }
            else {
                hand_type = HandType::ThreeOfAKind;
            }
        }
        else if n == 2{
            if *highest == 3{
                hand_type = HandType::FullHouse;
            }
            else {
                hand_type = HandType::FourOfAKind;
            }
        }
        else{
            hand_type = HandType::FiveOfAKind;
        }

        cards_map.entry(hand_type as usize).or_insert(Vec::new()).push((hand.0, hand.1));
    }
   
    let mut ranks : usize = 1;
    let mut result : usize = 0;

    for i in 0..7{
        if let Some(cards) = cards_map.get_mut(&i) {
            cards.sort_by(|a,b| sort_card(a.0,b.0));
           
            for card in cards{
                result += card.1 * ranks;
                ranks += 1;
            }
        }
    }
    println!("{}",result);
    println!("{:?}",start.elapsed());
}