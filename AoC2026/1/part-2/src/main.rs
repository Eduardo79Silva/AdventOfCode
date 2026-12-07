use counter::Counter;
use std::fs;

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should be able to read the file");
    let ids = contents.lines();
    let by_common = ids.collect::<Counter<_>>().most_common_ordered();

    let by_common_iter = by_common.iter().rev();

    let mut res = 1;

    for val in by_common_iter.take(3) {
        let id = val.0.parse::<i32>().unwrap();
        res *= id;
    }

    println!("{res}");
}
