# Handover tools

Throwaway tools from the session that started the Rust port, kept so that the
next session does not have to write them again. **They are not specified
behaviour and are not meant to be merged**: this is a branch to fetch from, and
it should stay out of `main` (AI.md says a script is specified as behaviour, and
these are not). Delete the branch when they are no longer wanted.

## What they do

Each compares the old site's code with the Rust port on the same cases, and says
where they disagree. That found real problems that the scenarios did not (a list
read as an event, a Unicode table that was a version behind) and is the best
evidence available short of running against the stored events.

| Folder or file | What it is |
|---|---|
| `fields.json` | Every field of every one of the 78 kinds of event, read out of the old site's readers: its kind, its name and its field's type. It is what the table in `events.rs` was made from. |
| `extract-fields.py` | Makes `fields.json` again from the TypeScript (`python3 handover-tools/extract-fields.py`, run from the root). |
| `differential/examples-through-the-old-registry.ts` | Has the old site's own registry read each example under `specs/rust/domain/events/examples/` and write it back, and says whether it came back identical. All 78 do. |
| `differential/make-*-cases.py` | Make the cases: events (every field of every kind changed several ways), ids (well and badly formed), slugs (random names from across Unicode). |
| `differential/{events,id,slug}.ts` | The old site's answer to each case. |
| `differential/rust/{events,id,slug}.rs` | The port's answer. Copy into `rust/crates/domain/examples/` to run them, and delete afterwards: they are not part of the crate. |
| `differential/compare.py` | Says how many agree, and how the rest differ. |

## How to run one

From the root of a checkout that has the events, ids and slugs on `main` (and
`Event::from_stored_leniently`, for the events), with `npm ci` done:

```bash
W=/tmp/differential && mkdir -p $W
cp handover-tools/differential/rust/*.rs rust/crates/domain/examples/    # not to be committed

# events
python3 handover-tools/differential/make-events-cases.py $W/events
npx tsx handover-tools/differential/events.ts $W/events
(cd rust && LENIENT=1 cargo run -q --example events -p croquetscores-domain < $W/events/cases.jsonl > $W/events/rust.out)
python3 handover-tools/differential/compare.py $W/events

# ids, then slugs, the same way, with cases.hex in place of cases.jsonl
python3 handover-tools/differential/make-id-cases.py $W/id
npx tsx handover-tools/differential/id.ts $W/id
(cd rust && cargo run -q --example id -p croquetscores-domain < $W/id/cases.hex > $W/id/rust.out)
python3 handover-tools/differential/compare.py $W/id

rm rust/crates/domain/examples/{events,id,slug}.rs
```

Every path is relative to the root of the repository. Write the work folder
outside it, as above, and give each command a path that is checked: an empty
variable once made a folder at the root of a disk.

## What they said, at the end of the session

| Comparison | Cases | Agree | What the rest are |
|---|---|---|---|
| Examples through the old registry | 78 | 78 | none |
| Events, read leniently | 4,240 | 3,928 | all 312 are four forms of a moment the port refuses on purpose: no fraction, date only, an offset, a day that does not exist (the old site rolls `2026-02-30` forward) |
| Account ids | 767 | 767 | none, and the same code for every refusal |
| Slugs (30,000 random names) | 30,000 | 29,820 | all 180 contain one of nine characters that Unicode 18 added, which the port's toolchain knows and the old site's runtime (Unicode 17) does not. Reading a writing agrees on every one. |

In strict mode (no `LENIENT`) the events also differ on the 78 cases of an extra
key, which is the strict read's one deliberate difference.

## Where the port stands

Merged: the workspace and names (#925), the routing of Rust features out of the
JavaScript runs (#924), the Rust workflow (#926, #932), the fields of every
event (#934), ids (#935), slugs (#936).

Open: #937 reads an event with an unknown key leniently, for production, and
says which keys. Check its CI.

Not done, and not decided for you:

- **The round trip over the stored events.** It needs the restored copy of
  production, which only a session on your computer can reach. It is the real
  check of the field table. Read every event of the copy, read it with
  `Event::from_stored`, write it back with `data()`, and compare as jsonb;
  report counts and the first differences by id and kind, never by value.
- **Replacing the events code's own account check with `Id`.** Both are on
  `main` now. It is a small change.
- **The rest of the domain's shared pieces:** `orders`, `Website`, the moment
  type, `Refused`, the validator, `charactersIn` (which has the same
  Unicode-version problem as slugs, in the segmentation of characters).
- **A check that the 78 names still match the old site's registry.** It would
  tie a hotfix that adds an event to the port, so it is the owner's decision.
- **`actions/cache@v4`:** whether it is still the current major.

## Things learned the hard way

- **A Unicode crate is a Unicode version.** The old site's runtime, Node 22, is
  on Unicode 17 (`process.versions.unicode`); Rust's standard library and the
  normalization crate are on 18; the general-category crate was on an older one
  than the runtime's, by 4,699 characters that count as part of a word. Which characters count as part of a word
  is therefore a table taken from the old site's runtime (`slug/word.rs`), not a
  crate, and it is checked at build to be in order. The same trap waits in
  anything else that asks what a character is.
- **Git merges `[[test]]` blocks in `Cargo.toml` into invalid TOML** when two
  branches each add one, because the blocks end with the same line. The merge
  reports no conflict for that part. Write the three blocks out by hand after
  every such merge, and run `cargo build` before pushing.
- **A list is also an event** to a derived serde reader, which reads a struct
  from a sequence field by field. `Event::from_stored_leniently` asks that the
  data is an object first.
- **Forgetting an account is the one place a kept event is changed** (AI.md
  section 9). It has to edit the JSON that was kept in place, and must not go
  through the typed event, which leaves out every key it has no field for.
- **Opening several pull requests at once** cancels the CLA check on the middle
  one (the workflow runs one at a time). Re-run it.
- **AI.md section 8:** nothing is committed or pushed unless asked, and being
  asked once is not being asked again. During the overnight session the owner
  asked for "code review and fix all findings after an implementation, commit
  and PR, repeat". That was for that session. Ask again.
