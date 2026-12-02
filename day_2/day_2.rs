use std::env;
use std::convert::TryFrom;
use std::collections::HashSet;

#[path = "../utils.rs"]
mod utils;
use utils::*;

#[repr(u8)]
#[derive(Clone, Copy)]
enum Color { R, O, Y, G, B, V}

impl Color {
    fn distance_to(self, c: Color) -> u64 {
        let d = (c as u8 + 6 - self as u8) %6;
        if d ==0 {6} else {d as u64}
    }

    fn get_max_distance(self, chain: String) -> (char, u64) {
        let mut vus = HashSet::new();
        let uniq: String = chain
            .chars()
            .filter(|&c| vus.insert(c))
            .collect();

        let mut max_dist: u64 = 0;
        let mut max_char: char = '\0';

        for c in uniq.chars() {
            if let Ok(color) = Color::try_from(c) {
                let dist = color.distance_to(self);
                if dist > max_dist {
                    max_dist = dist;
                    max_char = c;
                }
            }
        }
        (max_char, max_dist)
    }
}

impl TryFrom<char> for Color {
    type Error = char;
    fn try_from(c: char) -> Result<Self, char> {
        Ok(match c {
            'r' => Color::R, 'o' => Color::O, 'y' => Color::Y,
            'g' => Color::G, 'b' => Color::B, 'v' => Color::V,
            other => return Err(other),
        })
    }
}

fn part(input: String, _part1: bool) -> Result<u64, char> {
    if _part1 {
        input
            .trim()
            .chars()
            .try_fold((Color::R, 0), |(color, total), ch| {
            let next = Color::try_from(ch)?;
                Ok((next, total + color.distance_to(next)))
            })
            .map(|(_, total)| total)
    
    } else {
        let mut current = Color::R;
        let mut s: String = input.trim().to_string();
        let mut remove: char;
        let mut dist: u64;
        let mut total: u64 = 0;
        while !s.is_empty() {
            (remove, dist) = current.get_max_distance(s.clone());
            total += dist;
            if let Some(pos) = s.find(remove) {
                s.remove(pos);
            }
            current = Color::try_from(remove).expect("Not working");
        }
        Ok(total)
    }
}

fn part2(input: &str) -> Result<u64, char> {
    let mut counts = [0u32; 6];
    for ch in input.trim().chars() {
        counts[Color::try_from(ch)? as usize] += 1;
    }

    let mut current = Color::R as usize;
    let mut total = 0u64;

    while counts.iter().any(|&n| n > 0) {
        let (idx, dist) = (0..6usize)
            .map(|k| ((current + 6 - k) % 6, (6 - k) as u64))
            .find(|&(i, _)| counts[i] > 0)
            .expect("au moins un compteur est > 0");

        counts[idx] -= 1;
        total += dist;
        current = idx;
    }
    Ok(total)
}

fn main() {
    let mut file = "input.txt";
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && &args[1] == "test" {
        file = "test.txt"
    }
    let input = read_file(file);
    println!("Part1: {:?}", part(input.clone(), true));
    println!("Part2: {:?}", part2(&input.clone()));
}
