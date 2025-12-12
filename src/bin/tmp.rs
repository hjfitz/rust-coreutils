use coreutils::{queue::TwoStackQueue};

fn main() {
    let mut q = TwoStackQueue::new();

    q.enqueue(1);
    q.enqueue(2);
    q.enqueue(3);

    let _ = q.dequeue();
    let _ = q.dequeue();
    let val = q.dequeue();

    println!("val: {:?}", val);
}
