mod d4;
mod d5;
mod d6;
mod d7;
mod d8;
mod d9;
mod d10;

fn main() {
    let d = 9;
    let time = true;
    let f = match d {
        4 => d4::main,
        5 => d5::main,
        6 => d6::main,
        7 => d7::main,
        8 => d8::main,
        9 => d9::main,
        10 => d10::main,
        _ => || ()
    };
    if time {
        time_func(f);
    } else {
        f();
    }
}

fn time_func<F>(f: F) where F: FnOnce() -> () {
    use std::time::Instant;
    let now = Instant::now();

    // Code block to measure.
    {
        f();
    }

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}