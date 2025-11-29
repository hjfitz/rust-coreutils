use std::{
    io::{self, BufRead},
    process::exit,
};

fn get_lines_to_print() -> usize {
    let mut args = std::env::args().skip(1);
    let mut lines_to_print = 10usize;
    while let Some(arg) = args.next() {
        if arg == "-n" {
            if let Some(val) = args.next() {
                lines_to_print = val.parse().expect("invalid number");
            }
        } else if arg.starts_with("-n") && arg.len() > 2 {
            lines_to_print = (&arg[2..]).parse().unwrap();
        }
    }

    lines_to_print
}

fn main() {
    let line_count = get_lines_to_print();
    let stdin = io::stdin();

    for (i, line) in stdin.lock().lines().enumerate() {
        if i == line_count {
            exit(0);
        }

        let line = line.unwrap();
        println!("{}", line);

    }
}
