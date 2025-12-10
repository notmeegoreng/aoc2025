use std::collections::HashMap;
use std::fs;

pub fn main() {
    let f = fs::read_to_string("7").expect("read the file");
    let mut lines = f.lines();
    let mut bs: HashMap<usize, usize> = HashMap::new();
    bs.insert(lines.next().unwrap().find('S').unwrap(), 1);
    let mut a1 = 0;
    lines.for_each(|line| line.chars()
        .enumerate()
        .for_each(|(i, c)| {
            if c == '^' && let Some(&c) = bs.get(&i) {
                bs.entry(i - 1).and_modify(|e| *e += c).or_insert(c);
                bs.entry(i + 1).and_modify(|e| *e += c).or_insert(c);
                bs.remove(&i);
                a1 += 1;
            }
        })
    );
    let a2: usize = bs.values().sum();
    println!("{}\n{}", a1, a2);
}