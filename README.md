# Croquet Scores

Croquet Scores provides tournament managers with tools to record match scores and
enables individuals to publish commentary to the public site. Croquet tragics can
follow along with the action as events unfold.

## Running it

The site is Rust, in `src/`, and needs the toolchain `src/rust-toolchain.toml`
names, which rustup installs itself. Node is for the admin SPA and the scripts.

```bash
npm ci
npm run db:up                   # Postgres in Docker, and a .env if there is not one
                                # (or use a Postgres you have: docs/SETUP.md §6)
npm run dev                     # the site on http://localhost:3000
npm run dev:admin               # the admin SPA, proxying to it
```

## The specifications

Behaviour is specified in Gherkin under `/specs`, and those specifications are
the tests. A feature and its step definitions share a folder.

```bash
npm test                  # all of them: builds the admin and the help, then runs them all
npm run test:web          # the features of specs/web alone, in shards side by side
npm run test:without-web  # the site's other features, in shards side by side
npm run test:tooling      # the tooling's
```

The `@browser` scenarios drive a Chromium that is installed once, by hand, as
`docs/SETUP.md` §8.2 says.

`AI.md` §6 says what passes before anything here is called done.

## How it is put together

Four layers — web, infrastructure, application, domain — a crate each in
`src/crates`, with a mediator, CQRS and an event store written here rather than
installed.

- `AI.md`: How work is done here, for people and for agents. Read this first
- `docs/SETUP.md`: How the repository is built, and why it was built that way
- `docs/STYLE.md`: What things are called, and what the scales are
- `docs/LAYOUT.md`: What the site looks like
- `docs/TRANSLATING.md`: How the help is translated into each language the site speaks

To contribute, read `CONTRIBUTING.md` first, and then `CLA.md`, the agreement
every contributor signs. Open an issue before you start, however small the
change.

## In Case of Emergency

If Tim Murphy, who runs the website, cannot, and somebody has to take it over,
read [docs/operations/in-case-of-emergency.md](docs/operations/in-case-of-emergency.md).

## Licence

Copyright © 2026 Tim Murphy. Free software under the GNU Affero General Public
License, version 3 only (`AGPL-3.0-only`): see `LICENSE`.

Anyone may read, use and change it. Anyone who runs a changed version as a
website must offer the people using it the source of what they run, under the
same license. That is the point of the Affero license over the ordinary GPL,
which asks nothing of a website that is only used over a network.
