// Copy to rust/crates/domain/examples/slug.rs and run:
//   cargo run -q --example slug -p croquetscores-domain < cases.hex > rust.out
// Each line is "x" and the hex of the UTF-8 of one name.
use croquetscores_domain::slug::Slug;
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line");
        let hex = &line[1..];
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
            .collect();
        let name = String::from_utf8(bytes).expect("utf8");
        let made = match Slug::from_name(&name) {
            Ok(slug) => format!(
                "ok:{}",
                slug.as_str().bytes().map(|byte| format!("{byte:02x}")).collect::<String>()
            ),
            Err(refusal) => format!("err:{}", refusal.code()),
        };
        let read = match Slug::read(&name) {
            Ok(_) => "ok".to_owned(),
            Err(refusal) => format!("err:{}", refusal.code()),
        };
        println!("{made} {read}");
    }
}
