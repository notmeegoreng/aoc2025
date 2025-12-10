use std::fs;
use std::iter;

pub(crate) fn main() {
    let f = fs::read_to_string("5").expect("read the file");
    let mut lines = f.lines();

    let ranges: Vec<_> = lines.by_ref().take_while(|l| *l != "")
        .map(
            |line| {
                let (s, e) = line.split_once('-').expect("format");
                s.parse::<usize>().expect("format")..1 + e.parse::<usize>().expect("format")
            })
        .collect();
    let ids = lines.map(|line| line.parse::<usize>().expect("format"));



    let mut frs: Vec<usize> = Vec::new();

    ranges.iter().for_each(
        |r| {
            let mut s = frs.partition_point(|x| x < &r.start);
            let mut e = frs.partition_point(|x| x < &r.end);
            if s == e {
                if s % 2 == 0 {
                    frs.insert(s, r.end);
                    frs.insert(s, r.start);
                }
            } else {
                if s % 2 == 0 {
                    frs[s] = r.start;
                    s += 1
                }
                if e % 2 == 0 {
                    frs[e - 1] = r.end;
                    e -= 1;
                }
                frs.splice(s..e, iter::empty());
            }
        }
    );

    let o: usize = ids.map(|id| frs.partition_point(|x| x < &id) % 2).sum();
    println!("P1 {}", o);

    let (cs, _) = frs.as_chunks::<2>();
    let fc: usize = cs.iter().map(|c| c[1] - c[0]).sum();
    println!("P2 {}", fc);
}