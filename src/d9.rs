use std::fs;

pub fn main() {
    let f = fs::read_to_string("9").expect("read the file");
    let pts = f.lines().map(|l| {
        let (xs, ys) = l.split_once(',').expect("split failed");
        (xs.parse::<usize>().expect("parse failed"), ys.parse::<usize>().expect("parse failed"))
    }).collect::<Vec<_>>();
    let a1 = (0..pts.len() - 1).map(|i| {
        let a = pts[i];
        pts[i + 1..].iter().map(|b|
            (b.0.abs_diff(a.0) + 1) * (b.1.abs_diff(a.1) + 1)
        ).max().unwrap()
    }).max().unwrap();
    println!("P1 {a1}");

    let clock = sgn_area(&pts[..]).signum();
    let a2 = (0..pts.len() - 1).map(|i| {
        let a = pts[i];
        (i + 1..pts.len()).filter_map(|j| {
            let b = pts[j];
            let (xrs, xre, yrs, yre) = (
                a.0.min(b.0), a.0.max(b.0),
                a.1.min(b.1), a.1.max(b.1));
            (!pts.windows(2)
                .chain(std::iter::once(&[pts[pts.len() - 1], pts[0]][..]))
                .any(|m| {
                    let in_x = xrs < m[0].0 && m[0].0 < xre;
                    let in_y = yrs < m[0].1 && m[0].1 < yre;
                    (in_x && in_y)
                        || (in_y && ((m[0].0 <= xrs && m[1].0 >= xre) || (m[0].0 >= xre && m[1].0 <= xrs)))
                        || (in_x && ((m[0].1 <= yrs && m[1].1 >= yre) || (m[0].1 >= yre && m[1].1 <= yrs)))
                })
                && sgn_area(&pts[i..=j]).signum() == clock
            ).then(|| (b.0.abs_diff(a.0) + 1) * (b.1.abs_diff(a.1) + 1))
        }).max().unwrap_or(0)
    }).max().unwrap();
    println!("P2 {a2:?}");
}

fn sgn_area(s: &[(usize, usize)]) -> isize {
    s.windows(2)
        .chain(std::iter::once( &[s[s.len() - 1], s[0]][..]))
        .map(|w| (w[0].0 * w[1].1) as isize - (w[0].1 * w[1].0) as isize)
        .sum::<isize>()
}