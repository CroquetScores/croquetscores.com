# AI.md — Working in this repository

For whoever is working here with an AI agent, and for the agent. The other documents say what the repository is: `docs/SETUP.md` how it is built and why, `docs/STYLE.md` what things are called and what the scales are, `docs/LAYOUT.md` what the site looks like. This says how to work in it, and it is the shortest of them on purpose.

---

## 1. Behaviour is specified before it is written

A `.feature` file comes first and is accepted before anything else is done. Then the step definitions, then the code under `src/`. A change that arrives as code with scenarios written afterwards to match it has the order backwards: the scenarios are then a description of what was built rather than a decision about what to build.

There is no `/tests` folder and nothing else that tests. If something is worth testing it is worth stating as behaviour, and if it cannot be stated as behaviour it is worth asking whether it is worth having.

A feature and its step definitions share a folder, and both are named after the source file they describe. Under `specs/` every name is Rust's, snake case for files and folders alike, as a module and its folder are in `src/crates/domain/src`, so a spec's path is its source's path — `specs/domain/tournaments/team_player/id.feature` and `id.steps.rs` for `src/crates/domain/src/tournaments/team_player/id.rs` — and a folder of a method's features is named as the method is, `add_game` for `add_game`, and a folder of features that span several methods for the behaviour they share, as `test_games` is. The specs written in TypeScript, those of the repository's own tooling in `specs/tooling/`, are named as TypeScript names its files: a feature named as the file it describes, casing included, `stallWatch.feature` and `stallWatch.steps.ts` for `stallWatch.mjs`, in a folder in lower case, hyphenated where it runs to more than one word. Where a feature describes no one file, such as navigation across pages, it is named for the behaviour instead.

Land a large feature one `Rule:` at a time, so that review stays something a person can actually do.

**When a feature is accepted, the rest of the work goes in this order, and each step is finished before the next begins:**

1. Write the step definitions for the feature (§2), then the code that carries it out.
2. Run a code review of the work (§7), and deal with every finding, nits included. A finding is checked against the code first: one that stands is fixed, and one that is wrong is answered with the reason and left as it is, not quietly dropped.
3. Run the feature's scenarios by naming its feature file (§6): with cargo for a feature of the site's, which is every one but the tooling's, and `npm run test:changed` for the tooling's. Fix every failure and run them again, until they all pass. A scenario that cannot fail is not one: break the code it describes and watch it go red (§6).
4. Say so plainly: that the review was run and its findings fixed, and that the feature was run and passes, with the commands and what they said, and what was not run.
5. Ask whether to commit, push and open a pull request (§8), and wait. The work is left in the working tree until the answer is yes.

An accepted feature is the person's word that the work is to be finished this way, so none of these steps is asked about on the way, except the last.

---

## 2. One item to a step

A step carries one thing. Where a step would carry two, it becomes two steps — and where a `When` would both act and assert, the assertion becomes a `Then`.

Not this:

```gherkin
Given the stream "tournament/spring" is not there
When "TournamentOpened" and "GameRecorded" are appended to it, expecting it at version 0
Then the stream "tournament/spring" reads back "TournamentOpened" then "GameRecorded"
```

This:

```gherkin
Given the stream "tournament/spring" is not there
And event "TournamentOpened"
And event "GameRecorded"
When the events are appended
And the stream "tournament/spring" is read back
Then the first event is "TournamentOpened"
And the second event is "GameRecorded"
```

It is longer, and it is worth it. A step that names one thing is a step the next feature can reuse, so the vocabulary grows instead of the step count. A failure points at the line that failed rather than at a sentence with four claims in it, one of which was wrong. And a scenario that reads as a sequence of small facts can be checked against what somebody meant, which is what a specification is for.

The same rule applies to a `Then`: one assertion to a step, and a set asserted by naming each member.

---

## 3. What a feature says, and what it does not

A `.feature` file describes behaviour in the words of whoever cares about it. Method names, signatures, field names, types, status codes and encodings belong in the step definitions and in the types of `src/crates/`, where a reviewer sees them next to the code they describe.

A failure is named by its code — `EventStore.Concurrency`, `Command.RequestedAtMissing` — because the code is the contract and the sentence beside it is for whoever reads the log. Scenarios assert the code, never the wording.

Where a feature describes an interface rather than one implementation, say so in the narrative, keep the setup step neutral (`Given an event store`), and let the step definitions decide what is behind it. That is what lets a second implementation be held to the same scenarios instead of to a copy of them that drifts.

A `Rule:` earns a paragraph of narrative where the reason for it is not obvious from the scenarios. Write the reason, not the restatement.

---

## 4. Prose, in code and everywhere else

Comments say why, not what. The code already says what it does; a comment that repeats it is a second thing to keep true. Where a decision could reasonably have gone the other way, the comment says why it went this way — and where something was tried and rejected, that is worth a line too.

Plain words over jargon, and a whole sentence over an abbreviation. This holds in comments, in `.feature` files, in commit messages and in pull request descriptions. It is why this repository reads the way it does, and matching it is part of the work rather than a flourish on top.

An email address is always an email address: `emailAddress` in code, `EMAIL_ADDRESS` in a setting, "email address" in a feature, a comment or a page, and never `email` on its own. An email is what is sent or received. The two are different things, and a name that could be either leaves every reader to guess, and sooner or later one of them guesses wrong.

A commit message says what changed and why it changed, in paragraphs. What went wrong before, what it does now, and what was checked. Not a list of files: the diff already has those.

---

## 5. The layers hold

Dependencies point inwards — web and infrastructure onto application, application onto domain, domain onto nothing — each a crate of `src/crates/`, which depends on the crates inside it and on no other. The web crate names the infrastructure's only where it builds the site (`server.rs` and the programs of `src/bin`). The steps of the domain, the application and the infrastructure name nothing of the web tier's crate or its steps, which `specs/application/layers.feature` holds, since Cargo cannot hold it for a spec.

`specs/web/` is held to a harder rule than any layer: it imports **nothing** of the repository, `src/` and every other spec folder alike, and knows the site only by its address. The site is started as a process of its own, and what a scenario needs that no page gives it is done through the site's guarded test control (`docs/SETUP.md` §8.3), never by reaching into the code. A scenario that can only be written by naming something of the web crate belongs in `specs/web-units/` instead, and a scenario that can be written against the site alone belongs in `specs/web/`.

Cargo and ESLint enforce this, so breaking it fails the build rather than being noticed in review. One thing they do not: a file of `specs/web` brought in by its path (`#[path]`, `include!`) is not a dependency, and nothing checks it, so that is for review to catch. If a rule is in the way, the thing to question is the design, not the rule.

---

## 6. Before saying it is done

```bash
npm run typecheck
npm run lint
npx prettier --check .
npm run test:changed
```

`npm run test:changed` runs the scenarios in the feature files this branch has touched, and none of the others. Cucumber for JavaScript carries out the specs of the repository's own tooling, and `test:tooling` and `test:changed` both go through `scripts/test/run-cucumber.mjs`. It looks in all four places a change can be — committed on the branch, staged, in the working tree, and not yet added at all — so a feature still being written counts the same as one that landed three commits ago. Every other feature file under `specs/` is the site's, carried out by cargo and not by Cucumber for JavaScript, so `test:changed` leaves them out and says so, and on a branch that changed nothing else it fails, since a run of nothing must not read as passing: for those, run them with cargo (below), and `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` in `src/`, in place of it.

A change under `src/crates/`, whatever else it changes, is also checked with `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` in `src/`, and the site is run against the features of `specs/web`: those the change reaches, the features of the pages and routes it touches, and all of them where it changes what every page stands on, such as the server, the layout or the languages. With the database up (`npm run db:up`) and the admin and the help built (`npm run build:admin:alongside` and `npm run build:help`), they are run in `src/` with `cargo test --locked --test web -- --input` and the feature files named, from the root of the repository, which builds the site's programs first and starts the site that cargo built in `src/target/debug`.

The CI workflow does all of this again on the pull request, and more widely (`docs/SETUP.md` §13): the lint, the typecheck and the tooling's scenarios, rustfmt, Clippy, and every feature of the site's under `specs/`, those of `specs/web/` against the running site, the `@browser` scenarios included. Running what the change reaches by hand first still tells whoever makes it sooner than a runner does.

It is narrowed because the whole suite takes long enough that running it after every change holds the work up, and nearly all of what it runs has nothing to do with the change in front of it. A gate that slow stops being run, which is worse than a gate that is narrow.

Nothing is given up by narrowing it, because the CI workflow runs every scenario, the `@browser` ones included, against a real database, on every pull request, split across runners of their own so that the run takes less time. It does not run them again on `main`, which a pull request only reaches once its scenarios have passed; `browser.yml` runs every `@browser` one on request, from the Actions page, on whichever branch is chosen, and on no schedule. So a change under `src/crates/` with no feature file beside it is seen by its pull request's run, and the scenarios in a feature file that is new or changed are still worth running by hand, with that feature file named, to see them go red sooner than a runner shows it. Everything else is still what has to pass before anything reaches `main`. It is simply not what has to pass before saying a morning's work is done.

During development an agent runs only the feature files that are new or modified, and never the whole suite, whatever the change touches: not `npm test`, not `npm run test:without-web`, and not `npm run test:web` or the runner of `specs/web` without a feature file named. Where a change reaches further than its own feature, such as anything under a spec's `support/`, anything the domain's `events.rs` holds, or anything most of the suite is standing on, say so plainly and leave the rest to the CI workflow, which runs every scenario on the pull request. Judgement about whether to run more than that belongs to the person at the keyboard, who asks for it.

Where something changed under `src/crates/` with no feature file changed beside it, name the feature to run, with cargo:

```bash
cargo test --locked --test web -- --input specs/web/common/language/language.feature    # in src/
cargo test --locked --test application -- --input specs/application/mediator.feature    # in src/
cargo test --locked --test application_over_postgres -- --input specs/application/ports/sessions.feature    # in src/
cargo test --locked --test infrastructure -- --input specs/infrastructure/config.feature    # in src/
cargo test --locked --test web_units -- --input specs/web-units/page/theme.feature    # in src/
```

Where a database is not available, say which scenarios were not run rather than leaving it to be assumed. Say too when only the changed features were run, because "tests pass" means something narrower than it used to.

A new scenario is worth only as much as its ability to fail. Check it by breaking the code it describes and watching it go red, then put the code back. A scenario that passes against a deliberately broken implementation is worse than no scenario, because it says something is covered when it is not.

Report what happened, including what did not work, and say which command was run and what it said. "Tests pass" when they were not run, or when some were skipped, costs more than it saves, and a command with its output can be checked where the claim alone cannot.

---

## 7. When a review is asked for

A review is run when somebody asks for one, and not otherwise, except as a step of the work on an accepted feature (§1). It is not a step that happens on its own on the way to a pull request, and a change with no feature of its own, such as a fix, waits to be asked.

Before a pull request is created, ask whether a review should be run first, and wait for the answer. A review of the branch is cheaper to act on before the pull request exists than after, when others may already be reading it. If the answer is yes, run it and leave the pull request until its findings have been dealt with; if the answer is no, create the pull request. Being asked for a pull request is still the request to create it, and the question is only whether to review first. Where the review was already run as a step of §1 and its findings dealt with, there is nothing to ask: say so, and ask only about the commit, the push and the pull request.

When a pull request has been opened, say so, and give the line that runs a review of it with the number filled in, for whoever skipped the review before or wants another:

```
/code-review 123
```

Wait for CI to go green first, and say so: a review of code that does not yet pass its own scenarios spends itself on faults the scenarios were about to name. Reminding is the whole of it — whoever opened the pull request decides whether the review happens.

Its report is written to the top of `code-review.md`, above whatever is already there, with a `---` line between the new report and the ones before it, so that the newest is the first thing read and nothing earlier is lost. The file is not committed; `.gitignore` keeps it out. A report's heading says when the review was run, then comes a heading for each file by its path from the root of the repository, and under each the status and what was found.

A reviewer told to find faults will report some that are not, so a finding is checked against the code before it is acted on, and one that turns out to be wrong is recorded as wrong rather than quietly dropped. A finding that stands is either fixed or answered with the reason it stands.

---

## 8. Scope

Do what was asked. Where something else is wrong, say so and leave it: a change that quietly fixes three other things is a change nobody can review. Where a decision could go two ways and both are defensible, make one, say which, and say what would change if it went the other way.

Git is nobody's but the author's. Nothing is staged, committed, pushed, force-pushed, or opened as a pull request without being asked for in those words, each time: being asked to commit is not being asked to push, and being asked once is not being asked again. Being asked for a pull request is the exception in one direction: a pull request needs its work committed and its branch pushed, so asking for one is asking for both, with no more asking, and the same is true of a branch made for it. It is not asking for a force-push, which a rebase makes necessary and which is asked for as such. Work is done, checked, and left in the working tree, with what is there said plainly. When asked to commit what is staged, commit what is staged: exactly that, with nothing added to the index first, and unstaged work left alone. Where a review or a fix changes files, say which, and leave the staging to whoever asked.

An issue is closed by the merge of the pull request that says it fixes it, and never by hand, even where all its work is merged under other numbers. Where an issue is left open that should not be, say so, and leave the closing to a person.

---

## 9. The site is in production

The site is live and holds real events, so it is no longer a greenfield site where whatever was written first can be rewritten to what is wanted now. A change to a domain event that already exists is weighed before it is made, not after, and the weighing is part of the work.

**The event store is read-only.** Under no circumstances is an event rewritten, renamed, reordered or deleted. There are two exceptions, each made so that nothing of a person is kept. Forgetting an account (`account_event_sealing.rs`): in the transaction that keeps the event recording it, the name, the email address and the Google account in that account's events are rewritten to what a forgotten account is called. Anonymising a player (`player_event_anonymising.rs`): in the transaction that keeps the event recording it, the name, the slug and the world ranking name in the events that added and updated that player in that tournament are rewritten to what an anonymised player is called, and the world ranking player they were tied to is rewritten to nothing; and the same name, wherever it is written out whole, is rewritten to that anonymous name in the titles, comments and slugs of that tournament's commentaries and in the titles, descriptions and slugs of its manager notes, and of any other tournament's commentaries and notes the administrator chose to have it taken out of (`WRITING_REWRITTEN`). Each changes those fields and nothing else about an event, and no other change is made to a kept event. Every other change to what the site keeps is a new event, and the events already kept stay as they were written, since the read models, the accounts and the tournaments are all made from them.

- **An event may gain fields, and only ones it can do without.** A reader of an event has to cope with the field being absent, since the events kept before it was added do not have it. `events.rs` in the domain says the same of how a kind is read back.
- **Anything else is a new version of the event.** Where a change cannot be made by adding properties alone — a field renamed, removed or changed in meaning, or one that cannot be absent — the event is not edited. A second kind is made beside it, named for the first with `-v2` after, then `-v3`, and so on: `tournament-created-v2`. A name with no `-v` and a number after it is version 1, so no kept event has to be renamed to say so.
- **Both versions stay readable for as long as the site runs.** The registry keeps the reader of the old kind so that the events already kept can be read back, and the aggregate that applies them applies both. The old kind is no longer written once the new one is, and nothing makes the old events into new ones.
- **An event that holds something personal is named to forgetting.** A new version of an account event that holds a name, an email address or a Google account is added to `PERSONAL` in `account_event_sealing.rs` with its fields, or forgetting an account would leave them in it. `account_keys.feature` fails for a kind of account event that is neither in `PERSONAL` nor listed as holding nothing personal (`HOLDING_NOTHING_PERSONAL`, in `specs/infrastructure/support/postgres/keeping_accounts.rs`), so a new version is not forgotten by leaving it out. It sees kinds and not fields: a personal field added to a kind already listed as holding nothing personal is not caught, so adding one means moving that kind from the list to `PERSONAL`.
- **An event that holds a player's name is named to anonymising.** A new version of a tournament event that holds a player's name, slug or world ranking name is added to the kinds `player_event_anonymising.rs` rewrites, with its fields. `player_event_anonymising.feature` fails for a kind of tournament event that is neither rewritten nor listed as holding no player's name. It sees kinds and not fields, so adding a player's name to a kind already listed means moving that kind.
- **A name is never reused,** for another kind or for another version.
- **A change to an event says so in its feature,** with a scenario that reads an event as it was kept before the change, so that the old shape is held to the same scenarios as the new. A scenario written only against the new shape would pass while the old events could no longer be read.
- **Tables whose names begin with `import` are never touched.** `import_errors`, `imported_users`, `imported_tournaments`, `imported_players` and `imported_competitions`, and any made later with such a name, are what the import keeps, and nothing else reads them. A migration does not alter, rename, empty or drop one, however much it would tidy the schema, and nothing but the import writes to one. Where one looks wrong, say so and leave it.
- **The database schema is the same:** `0001-initial.sql` is never edited, and a change is a migration after it (`docs/SETUP.md` §6.2). A migration may change a read model, which can be made again from the events, and never the events.

---

## 10. Working with Claude Code

**This file is advice, and advice can be set aside.** Claude Code reads it as context, and may decide a line does not apply; it is not enforced. What must never happen, an event rewritten (§9), a table whose name begins with `import` touched, a push nobody asked for (§8), is better held by something that holds it more firmly than a sentence does: Cargo and ESLint for the layers (§5), and a hook or a permission rule in `.claude/settings.json` for an action. Three are there, and none of them is a wall:

- **Before an edit,** `scripts/claude/claude-guard.mjs` refuses one, or several at once, or a whole file written, to `0001-initial.sql`, and to a migration with a statement that changes a table the import keeps (§9): an alteration, a rename, a truncation, a drop, a write, an index or a trigger, and not a comment or a query that only reads one. It is specified in `specs/tooling/claude/claude-guard.feature`. **It does not see a file changed through the shell**: `sed -i`, a redirect or a script changes `0001-initial.sql` without it being asked, and a rule on the shell would be a guess at what a command does. It holds those two rules through the editing tools and no more, and an event being rewritten is not something an edit to a file says, so that one is still only advice.
- **Before Claude Code says it has finished,** `scripts/claude/claude-stop-check.mjs` runs `npm run typecheck` and `npm run lint` where the changed code is not what it was when they last passed, and sends it back with what they said if either fails (§6). It does that once a turn, and does not run the scenarios. A failure it finds may be in code that was changed before this turn began, since the checks are of the whole repository, and it is let finish the second time it is sent back. It has no feature of its own, since what it runs is the checks that already have them.
- **Before a force-push,** a permission rule asks the person at the keyboard each time. A stage, a commit, an ordinary push, `gh pr create` and `gh pr merge` are let through without asking. A rule cannot tell whether a pull request was asked for, which is the one case §8 allows a commit and a push without more asking; what keeps a stage, a commit, a push or a pull request from being done unasked is the sentence in §8 and not the rule, so they are only as held as advice is. §8 does not name a merge, so nothing written here or in the rule holds `gh pr merge`. The rule covers `git push` with `--force`, `-f` or a `+` before a branch, and the GitHub tools that push, write a file, or open or merge a pull request.

A line that has been made louder and is still missed belongs in one, not in capitals, since emphasis mostly gets a rule applied where it does not belong.

**What is written here is what the repository cannot say for itself.** Where a thing can be read from the code, it is not described here, because it would be a second thing to keep true and Claude Code reads the code. Keep this file under 200 lines, which is where Claude Code's own guidance says adherence starts to fall, and say each thing in words that can be checked: "run `npm run test:changed`" and not "test your changes". `CLAUDE.md` stays a pointer to this file, so there is one place to look.

**One task to a session.** Start a fresh one, with `/clear`, between tasks that have nothing to do with each other, so that what was true of the last does not weigh on the next. When a correction has failed twice, do not make a third on top of the two: clear, and write one prompt that says what the two attempts showed. `Esc` stops Claude Code and keeps what it has done so far, and `/rewind` goes back to a point before something went wrong.

**A subagent is for work that can stand apart:** a search whose output would bury the session, jobs that can run side by side, or a review by something that has not seen the code it reviews (§7). It is not for a better answer to the same question. Each starts knowing nothing and costs tokens of its own, so a small job is not worth one.
