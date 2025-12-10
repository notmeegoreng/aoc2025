
use std::fs;

fn get_surrounding_rolls<'a>(contents: &'a[Vec<u8>], row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> + use<'a> {
    let height = contents.len();
    let width = contents[0].len();

    let row_start = row.saturating_sub(1);
    let row_end = (row + 2).min(height);
    let col_start = col.saturating_sub(1);
    let col_end = (col + 2).min(width);

    contents[row_start..row_end]
        .iter()
        .enumerate()
        .flat_map(move |(i, r)| {
            r[col_start..col_end]
                .iter()
                .enumerate()
                .filter(move |&(j, &cell)| {
                    cell == b'@' && (row_start + i, col_start + j) != (row, col)
                })
                .map(move |(j, _)| (row_start + i, col_start + j))
        })
}

pub fn main() {
    let binding = fs::read_to_string("4").expect("read the file");
    let mut contents: Vec<Vec<u8>> = binding.lines().map(|s| s.as_bytes().to_vec()).collect();

    let co = &contents;
    let mut indices: Vec<(usize, usize)> = contents.iter().enumerate().flat_map(
        |(i, row)| row.iter().enumerate().filter_map(
            move |(j, &e)| {
                if e == b'@' && get_surrounding_rolls(co, i, j).count() < 4 {
                    Some((i, j))
                } else {
                    None
                }
            })
    ).collect();
    let mut total = indices.len();
    println!("Part 1: {}", total);

    indices.iter().for_each(|&(r, c)| contents[r][c] = b'.' );
    while !indices.is_empty() {
        indices = indices.iter().flat_map(
            |&(r, c)| {
                let r = get_surrounding_rolls(&contents, r, c).filter(
                    |&(row, col)| get_surrounding_rolls(&contents, row, col).count() < 4
                ).collect::<Vec<_>>();
                r.iter().for_each(|&(r, c)| contents[r][c] = b'.' );
                r
            }
        ).collect();
        total += indices.len();
    }

    println!("Part 2: {}", total);
}