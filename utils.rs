use std::fs;
use std::primitive::str; 
use std::convert::TryInto;

#[allow(dead_code)]
pub fn read_file(path: &str) -> String {
    fs::read_to_string(path)
        .expect("Impossible to read")
        .replace("\r\n", "\n")
}

#[allow(dead_code)]
pub fn read_lines(path: &str) -> Vec<String> {
    fs::read_to_string(path)
        .expect("Impossible to read lines")
        .lines()
        .map(String::from)
        .collect()
}

#[allow(dead_code)]
pub fn read_columns(path: &str) -> Vec<String> {
    let lines = read_lines(path);
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let mut columns = vec![String::new(); width];

    for line in &lines {
        let mut chars = line.chars();
        for column in columns.iter_mut() {
            column.push(chars.next().unwrap_or(' '));
        }
    }
    columns
}

#[allow(dead_code)]
pub fn read_blocks(path: &str) -> Vec<String> {
    read_file(path)
        .trim_end()
        .split("\n\n")
        .map(String::from)
        .collect()
}

#[allow(dead_code)]
pub fn read_grid(path: &str) -> Vec<Vec<char>> {
    read_file(path)
        .lines()
        .map(|l| l.chars().collect())
        .collect()
}

#[allow(dead_code)]
pub fn ch(string: String, pos: usize) -> char {
    return string.chars().collect::<Vec<_>>()[pos];
}

#[allow(dead_code)]
pub fn neighbors(x: i32, y: i32, diag: bool) -> Vec<Vec<i32>> {
    let mut neigh: Vec<Vec<i32>> = vec![vec![0, 0]; 8];
    neigh.push([x-1, y].to_vec());
    neigh.push([x+1, y].to_vec());
    neigh.push([x, x-1].to_vec());
    neigh.push([x, y+1].to_vec());
    if diag {
    neigh.push([x-1, y+1].to_vec());
    neigh.push([x+1, y+1].to_vec());
    neigh.push([x-1, y-1].to_vec());
    neigh.push([x+1, y-1].to_vec());
    } else {
        neigh.truncate(4);
    }
    neigh
}

#[allow(dead_code)]
pub fn in_grid(x: i32, y: i32, grid: Vec<Vec<i32>>) -> bool {
    if x > grid[0].len().try_into().unwrap() { return false; } 
    if y > grid.len().try_into().unwrap() { return false; }
    true 
}

#[allow(dead_code)]
pub fn manhattan(a: Vec<i32>, b: Vec<i32>) -> i32{
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs()
}

#[allow(dead_code)]
pub fn find_char(grid: &[Vec<char>], c: char) -> Option<(i32, i32)> {
    for (y, row) in grid.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            if ch == c {
                return Some((x as i32, y as i32));
            }
        }
    }
    None
}
