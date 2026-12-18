# Security

Croquet Scores is one website, croquetscores.com, run by one person. This page says how to tell them about a security problem, and what happens after you do.

## What this covers

The site at croquetscores.com and the code in this repository. There are no versions to support: the site runs what is on `main`, so a fix is made there and deployed, and there is nothing older to fix as well.

## How to report a problem

**Do not open a public issue, pull request or discussion about it.** The repository is public, and so is anything written in it, so a problem described there can be used against the site before it is fixed.

Report it privately, in either of these ways:

- **On GitHub,** under the repository's **Security** tab, with **Report a vulnerability**: <https://github.com/CroquetScores/croquetscores.com/security/advisories/new>. This is the better way, because the report, the conversation about it and the fix are kept together, and private until the fix is out.
- **By email,** to <croquetscores@gmail.com>, if you would rather not use GitHub.

Say what you found, where, and what someone could do with it. The steps that show it happening are the most useful part of a report, along with the page or address it happened on and what you expected instead.

## What to expect

- **An answer within seven days,** saying the report has been read. The site is run by one person, so it may take that long, and it is usually sooner.
- **A decision,** once the problem has been looked at: whether it is one, how serious it is, and what will be done. A report that is declined is told why.
- **Word of the fix,** when it is deployed. The report is then published as a security advisory, so that anyone running their own copy of the code knows to update it.

You are credited in the advisory by the name you choose, unless you would rather not be. There is no reward for a report: this is a site run for the croquet community, without the money for one.

Please keep the problem to yourself until the fix is deployed, or for ninety days from your report if it has not been by then, so that it is not used against the site in the meantime.

## Looking for problems

The site is live, and holds the tournaments, scores and accounts of real people. Look for problems in a copy of your own wherever you can: `README.md` says how to run one, and it is the same code. On the live site:

- Use only an account of your own, and never look at, change or delete anything that belongs to someone else. Where you find you could, stop there and report it.
- Do not run automated scanners against it, and do nothing that would slow it down or take it offline.
- Do not try to trick the people who run it or use it into anything.

A problem found within these limits, and reported as this page asks, is welcome, and will not be held against whoever found it.

## What is already known

Some of the work on making the site harder to attack is known and not yet done, and is [issue 1611](https://github.com/CroquetScores/croquetscores.com/issues/1611): the page policy still lets the pages' own inline scripts run, three headers, `Referrer-Policy`, `Permissions-Policy` and `Cross-Origin-Opener-Policy`, are not sent, and there is no `/.well-known/security.txt`. What is listed there need not be reported again.
