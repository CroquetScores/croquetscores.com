---
name: pull-request
description: Review the branch with /code-review, fix every finding that stands, check the change as AI.md §6 says, then commit, push and open a pull request on CroquetScores/croquetscores.com. Use only when the person types /pull-request.
argument-hint: "[a review level, and --max-findings <n>]"
disable-model-invocation: true
---

# Review, fix, then open a pull request

Typing `/pull-request` is asking for a review of the branch, for its findings to be fixed, and for a pull request. It answers the question `AI.md` §7 says to ask before a pull request, whether to review first, with yes, and it is the request for a pull request that `AI.md` §8 says allows the commit and the push it needs, with no more asking. It is not a request to force-push or to merge: neither is done.

What was typed after it: `$ARGUMENTS`

Only a review level (`low`, `medium`, `high` or `xhigh`) and `--max-findings <n>` go on to `/code-review`. `/code-review` keeps a `--max-findings` it is given for every review after, until it is given `--max-findings default`, so where one was passed, say so at the end (step 6), and that `/code-review --max-findings default` puts it back. Anything else is left out, and said to be: a target, such as a pull request's number or a path, would review something other than this branch; `--comment` has no pull request to post to yet; `--fix` would apply findings before step 3 has checked them; and `max` and `ultra` are the costliest reviews, run only when asked for by name, which is for `/code-review` itself.

## 1. What is being put up

Fetch first, `git fetch origin main`, so that what `origin/main` says is what `main` is now, and the commits already merged are not taken for the branch's own.

Look at the branch: `git log origin/main..HEAD` and `git diff origin/main...` for what is committed on it, `git diff HEAD` for what is changed in the working tree and not committed, and `git status` for files git does not track yet. Where there is nothing on the branch and nothing in the working tree, say so and stop.

Where the branch is `main`, make a branch for the work first, named for what it does, and carry the work in the working tree onto it. Where local `main` has commits that `origin/main` does not, they go onto the new branch with it, and local `main` is left ahead of `origin/main`: say so, list them, and ask whether they belong in this pull request, rather than putting them up, or leaving `main` behind them, without a word.

Where the working tree holds changes that have nothing to do with the rest of the work, say which, and ask whether they go in, rather than putting them in a pull request about something else (`AI.md` §8).

## 2. Review it

The review sees what `git diff` shows, and a file git does not track yet is not in it. Mark each untracked file that belongs to the work with `git add -N <file>` (intent to add, which stages nothing of what it holds), so that the review reads it as a new file. Leave out anything that does not belong, as step 1 found. Where the skill stops before step 5, take the marks off again with `git reset -- <file>`, so that nothing is left staged that nobody asked to stage (`AI.md` §8).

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

Where every feature file that changed is one of the site's, which is every one under `specs/` but the tooling's in `specs/infrastructure/claude/` and `specs/infrastructure/scripts/`, `npm run test:changed` runs nothing and exits with a failure on purpose, so that a run of nothing does not read as passing. That is not a failure to fix. In its place, run each changed feature's own target, and not `npm run test:without-web` or `npm run test:web`, which test the whole workspace: a feature's target is the `[[test]]` in a crate's `Cargo.toml` under `src/crates/` whose `path` is the feature's steps file, run in `src/` with `cargo test --locked -p <crate> --test <name>`, and a feature of `specs/domain`, of `specs/infrastructure` or of `specs/web` is run by the one runner of each, and one of `specs/application` by whichever of its two runners carries it out, with `cargo test --locked --test domain -- --input <the feature file>`, `cargo test --locked --test infrastructure -- --input <the feature file>`, `cargo test --locked --test web -- --input <the feature file>`, or `cargo test --locked --test application -- --input <the feature file>` or `cargo test --locked --test application_over_postgres -- --input <the feature file>`, in `src/`. Then run `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` in `src/`, as §6 says. Where a changed feature has no target, say so, and that it was not run. Where nothing that changed is code or a feature, such as a change only to documents or to a skill, say that there were no scenarios to run, rather than running `test:changed` for nothing.

Where a check still fails and cannot be fixed without going beyond the work, stop before the pull request and say what failed, with the command and what it said.

## 5. Open the pull request

Commit the work and the fixes, with messages that say what changed and why, as the repository's history does, and end each with the attribution line the session gives for commits. Push the branch, without force, with `git push -u origin HEAD`, which pushes it to a branch of the same name on GitHub and makes that its upstream, whatever it tracked before: a branch made from `origin/main` tracks `origin/main`, and a plain `git push` would be refused or go to the wrong place. Where a push is refused because the remote has moved, stop and say so rather than force-pushing.

Find out whether the branch already has a pull request with `gh pr view --json number,url,state`, which fails where it has none. Where it has one that is open, the push is all it needs: do not open a second, and say that the existing one was updated, with its address.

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
- that CI will run on the pull request, and that it runs every scenario, `@browser` ones included.
- where `--max-findings` was passed on, that `/code-review` keeps it for later reviews, and that `/code-review --max-findings default` puts it back.

Then, as `AI.md` §7 asks, give the line that reviews the pull request again, with its number filled in, for whoever wants a second review of the fixes, and say to wait for CI to go green before running it:

```
/code-review <number>
```

## 7. Ask whether to go back to main

Once the pull request is open, or the open one updated, ask whether to check out `main` and delete the pull request's branch, and wait for the answer. Ask it as a question of its own, at the end, naming the branch.

Where the answer is yes, first look at the working tree with `git status`. Where it has changes the switch would carry onto `main`, such as files the pull request left out, say which, and ask before switching; where the answer is no, stay on the branch.

Then:

```bash
git switch main
git pull --ff-only
```

Where `git pull --ff-only` is refused, local `main` has commits `origin/main` does not, such as ones step 1 found and left there. Stay on `main`, say so, list them, and leave it to the person: do not reset, merge or rebase `main` to make the pull go through.

Then delete the local branch:

```bash
git branch -d <branch>
```

Only the local branch is deleted. The branch on GitHub is the pull request's, and goes when it is merged, so it is left alone. `git branch -d` deletes a branch only once everything on it is on its upstream, which step 5 made `origin/<branch>` and pushed to. Where it refuses, check what the upstream is with `git rev-parse --abbrev-ref <branch>@{u}` and what is not on it with `git log <branch>@{u}..<branch>`, and say so; leave the branch rather than deleting it with `-D`.

Where the answer is no, leave the branch checked out as it is.
