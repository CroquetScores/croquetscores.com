# emailing-tournaments-added.md — The tournaments added in the last day, emailed each Australian morning

At four in the morning in Sydney a script reads the tournaments of croquetscores.com and gateballscores.com created in the last 24 hours, and emails the list to `ADMINISTRATOR_EMAIL_ADDRESS`, so that what is new on the site is seen without going looking for it. The reasons, and every rule it keeps, are in `specs/infrastructure/tournaments_added_cli.feature`; this is how to set it up and look after it.

It runs **on the Kamatera server**, as `deploy`, from cron, beside the summary of the log (summarising-the-log.md), and needs the same settings the site has (the database and the mail server), which `withsettings` gives it. It needs nothing else.

## 1. What each run does

1. Reads the tournaments created at or after 24 hours before it runs, and before it runs, from the tournaments read model. A run that does not happen loses that day: it is not made up the next morning.
2. Emails them, in two sections, croquetscores.com first and gateballscores.com second, each tournament linked to its page in the admin and said with its sport, its days, its country, whether it is national or international, and whether it has been archived since. A try website's tournaments are left out. **It sends an email on a day with none added too**, saying so under each website's heading, so that a day without an email is the day to look into.

Where the tournaments cannot be read, the email says that, and the run fails. Where the email cannot be sent the run fails, and says so in its log.

## 2. Setting it up

Do this once, as `deploy`, after a deploy that brought the program, which is the one that brought migration `0039-tournaments-created-at.sql`.

### Run it once by hand

```bash
cd /srv/croquetscores/site &&
withsettings src/target/release/croquetscores-email-tournaments-added
```

It prints how many tournaments it found, and a line more only where something went wrong. Look in the inbox of `ADMINISTRATOR_EMAIL_ADDRESS`: an email headed `Croquet Scores tournaments added for` and the date of the run in UTC should be there, which before ten or eleven in the morning in Sydney is yesterday's date there, as the summary of the log's is.

## 3. Running it every Australian morning

```bash
crontab -e
```

Add the line at the bottom, under the summary's. It runs at the same time, `0 17` UTC, which is four o'clock in the morning in Sydney in summer and three in winter (summarising-the-log.md §3 says why it is left as it is), so that the two emails arrive together. The log is the last run's only:

```
0 17 * * * cd /srv/croquetscores/site && withsettings src/target/release/croquetscores-email-tournaments-added > /home/deploy/tournaments-added.log 2>&1
```

## 4. Knowing it is working

- **An email every day.** None by nine means look at `cat ~/tournaments-added.log`, which says the step and why.
- **The log's last line** says how many tournaments the last run found, or why it failed. It is overwritten each Australian morning.

## 5. What this does not do

- **It does not keep what it sent.** The email is the record. The tournaments themselves are at `/admin/administrator` and on the site.
- **It does not say who created a tournament.** Its page in the admin says who manages it.
