mod d4;
mod d5;
mod d6;
mod d7;
mod d8;
mod d9;
mod d10;
mod d11;
mod d12;

fn main() {
    let d = 11;
    let time = true;
    let f = match d {
        4 => d4::main,
        5 => d5::main,
        6 => d6::main,
        7 => d7::main,
        8 => d8::main,
        9 => d9::main,
        10 => d10::main,
        11 => d11::main,
        12 => d12::main,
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

    {
        f();
    }

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}