use std::io::{self, BufRead};

#[derive(Default)]
struct Modes {
    line: bool,
    word: bool,
    byte: bool,
}

#[derive(Default)]
struct Results {
    lines: usize,
    words: usize,
    bytes: usize,
}

fn parse_mode_arg() -> Modes {
    let mut args = std::env::args().skip(1);
    let mut m = Modes::default();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-l" => m.line = true,
            "-w" => m.word = true,
            "-b" => m.byte = true,
            _ => {}
        }
    }

    m
}

fn get_word_count(line: &String) -> usize {
    line.split_whitespace().count()
}

fn main() {
    let stdin = io::stdin();
    let mut r = Results::default();
    for line in stdin.lock().lines() {
        let cur = line.unwrap_or("".to_string());
        r.lines += 1;
        r.words += get_word_count(&cur);
        r.bytes += cur.len();
    }

    let args = parse_mode_arg();

    let mut parts = Vec::new();
    if args.line {
        parts.push(r.lines)
    }
    if args.word {
        parts.push(r.words)
    }
    if args.byte {
        parts.push(r.bytes)
    }

    let out = parts
        .iter()
        .map(|f| f.to_string())
        .collect::<Vec<String>>()
        .join("\t");

    println!("{}", out);
}
