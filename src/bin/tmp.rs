use coreutils::stack::Stack;

fn main() {
    let mut s = Stack::new();

    s.push(1);
    s.push(2);

    let val = s.pop().unwrap();

    println!("should be 2: {}", val);

}
