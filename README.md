# Croquet Scores

Croquet Scores provides tournament managers with tools to record match scores and
enables individuals to publish commentary to the public site. Croquet tragics can
follow along with the action as events unfold.

## Running it

The site is Rust, in `rust/`, and needs the toolchain `rust/rust-toolchain.toml`
names, which rustup installs itself. Node is for the admin SPA, the scenarios of
the website, and the scripts.

```bash
npm ci
npx playwright install chromium # the browser some scenarios drive
npm run db:up                   # Postgres in Docker, and a .env if there is not one
                                # (or use a Postgres you have: SETUP.md §6)
npm run dev                     # the site on http://localhost:3000
npm run dev:admin               # the admin SPA, proxying to it
```

## The specifications

Behaviour is specified in Gherkin under `/specs`, and those specifications are
the tests. A feature and its step definitions share a folder.

```bash
npm run test:rust # the features of specs/rust, which cargo carries out
npm test          # the website's, run against the site, and the tooling's
npm run test:nodb # those of them that need no database
```

`AI.md` §6 says what passes before anything here is called done.

## How it is put together

Four layers — web, infrastructure, application, domain — a crate each in
`rust/crates`, with a mediator, CQRS and an event store written here rather than
installed.

- `AI.md`: How work is done here, for people and for agents. Read this first
- `SETUP.md`: How the repository is built, and why it was built that way
- `STYLE.md`: What things are called, and what the scales are
- `LAYOUT.md`: What the site looks like

To contribute, read `CONTRIBUTING.md` first, and then `CLA.md`, the agreement
every contributor signs. Open an issue before you start, however small the
change.

## In Case of Emergency

If Tim Murphy, who runs the website, cannot, and somebody has to take it over,
read [docs/website/in-case-of-emergency.md](docs/website/in-case-of-emergency.md).

## Licence

Copyright © 2026 Tim Murphy. Free software under the GNU Affero General Public
License, version 3 only (`AGPL-3.0-only`): see `LICENSE`.

Anyone may read, use and change it. Anyone who runs a changed version as a
website must offer the people using it the source of what they run, under the
same license. That is the point of the Affero license over the ordinary GPL,
which asks nothing of a website that is only used over a network.
