use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fs;
use std::iter::repeat_with;
use disjoint::DisjointSet;

#[derive(Debug)]
struct Edge {
    dist: usize,
    to: usize,
    from: usize
}

impl Eq for Edge {}

impl PartialEq<Self> for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.to == other.to && self.from == other.from
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.dist.cmp(&self.dist)
            .then_with(|| self.from.cmp(&other.from))
            .then_with(|| self.to.cmp(&other.to))
    }
}

pub fn main() {
    let f = fs::read_to_string("8").expect("read the file");
    let num = 1000;
    let ps: Vec<[usize; 3]> = f.lines().map(
        |l| l.splitn(3, ',')
            .map(|s| s.parse::<usize>().expect("parse"))
            .collect::<Vec<_>>()
            .try_into()
            .expect("format")
    ).collect();
    let n = ps.len();
    let mut heap: BinaryHeap<Edge> = BinaryHeap::new();
    for i in 0..n {
        let s = ps[i];
        heap.extend(ps.iter().enumerate().skip(i + 1).map(
            |(j, e)| Edge {
                dist: (0..=2).map(|k| e[k].abs_diff(s[k]).pow(2)).sum::<usize>(),
                from: i,
                to: j
            }
        ));
    }

    let mut groups = DisjointSet::with_len(n);

    for _ in 0..num {
        let e = heap.pop().unwrap();
        groups.join(e.to, e.from);
    }

    let mut ms = [1; 3];
    for mut s in groups.sets().iter().map(|g| g.len()) {
        for e in ms.iter_mut() {
            if e < &mut s {
                let t = *e;
                *e = s;
                s = t;
            }
        }
    }
    println!("P1 {:?}", ms.iter().fold(1, |a, b| a * b));

    let mut fin = repeat_with(|| heap.pop().unwrap())
        .filter(|e| groups.join(e.to, e.from) && all_joined(&groups));
    let e = fin.next().unwrap();
    println!("P2 {:?}", ps[e.to][0] * ps[e.from][0]);
}

fn all_joined(d: &DisjointSet) -> bool {
    let f = d.root_of(0);
    (1..d.len()).all(|i| d.root_of(i) == f)
}