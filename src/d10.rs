use std::fs;
use z3;

pub fn main() {
    let f = fs::read_to_string("A").expect("read the file");
    let ms = f.lines()
        .map(|line| {
            let (g, rest) = line.split_once("] (").unwrap();
            let (b, j) = rest.split_once(") {").unwrap();
            let (_, ga) = g.split_once('[').unwrap();
            let (ja, _) = j.split_once("}").unwrap();
            (ga.as_bytes(),
             b.split(") (")
                 .map(|b| b.split(',')
                     .map(|s| s.parse::<usize>().unwrap())
                     .collect::<Vec<_>>())
                 .collect::<Vec<_>>(),
             ja.split(',').map(|s| s.parse::<u64>().unwrap()).collect::<Vec<_>>()
            )
        })
        .collect::<Vec<_>>();

    let a1: usize = ms.iter().map(|(g, b, _)| {
        let gl = g.iter()
            .enumerate()
            .map(|(i, c)| if *c == b'#' { 1 << i } else { 0 })
            .sum::<usize>();
        min_presses_lights(b, 0, gl)
    }).sum();
    println!("{a1}");
    let a2: u64 = ms.iter().map(|(_, bs, js)| {
        let opt = z3::Optimize::new();
        let p = (0..bs.len())
            .map(|i| z3::ast::Int::fresh_const(&i.to_string()))
            .collect::<Vec<_>>();
        js.iter()
            .enumerate()
            .for_each(|(ji, j)| {
                opt.assert(&bs.iter()
                    .enumerate()
                    .filter_map(|(i, b)|
                        b.contains(&ji).then_some(&p[i]))
                    .sum::<z3::ast::Int>().eq(*j));
            });
        p.iter()
            .for_each(|v| opt.assert(&v.ge(0)));
        let sum: z3::ast::Int = p.iter().sum();
        opt.minimize(&sum);
        assert_eq!(opt.check(&[]), z3::SatResult::Sat);
        let best = opt.get_model()
            .unwrap()
            .eval(&sum, true)
            .unwrap()
            .as_u64()
            .unwrap();
        println!("best: {best}");
        best
    }).sum();
    println!("P2 {a2}");
}

fn min_presses_lights(b: &[Vec<usize>], g: usize, l: usize) -> usize {
    if g == l {
        return 0;
    } else if b.is_empty() {
        return 1000000
    }
    let rest = &b[1..];
    min_presses_lights(rest, g, l).min(
        1 + min_presses_lights(rest, g, l ^ b[0].iter().map(|i| 1 << i).sum::<i32>() as usize),)
}

/*
    let a2: usize = ms.iter_mut().map(|(_, b, j)| {
        b.sort_by(|x, y| y.len().cmp(&x.len()));
        let a= min_presses_jolt(b, 0, j).unwrap();
        println!("{b:?} {j:?} {a:?}");
        a

    }).sum();
    println!("{a2}");
}



fn min_presses_jolt(b: &[Vec<usize>], i: usize, l: & [usize]) -> Option<usize> {
    if l.iter().all(|e| *e == 0) {
        return Some(0);
    } else if i == b.len() {
        return None
    }

    let f = &b[i];
    // println!("{i} {l:?}");
    let mut n: Vec<usize> = Vec::from(l);
    let max_j = f.iter().map(|j| l[*j]).min().unwrap();
    for j in f.iter() {
        n[*j] -= max_j;
    }
    if let Some(p) = min_presses_jolt(b, i + 1, &mut n) {
        return Some(p + max_j);
    } else if f.iter().any(|j| {
        let e = l[*j];
        e != 0 && b[i + 1..].iter().all(|x| !x.contains(j))
    }) {
        return None;
    }
    for j in (0..max_j).rev() {
        for k in f.iter() {
            n[*k] += 1
        }
        if let Some(p) = min_presses_jolt(b, i + 1, &n) {
            return Some(p + j);
        }
    }
    None
}

fn min_presses_jolt_t(b: &Vec<Vec<usize>>, l: &mut [usize]) -> Option<usize> {
    if l.iter().all(|e| *e == 0) {
        return Some(0);
    }
    let mut max_idxes: Vec<usize> = Vec::new();
    let (m0, m1) = l.iter()
        .enumerate()
        .fold((0, 0), |(m0, m1), (i, e)| {
            if *e > m0 {
                max_idxes.clear();
                max_idxes.push(i);
                (*e, m0)
            } else if *e == m0 {
                max_idxes.push(i);
                (m0, m1)
            } else if *e > m1 {
                (m0, *e)
            } else {
                (m0, m1)
            }
        });

    let buts = b.iter()
        .filter(|bu| bu.iter().all(|&j| l[j] != 0))
        .max_set_by_key(|bu|
            (max_idxes.iter().filter(|&j| bu.contains(j)).count(), bu.len())
        );
    // println!("c     {buts:?}");
    buts
        .iter()
        .filter_map(|but| {
            let mut n = Vec::from(&mut *l);
            let d = but.iter().map(|&e| l[e]).min().unwrap().min(m0 - m1);
            (d != 0).then(|| {
                but.iter().for_each(|&e| n[e] -= d);
                // println!("{but:?} {d:#?} {n:?}");
                min_presses_jolt_t(b, &mut n).map(|v| v + d)
            }).flatten()
        }).min()


}
*/