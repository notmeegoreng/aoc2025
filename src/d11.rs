use std::fs;
use std::collections::HashMap;

pub fn main() {
    let f = fs::read_to_string("B").expect("read the file");
    let mut nodes = vec!["out", "you", "svr", "dac", "fft"];
    let graph: HashMap<usize, Vec<usize>> = f
        .lines()
        .map(|l| {
            let (mac, out) = l.split_once(": ").unwrap();
            (get_id(&mut nodes, mac),
             out.split(' ')
                 .map(|o| get_id(&mut nodes, o))
                 .collect::<Vec<_>>())
        }).collect();

    let mut cache = vec![usize::MAX; nodes.len()];
    cache[0] = 1;
    let a1 = paths(&graph, &mut cache, 1);
    println!("P1 {a1}");

    let mut cache_dac = vec![usize::MAX; nodes.len()];
    cache_dac[3] = 1;
    let mut cache_fft = vec![usize::MAX; nodes.len()];
    cache_fft[4] = 1;
    
    let a2 =
        paths(&graph, &mut cache_dac, 2) * paths(&graph, &mut cache_fft, 3) * paths(&graph, &mut cache, 4)
        + paths(&graph, &mut cache_fft, 2) * paths(&graph, &mut cache_dac, 4) * paths(&graph, &mut cache, 3);
    println!("P2 {a2}");
}
fn get_id<'a>(nodes: &mut Vec<&'a str>, name: &'a str) -> usize {
    nodes.iter()
        .position(|&e| e == name)
        .unwrap_or_else(move || {
            let i = nodes.len();
            nodes.push(name);
            i
        })
}

fn paths(graph: &HashMap<usize, Vec<usize>>, cache: &mut [usize], from: usize) -> usize {
    let v = cache[from];
    if v == usize::MAX {
        let nv = graph
            .get(&from)
            .map(|n| n.iter().map(|&i| paths(graph, cache, i)).sum())
            .unwrap_or(0);
        cache[from] = nv;
        nv
    } else {
        v
    }
}

