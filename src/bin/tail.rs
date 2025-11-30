use std::io::{self, BufRead};

use coreutils::queue::FixedQueue;


fn main() {
    let stdin = io::stdin();
    let mut q = FixedQueue::new(3);

    for line in stdin.lock().lines() {
        q.enqueue(line.unwrap());
    }

    while let Some(l) = q.dequeue() {
        println!("{}", l);
    }
}
