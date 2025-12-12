use std::fs;

pub fn main() {
    let f = fs::read_to_string("C").expect("read the file");
    const SHAPES: usize = 6;
    let mut lines = std::iter::once("").chain(f.lines());
    lines.next();
    let shapes = (0..SHAPES)
        .map(|_| {
            lines.next();
            let s = (0..3)
                .map(|_|
                    lines.next()
                        .unwrap()
                        .as_bytes()
                        .iter()
                        .map(|&b| b == b'#')
                        .collect::<Vec<_>>())
                .collect::<Vec<_>>();
            lines.next();
            s
        }).collect::<Vec<_>>();
    let counts = shapes
        .iter()
        .map(|s| s.iter().flatten().filter(|&&e| e).count())
        .collect::<Vec<_>>();
    lines.next();
    println!("{shapes:?}\n{counts:?}");
    let a1 = lines.filter(|line| {
        let (sh, cs) = line.split_once(": ").unwrap();
        let (sx, sy) = sh.split_once("x").unwrap();
        let (x, y) = (sx.parse::<usize>().unwrap(), sy.parse::<usize>().unwrap());
        let cs = cs.split(" ")
            .map(|co| co.parse::<usize>().unwrap());
        x * y >= cs.zip(&counts).map(|(sc, c)| sc * c).sum::<usize>()
    }).count();

    println!("P1 {a1}");
}