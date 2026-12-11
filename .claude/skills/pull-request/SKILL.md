---
name: pull-request
description: Review the branch with /code-review, fix every finding that stands, check the change as AI.md §6 says, then commit, push and open a pull request on CroquetScores/croquetscores.com. Use only when the person types /pull-request.
argument-hint: "[a review level, and --max-findings <n>]"
disable-model-invocation: true
---

# Review, fix, then open a pull request

Typing `/pull-request` is asking for a review of the branch, for its findings to be fixed, and for a pull request. It answers the question `AI.md` §7 says to ask before a pull request, whether to review first, with yes, and it is the request for a pull request that `AI.md` §8 says allows the commit and the push it needs, with no more asking. It is not a request to force-push or to merge: neither is done.

What was typed after it: `$ARGUMENTS`

Only a review level (`low`, `medium`, `high` or `xhigh`) and `--max-findings <n>` go on to `/code-review`. Anything else is left out, and said to be: a target, such as a pull request's number or a path, would review something other than this branch; `--comment` has no pull request to post to yet; `--fix` would apply findings before step 3 has checked them; and `max` and `ultra` are the costliest reviews, run only when asked for by name, which is for `/code-review` itself.

## 1. What is being put up

Fetch first, `git fetch origin main`, so that what `origin/main` says is what `main` is now, and the commits already merged are not taken for the branch's own.

Look at the branch: `git status`, `git log origin/main..HEAD` and `git diff origin/main...` with the working tree. Where there is nothing on the branch and nothing in the working tree, say so and stop.

Where the branch is `main`, make a branch for the work first, named for what it does, and carry the work in the working tree onto it. Where local `main` has commits that `origin/main` does not, they go onto the new branch with it, and local `main` is left ahead of `origin/main`: say so, list them, and ask whether they belong in this pull request, rather than putting them up, or leaving `main` behind them, without a word.

Where the working tree holds changes that have nothing to do with the rest of the work, say which, and ask whether they go in, rather than putting them in a pull request about something else (`AI.md` §8).

## 2. Review it

The review sees what `git diff` shows, and a file git does not track yet is not in it. Mark each untracked file that belongs to the work with `git add -N <file>` (intent to add, which stages nothing of what it holds), so that the review reads it as a new file. Leave out anything that does not belong, as step 1 found.

Run the review with the Skill tool, `skill: "code-review"`, passing on only the level and `--max-findings` let through above, so that it reviews the branch and its working tree. Wait for its findings.

Write the review's report to the top of `code-review.md`, as `AI.md` §7 says, whatever it found: a review that found nothing is recorded as having found nothing. Where it found nothing, say so and go on to step 4.

## 3. Fix every finding

A reviewer told to find faults reports some that are not, so each finding is checked against the code before it is acted on (`AI.md` §7):

- a finding that stands is fixed, in the way `AI.md` asks of any change: behaviour that changes is specified in its feature file first (§1), and the layers hold (§5);
- a finding that turns out to be wrong is not fixed, and is reported as wrong, with the reason, rather than dropped without a word.

Add what became of each finding to the report in `code-review.md`.

Fixes are not reviewed again: the review is run once, and a second is for whoever asks for one on the pull request (step 6).

## 4. Check it

Run what `AI.md` §6 says has to pass before saying it is done, for what the branch and the fixes changed, and nothing more: the changed features and never the whole suite. Where something fails, fix it and run it again. Where something cannot be run, such as a scenario that needs a database that is not up, say which, and go on: it goes in the pull request's description too.

Where every feature file that changed is a Rust one, under `specs/rust/`, `npm run test:changed` runs nothing and exits with a failure on purpose, so that a run of nothing does not read as passing. That is not a failure to fix: run `npm run test:rust`, and `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` in `rust/`, in its place, as §6 says. Where nothing that changed is code or a feature, such as a change only to documents or to a skill, say that there were no scenarios to run, rather than running `test:changed` for nothing.

Where a check still fails and cannot be fixed without going beyond the work, stop before the pull request and say what failed, with the command and what it said.

## 5. Open the pull request

Commit the work and the fixes, with messages that say what changed and why, as the repository's history does, and end each with the attribution line the session gives for commits. Push the branch, without force: `git push -u origin HEAD` where it has no upstream yet, as a branch made in step 1 has not, and `git push` where it has. Where a push is refused because the remote has moved, stop and say so rather than force-pushing.

Where the branch already has an open pull request, the push is all it needs: do not open a second, and say that the existing one was updated, with its address.

Otherwise open one against `main`, with the body written to a file in the scratchpad:

```bash
gh pr create --base main --title "<title>" --body-file <body file>
```

The title says what the change does in plain words, as the repository's other pull requests do. The body says what changed and why, then what the review found: each finding fixed, each found to be wrong and why, and anything that was not run. It ends with the attribution line the session gives for pull requests.

## 6. Say what happened

Give the pull request's address as a link, and say:

- what the review found, and which findings were fixed and which were found to be wrong;
- which files the fixes changed;
- which checks were run, with what they said, and which were not;
- that CI will run on the pull request, and that while `.github/ci-target` says `rust` it only builds the Rust site, so the scenarios run here are the only ones run.

Then, as `AI.md` §7 asks, give the line that reviews the pull request again, with its number filled in, for whoever wants a second review of the fixes, and say to wait for CI to go green before running it:

```
/code-review <number>
```
