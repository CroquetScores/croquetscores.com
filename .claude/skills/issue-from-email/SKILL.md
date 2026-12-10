---
name: issue-from-email
description: Create a GitHub issue on CroquetScores/croquetscores.com from an email sent to croquetscores@gmail.com, then draft a reply to the sender with a link to it. The issue quotes the email and ends with who asked for it. Use when asked to make a task or issue from an email, with the email named by its subject, its sender, its date or a link to it.
argument-hint: <the email, by subject, sender or date>
---

# An issue from an email

Somebody has written to croquetscores@gmail.com asking for something, and the request is to become an issue in `CroquetScores/croquetscores.com`, in their own words.

The email is named in the arguments: `$ARGUMENTS`

## 1. Find the email

Search the croquetscores@gmail.com inbox through the Gmail connector (`mcp__Gmail__search_threads`, then `mcp__Gmail__get_thread` or `mcp__Gmail__get_message`), using what the arguments say: a subject, a sender, a date. Every search has `in:inbox` in its query, so that nothing archived, sent, drafted, in spam or in the bin is found; where the email is not in the inbox, say so rather than looking further. Where the Gmail connector is not connected, or is connected to a mailbox other than croquetscores@gmail.com, say so and stop: the email is not to be guessed at.

Where more than one email matches, list them, each with its sender's name, its subject and its date, and ask which. Where the email is a reply in a thread, the request is the message named, not the whole thread, unless the arguments say otherwise.

## 2. Write the issue

**The title** says what is asked for in plain words, as the other issues in the repository do: "Show the handicap on the player's page", not "Email from Jane" or the subject line copied as it came.

**The body** is the email quoted, as a Markdown block quote (each line beginning `> `), in the sender's own words. Not summarised, not corrected, not reworded. The only things left out are what is not the request, and the repository is public, so leave out:

- the greeting and the sign-off, and the signature block beneath it;
- any earlier message quoted beneath the reply;
- email addresses, telephone numbers and postal addresses, the sender's and anybody else's;
- anything else personal that the request does not need, such as a member's health or a payment.

Where something is left out from the middle of the email, put `> […]` in its place, so the quote does not read as whole when it is not.

**The last line** is a line of its own beneath the quote, saying who asked:

- `Requested by {first name} {initial of last name}.`, as `Requested by Jane S.`, when a person writes for themselves;
- `Requested by {croquet club}`, as `Requested by Canberra Croquet Club`, when a person writes for a club, as its secretary or its tournament manager, or on its behalf.

The name is taken from the email, as the sender signs it or as the From line gives it, and the club's name as the club calls itself. Where it is not clear whether the sender writes for themselves or for a club, or what their name is, ask rather than guess.

Nothing else goes in the body: no heading, no notes of your own, and not the sender's email address.

## 3. Ask, then create it

The issue is public, and the email was sent privately, so show the title and the body as they will appear and ask whether to create it. Wait for the answer, and make any change asked for.

Once the answer is yes, create it, with the body written to a file in the scratchpad so that nothing in it is read by the shell:

```bash
gh api repos/CroquetScores/croquetscores.com/issues -f title="<title>" -F body=@<body file>
```

Give the issue's address from the response (`html_url`) as a link.

## 4. Draft a reply to the sender

Once the issue is created, and only then, draft a reply to the email with `mcp__Gmail__create_draft`, in the same thread and to the sender, so that it sits in croquetscores@gmail.com's drafts for a person to read and send. It says, in a few plain sentences, that an issue has been created for their request, and gives the issue's address as a link. Address the sender by their first name, or the club's name where the request was for a club, and sign it from CroquetScores.

The draft is left as a draft. Do not send it, label the email or change anything else in the mailbox unless asked to. Say that the draft is there, and where the issue was created but the draft could not be, say so rather than leaving it to be assumed.
