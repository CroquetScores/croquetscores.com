// Copy to rust/crates/domain/examples/events.rs and run:
//   cargo run -q --example events -p croquetscores-domain < cases.jsonl > rust.out
// Set LENIENT=1 to read the way production does, with unknown keys allowed.
use croquetscores_domain::events::Event;
use std::io::BufRead;

fn main() {
    let leniently = std::env::var_os("LENIENT").is_some();
    for line in std::io::stdin().lock().lines() {
        let case: serde_json::Value = serde_json::from_str(&line.expect("a line")).expect("json");
        let name = case["name"].as_str().expect("name");
        let read = if leniently {
            Event::from_stored_leniently(name, &case["data"]).map(|(event, _)| event)
        } else {
            Event::from_stored(name, &case["data"])
        };
        match read {
            Ok(_) => println!("accept"),
            Err(refusal) => println!("refuse {}", refusal.code()),
        }
    }
}
