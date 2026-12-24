# Configuration

Every setting the website reads, which it must have, and what happens when one is wrong or lost. The settings are read once, at startup, by `config.rs` in the infrastructure's crate (`src/crates/infrastructure/src/config.rs`), and nothing else in the site reads the environment. `.env.example` is the list with no values.

**A setting that is wrong stops the site starting, and says every problem at once** rather than the first. That is deliberate: it is better to find a part-set mail server at deploy than after a week of emails written to files.

## What the site works out for itself

**Which website it is, what it is called, and the address its links point to are not settings.** The site reads which of its four websites a request is for from the host the reader typed (README.md §2). The name in the bars and emails, the sport, the try banner, the links in emails, and the host a request's `Origin` is judged against all follow from that. An email is queued with the website its request was for, and written with that website's name and address when the queue sends it.

- Nothing about them goes in `/etc/croquetscores/environment`. The old `WEBSITE`, `SITE_NAME` and `CANONICAL_HOST` are gone; The site ignores a setting it does not know, so a leftover one does nothing, but delete it.
- **The proxy must forward the host the reader typed as `X-Forwarded-Host`,** and `TRUSTED_PROXY` must name the proxy, since that header is believed from the proxies named there and nowhere else. Caddy's `reverse_proxy` sets it by default (server-setup.md §5). Without it every request is for the proxy's own address, which is none of the four, and every page answers 421.
- A host that is none of the four, and not `localhost` or `127.0.0.1`, is answered `421 Misdirected Request`. A trailing dot (`croquetscores.com.`) and `:443` are taken as the same host.

## 1. Where the settings live

In the environment of the process. On the server that is a file the service reads, `/etc/croquetscores/environment`, owned by root and readable only by the account the site runs as and the operator (server-setup.md §6), and not the repository's `.env`. The site reads no `.env`: in development the npm scripts read it into the environment of what they start, and the service on the server does not start the site through them. **There is none on the server.**

The file is plain `NAME=value` lines, with no `export`. It is read in two ways: by systemd when it starts the site, and by your shell, for one command at a time, when you run a script with `withsettings` in front of it (deploying.md §1). **A value with a space, or with a character the shell treats specially such as `$`, `#`, `&`, `;` or `!`, is written in single quotes**, such as `ADMINISTRATOR_EMAIL_FROM_NAME='Tim Murphy'`. Without them the shell takes `Tim Murphy` as the value `Tim` for a command called `Murphy`, and says `Murphy: command not found`. **Do not put `NODE_ENV` in this file.** Loading the file exports every setting in it to whatever runs, and with `NODE_ENV=production` set, `npm ci` leaves out the development packages that the build of the admin needs (deploying.md §1). The site does not read it. Both readers take single quotes to mean "exactly what is inside". A value is written one of two ways and no other: in single quotes, or made only of letters, digits and `_ . / : @ % + = , -`, and with no backslash anywhere in the file. Those are read the same by both, and anything else, such as a bare `&`, `$` or space, or a value in double quotes, may be read differently by the shell and by systemd, and the first sign is a site that starts while every program run with `withsettings` fails. **Check the file whenever it is made or changed;** the first command prints the number of any line that breaks the rule, and the second the number of any line with a backslash in it, and nothing is printed when none does (neither prints the values, which are secrets):

```bash
grep -nvE -e "^[A-Z][A-Z0-9_]*=('[^']*'|[A-Za-z0-9_./:@%+=,-]*)$" -e '^#' -e '^$' /etc/croquetscores/environment | cut -d: -f1
grep -n '\\' /etc/croquetscores/environment | cut -d: -f1
```

A value that itself has a single quote in it cannot be written this way, so do not choose one (a generated password from `openssl rand -hex` never has one).

The file on the server is not committed, and neither is the one it is copied from. `.env.example` is committed, with every name and no value, for development. `.env.production` is the production file, on the operator's computer, **ignored by git** because it holds the keys. It has every setting a production server needs, with a value. A deployment script, still to be written, is to check that it exists and that every setting in it has a value, and to stop if not, before copying it to `/etc/croquetscores/environment`. So a setting that is not wanted (Facebook's, until its app is reviewed) is left out of the file and not left blank. Until the script exists, check it by hand and copy it by hand.

## 2. Making the keys

Four of the settings are random and made once. On the server, for each:

```bash
openssl rand -base64 32
```

Make a different one for each. `npm run dev:setup` does the same for a development `.env` and is not used on the server.

## 3. The settings

### Required: the site does not start without these

- **`DATABASE_URL`** — The site's Postgres: `postgres://user:password@127.0.0.1:5432/croquetscores`. The password is made of letters and digits only, with LastPass's generator or `openssl rand -hex 24` (server-setup.md §3), and goes in as it is. A password made some other way, with any of `@ : / ? # % + =` or a space in it, is written percent-encoded (`@` is `%40`), or the URL is read wrongly and `db:migrate` fails to sign in. _Change it later:_ Yes, with the site stopped
- **`SESSION_COOKIE_SECRET`** — Signs the cookie that keeps a reader signed in. _Change it later:_ Yes. Everybody is signed out
- **`TOKEN_SIGNING_KEY`** — Signs the links in emails and the other tokens the site hands out. _Change it later:_ Yes. Links already sent stop working
- **`ACCOUNT_ENCRYPTION_KEY`** — Seals each account's own key, which seals that account's name and email address. _Change it later:_ **Only with `croquetscores-change-site-key`** (deploying.md §6). Set to another any other way, every account's name and email address is unreadable for good
- **`ACCOUNT_EMAIL_ADDRESS_HASH_KEY`** — Finds an account from the email address typed to sign in. _Change it later:_ **Never.** The hash it makes is kept in the event that registered each account, and events are never rewritten. A new one finds nobody
- **`ADMINISTRATOR_EMAIL_ADDRESS`** — The administrator: who the site's emails are sent from, who is emailed when the database cannot be reached, and who is told how every backup went: `croquetscores@croquetscores.com` or a mailbox that is read. **This was also `EMAIL_FROM_ADDRESS`, which is gone;** an environment still setting it is setting nothing, and one without this setting does not start. Its domain needs SPF, DKIM and DMARC records at the mail provider, or the emails go to spam. _Change it later:_ Yes
- **`ADMINISTRATOR_EMAIL_FROM_NAME`** — The name those emails come from and are signed off with. **This was `EMAIL_FROM_NAME`;** an environment still setting the old name is missing this one, and the site refuses to start and says so. _Change it later:_ Yes

### Required in practice: the site starts without these, and should not be run without them

- **`TRUSTED_PROXY`** — The addresses the proxy connects from, separated by commas: `127.0.0.1` when Caddy is on the same server. The reader's own address is believed from these and nowhere else. Blank, every reader is counted as the proxy, and the limits on failed sign-ins and password-reset requests hold everybody to one reader's share. `0.0.0.0/0` is refused
- **`RECAPTCHA_SITE_KEY`, `RECAPTCHA_SECRET_KEY`** — Both or neither. Without them the register and forgot password forms are open and email whoever they are told to. Made at google.com/recaptcha for the site's domain
- **`SMTP_HOST`, `SMTP_PORT`, `SMTP_USER_NAME`, `SMTP_PASSWORD`** — All four or none. Brevo's: `smtp-relay.brevo.com`, `587`, and the user name and key Brevo gives for SMTP (not the account's sign-in). None, and every email is written to `temp/emails/` and nobody is sent anything. The connection is always encrypted, and a server that will not encrypt is not sent to
- **`SEARCH_ENGINES_WELCOME`** — `true` or `false`, blank is `false`. **Leave it `false`** wherever the site is not meant to be found. `true` only when the site is meant to be found. Even then, only croquetscores.com and gateballscores.com are: a try website and a development computer ask search engines to keep away whatever it says (`search_engines.feature`)
- **`ADVANTAGE_GOLF_CROQUET`** — `true` or `false`, blank is `false`. Whether croquetscores.com lets a manager play a competition as Advantage Golf Croquet, which is a major change to how a competition is scored and ranked. Leave it `false` until it is to be released; then set `true` and restart the site, with nothing to deploy. A try website and a development computer offer it whatever this says, and Gateball Scores never does (`advantage_golf_croquet.feature`)

### Optional

- **`PORT`** — The port the site listens on. Blank is 3000. The proxy is told the same
- **`GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`** — Sign in with Google. Both or neither: with one missing the route is not offered. The site sends Google the address of the website the reader is on, so **all four** must be registered in Google's console as authorised redirect URIs: `https://croquetscores.com/auth/google/callback`, `https://try.croquetscores.com/auth/google/callback`, `https://gateballscores.com/auth/google/callback` and `https://try.gateballscores.com/auth/google/callback`. One missing fails sign-in on that website with `redirect_uri_mismatch`. Behind the proxy it is right only when `TRUSTED_PROXY` names the proxy: otherwise it sends `http://`, and Google refuses it
- **`OLD_SITE_PASSWORD_SALT`** — The site-wide salt the imported passwords were hashed with. Needed only so that an imported password matches. Blank, they match nothing
- **`EMERGENCY_CONTACT_EMAIL_ADDRESSES`** — The people who hold the site's passwords, whom the page at `/admin/in-case-of-emergency` writes to when somebody asks to take the site over (in-case-of-emergency.md). Email addresses separated by commas. Blank, the page says the site has nobody to ask. One that is not an address stops the site starting. It is a setting and not written in the repository, because the repository is public and these are not meant to be
- **`DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES`** — How long between emails to the administrator that the database cannot be reached. Whole minutes, blank is 30
- **`DATABASE_CONNECTION_LIMIT`** — How many connections the site may hold to its database at once. Whole number, one or more, blank is 10. When every one is in use a request waits ten seconds for one and is then answered as the site being busy (a 503), with a warning in the log that says how many connections there are, how many are free and how many requests are waiting. Raise it where that warning is common, and keep it below what the database accepts (`max_connections`) with room left for the backups and an administrator
- **`PAGE_REQUESTS_A_MINUTE`** — How many pages one address may ask for in a minute before the rest are refused with a 429 and a `Retry-After`. Whole number, one or more, blank is 120. Counted by address in the running site's memory, so a second copy of the site counts for itself. Readers who are signed in, and the site's files, the API and the test control, are not counted. An address shared by many readers, a school or a club, shares the allowance; raise it where the log shows that
- **`LOG_LEVEL`** — The least severe line the site writes to its log: `trace`, `debug`, `info`, `warn`, `error` or `fatal`. Blank is `warn`, which is what the log is read for (the administrator's Logs page starts there too). `info` adds a line for every request, which is worth having while something is being looked into and buries the rest otherwise. Anything else stops the site starting. The lines go to the journal, which keeps them for 90 days (server-setup.md §7)
- **`JOURNALCTL`** — The program the site and the morning summary run to read the site's journal back, given `--namespace=croquetscores` and asked for JSON. Blank is `journalctl`, which is right on the server. It is there for the scenarios, which name a stand-in that answers from a file, as there is no journal of the site's where they run
- **`DATABASE_ACCESS_FILE`** — Where the maintenance switch is kept (operating.md §3). Only the scripts run as `deploy` write it, and the running site only reads it. Blank is `.database-access` in the site's folder. It is a file, because the database cannot say whether it may be asked

### Never on the website

These belong to the administrator's own computer, and are blank on the server (backup-and-restore.md §3):

`WEBSITE_DATABASE_URL`, `DATABASE_BACKUP_FOLDER` and `PG_DUMP_PATH`.

## 4. A copy of the file, away from the server

The server's environment file is the place that is lost with the server. **The whole of the website's `.env` is kept in LastPass, in the secure note titled `Croquet Scores`.** That one note holds every setting and key in this document, so there is nothing to collect from anywhere else after a loss.

What matters most in it:

- `ACCOUNT_ENCRYPTION_KEY` and `ACCOUNT_EMAIL_ADDRESS_HASH_KEY`. **A copy of the events does not get anybody back without them** (backup-and-restore.md §4).
- The rest, such as `SESSION_COOKIE_SECRET`, `TOKEN_SIGNING_KEY`, the database's password, the reCAPTCHA, Google and Brevo keys, and `OLD_SITE_PASSWORD_SALT`. Losing these does no harm to the data and costs a morning.

LastPass is a copy, and a copy goes out of date. **Update the note whenever the file changes,** including after a change made on the server (section 5) or with `croquetscores-change-site-key`. Check once that the note is the one the server is running with, and not an earlier one written down before a change. Where the note is, and what to do if the computer it was made on is lost, is also in recovery.md.

## 5. Changing a setting

1. Edit `/etc/croquetscores/environment`, and run the check in §1 above.
2. `sudo systemctl restart croquetscores`. The site reads its settings only at start.
3. Look at the log (operating.md §2). A setting that is wrong says so in the first lines and the service does not stay up.

Changing `ACCOUNT_ENCRYPTION_KEY` is not this. It is `croquetscores-change-site-key` (deploying.md §6).

## 6. A checklist before the first visitor

- [ ] Every one of the required settings has a value.
- [ ] `TRUSTED_PROXY` is the proxy's address, and the proxy forwards the host the reader typed as `X-Forwarded-Host`.
- [ ] The reCAPTCHA keys are made for all four domains.
- [ ] The four `SMTP_` settings are all there, and a registration's email arrived (operating.md §1).
- [ ] The whole file is in the LastPass note titled `Croquet Scores`, and the two account keys in it match the server's.
- [ ] `SEARCH_ENGINES_WELCOME` is `false` wherever the site is not meant to be found, `true` for production.
- [ ] No `.env` is in the site's folder on the server.
