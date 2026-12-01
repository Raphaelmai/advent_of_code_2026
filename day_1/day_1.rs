use std::env;
use std::collections::HashMap;
#[path = "../utils.rs"]
mod utils;
use utils::*;

fn part(file: Vec<String>, p1: bool) -> u64{
    
    let mut comptes = HashMap::new();
    for items in file {
        *comptes.entry(items).or_insert(0u64) +=1;
    }
    
    let mut vec_comptes: Vec<_> = comptes.into_iter().collect();
    vec_comptes.sort_by(|a,b| b.1.cmp(&a.1));
    
    let top3: Vec<_> = if p1 {
        vec_comptes.into_iter().take(3).collect()
    } else {
        vec_comptes.into_iter().rev().take(3).collect()
    };
    
    let fin: u64 = top3.iter()
    .map(|(valeur, _)| valeur.parse::<u64>().unwrap())
    .product();
    fin
}   

fn main() {
    let mut file = "input.txt";
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && &args[1] == "test" {
        file = "test.txt"
    }
    let input = read_lines(file);
    println!("Part1: {:?}", part(input.clone(), true));
    println!("Part2: {:?}", part(input.clone(), false));
}
