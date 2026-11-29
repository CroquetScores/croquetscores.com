// Copy to rust/crates/domain/examples/id.rs and run:
//   cargo run -q --example id -p croquetscores-domain < cases.hex > rust.out
// Each line is "x" and the hex of the UTF-8 of one writing, so that no line is
// ever blank and any character can be said.
use croquetscores_domain::id::{Id, IdKind};
use std::io::BufRead;

struct Account;
impl IdKind for Account {
    const KIND: &'static str = "account";
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line");
        let hex = &line[1..];
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
            .collect();
        let written = String::from_utf8(bytes).expect("utf8");
        match Id::<Account>::read(&written) {
            Ok(_) => println!("accept"),
            Err(refusal) => println!("refuse {}", refusal.code()),
        }
    }
}
