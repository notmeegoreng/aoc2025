use std::fs;

pub fn main() {
    let f = fs::read_to_string("At").expect("read the file");
}