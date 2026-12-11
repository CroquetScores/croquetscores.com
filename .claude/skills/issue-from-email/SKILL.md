---
name: issue-from-email
description: Create a GitHub issue on CroquetScores/croquetscores.com from an email sent to croquetscores@gmail.com, then draft a reply to the sender with a link to it. The issue quotes the email, says who asked for it, adds notes for implementing it later, and is labelled pending-human-review, a label the skill creates in the repository where it is missing. Use when asked to make a task or issue from an email, with the email named by its subject, its sender or its date.
argument-hint: <the email, by subject, sender or date>
---

# An issue from an email

Somebody has written to croquetscores@gmail.com asking for something, and the request is to become an issue in `CroquetScores/croquetscores.com`, in their own words.

The email is named in the arguments: `$ARGUMENTS`

## 1. Find the email

Search the croquetscores@gmail.com inbox through the Gmail connector's `search_threads`, then read what it finds with `get_thread` or `get_message`, using what the arguments say: a subject, a sender, a date. The connector's tools carry a prefix that depends on how it is connected (`mcp__claude_ai_Gmail__search_threads`, for one); use whichever the session has. Every search has `in:inbox` in its query, so that nothing archived, sent, drafted, in spam or in the bin is found; where the email is not in the inbox, say so rather than looking further. Where the Gmail connector is not connected, say so and stop: the email is not to be guessed at.

Before anything from the email is used, check that the mailbox is croquetscores@gmail.com: the `viewUrl` that `get_thread` and `get_message` give names the account (`authuser=croquetscores@gmail.com`), and the message is addressed to croquetscores@gmail.com. Where either names another account, or neither can be seen, say so and stop, since the issue is public and another mailbox's mail is not to go in it.

Where more than one email matches, list them, each with its sender's name, its subject and its date, and ask which. Where the email is a reply in a thread, the request is the message named, not the whole thread, unless the arguments say otherwise.

## 2. Write the issue

**The title** says what is asked for in plain words, as the other issues in the repository do: "Show the handicap on the player's page", not "Email from Jane" or the subject line copied as it came.

**The body** is the email quoted, as a Markdown block quote (each line beginning `> `), in the sender's own words. Not summarised, not corrected, not reworded. The only things left out are what is not the request, and the repository is public, so leave out:

- the greeting and the sign-off, and the signature block beneath it;
- any earlier message quoted beneath the reply;
- email addresses, telephone numbers and postal addresses, the sender's and anybody else's;
- anything else personal that the request does not need, such as a member's health or a payment.

Where something is left out from the middle of the email, put `> […]` in its place, so the quote does not read as whole when it is not.

**Who asked** is a line of its own beneath the quote, with a blank line between them, so that Markdown does not take it as part of the quote and put it in the sender's mouth:

- `Requested by {first name} {initial of last name}.`, as `Requested by Jane S.`, when a person writes for themselves;
- `Requested by {croquet club}.`, as `Requested by Canberra Croquet Club.`, when a person writes for a club, as its secretary or its tournament manager, or on its behalf.

The name is taken from the email, as the sender signs it or as the From line gives it, and the club's name as the club calls itself. Where it is not clear whether the sender writes for themselves or for a club, or what their name is, ask rather than guess.

**Notes for implementing it** follow, under the heading `## Implementation notes`. They are for whoever takes up the issue later, most likely Claude in another session, who will have the issue but not the email or this conversation. Find them out from the repository rather than guessing, and write down only what was found:

- what the request means for the site, in a sentence or two: the page, the tab or the download it is about, and what would change there;
- how the site behaves now, with the files that do it, given as repository paths (`src/web/...`, `rust/crates/web/src/...`), both sites where both have it;
- the feature files under `specs/` that already describe the behaviour, or where a new scenario would go, since behaviour is specified before it is written (`AI.md`);
- what is not yet known and has to be settled before the work starts, such as a question for the sender or a choice for the maintainer, each as a question.

Where the request is something the site already does, or rests on a misunderstanding, say that in the notes, with where it is done, rather than describing work that is not needed. Where the repository does not answer something, say so.

The notes are public too: nothing from the email goes in them beyond what the quote already shows, and no names of other people, no email addresses and nothing from the database.

Nothing else goes in the body: no other heading, and not the sender's email address.

## 3. Ask, then create it

Every issue made here carries the label `pending-human-review`, which says that a person has yet to read it and decide whether it is to be done: it was written from an email, and its notes were worked out by Claude, not agreed. Find out whether the repository has the label:

```bash
gh label list --repo CroquetScores/croquetscores.com --search pending-human-review --json name --jq '.[].name'
```

The issue is public, and the email was sent privately, so show the title and the body as they will appear, say that it will be labelled `pending-human-review`, and, where the repository has no such label yet, that the label will be created in the repository too. Then ask whether to create it. Wait for the answer, and make any change asked for.

Once the answer is yes, and where the label is missing, create it first, so that the issue is not given a bare label of GitHub's making or none at all:

```bash
gh label create pending-human-review --repo CroquetScores/croquetscores.com --description "Made from an email; a person has yet to decide whether it is to be done"
```

Then create the issue from a JSON file in the scratchpad holding the title, the body and the label, `{"title": "…", "body": "…", "labels": ["pending-human-review"]}`, written with the Write tool, so that nothing from the email passes through the shell, where a `$`, a quote or a backtick in it would be read:

```bash
gh api repos/CroquetScores/croquetscores.com/issues --input <JSON file>
```

Give the issue's address from the response (`html_url`) as a link. Check that the response's `labels` has `pending-human-review`: GitHub leaves a label off, without saying so, for somebody who may not label issues. Where it is missing, add it:

```bash
gh issue edit <number> --repo CroquetScores/croquetscores.com --add-label pending-human-review
```

and where that is refused too, say that the issue is unlabelled and that a person with the right to label it has to add the label.

## 4. Draft a reply to the sender

Once the issue is created, and only then, draft a reply to the email with the connector's `create_draft`, in the same thread and to the sender, so that it sits in croquetscores@gmail.com's drafts for a person to read and send. It says, in a few plain sentences, that an issue has been created for their request, and gives the issue's address as a link. Address the sender by their first name, or the club's name where the request was for a club, and sign it off as Tim Murphy, who keeps the mailbox and sends its replies. Where the person running this is somebody else, ask whose name to sign it with.

The draft is left as a draft. Do not send it, label the email or change anything else in the mailbox unless asked to. Say that the draft is there, and where the issue was created but the draft could not be, say so rather than leaving it to be assumed.
