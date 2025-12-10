use std::fs;

pub fn main() {
    let f = fs::read_to_string("6").expect("read the file");
    let mut lines = f.lines().rev();
    let ops = lines.next().expect("format").split_whitespace().map(
        |o| match o {
            "*" => |a, b| a * b,
            _ => |a, b| a + b,
        }
    );
    let mut nums = lines.map(
        |l| l.split_whitespace().map(
            |n| n.parse::<usize>().expect("format")
        )
    ).collect::<Vec<_>>();

    let p1: usize = ops.map(
        |o| nums.iter_mut().map(
            |it| it.next().expect("nums length")
        ).reduce(o).expect("reduce")
    ).sum();

    println!("P1 {}", p1);

    p2();
}

pub fn p2() {
    let f = fs::read_to_string("6").expect("read the file");
    let mut lines = f.lines().rev();
    let ops = lines.next().expect("format").split_whitespace().map(
        |o| match o {
            "*" => |a, b: usize/* Type */| a * b,
            _ => |a, b| a + b,
        }
    );
    let mut nums = lines.rev().map(
        |l| l.chars()
    ).collect::<Vec<_>>();

    let p2: usize = ops.map(
        |o| {
            let mut c: usize = nums.iter_mut().map(
                |it| it.next().unwrap_or(' ')
            ).filter(|c| *c != ' ').collect::<String>().parse().unwrap();
            let mut n = nums.iter_mut().map(
                |it| it.next().unwrap_or(' ')
            ).filter(|c| *c != ' ').collect::<String>();
            while !n.is_empty() {
                c = o(c, n.parse().unwrap());
                n = nums.iter_mut().map(
                    |it| it.next().unwrap_or(' ')
                ).filter(|c| *c != ' ').collect::<String>();
            }
            c
        }
    ).sum();

    println!("P2 {}", p2);
}