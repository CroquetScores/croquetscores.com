# SETUP.md — Repository Setup Specification

How this repository is built, and why. The site is Rust, in `src/`: a workspace of crates for the domain, the application, the infrastructure and the web, served by axum over Postgres in Docker, with Gherkin as the only tests, carried out by Cucumber for Rust, and a mediator, CQRS and event store written here rather than installed. TypeScript is kept for the admin SPA, which Vite builds and the site serves, and for the scripts of the repository's own tooling and their specs.

This document specifies the **setup**. It does not specify behaviour: behaviour belongs in `.feature` files under `/specs`, and this says how those come to run.

---

## 1. Requirements, and the decisions they force

- **Rust**: the toolchain `src/rust-toolchain.toml` names, Cargo, a workspace in `src/` with a crate to each layer
- **Node for the TypeScript**: Node 22 LTS, npm, ESM, `strict`; the admin, and the scripts and their specs
- **Postgres in Docker**: `compose.yaml`, Postgres 18, port 5432, one definition used by developers and CI
- **Auth: email address + password**: argon2id hashing, opaque session cookie for browsers
- **Auth: Google**: Google over OIDC
- **Web: an API for the site's own pages**: `/api/site`, JSON, for the admin SPA. The public API, for apps and other people's software, is apart from it
- **Web: static pages for the public side**: Server-rendered HTML, no client framework, works without JavaScript
- **Web: a SPA at `/admin`**: React built by Vite into `dist/admin`, served as static files with a history fallback
- **Gherkin**: Cucumber for Rust for the site's specs, and Cucumber.js for the tooling's, the only test runners
- **CI via GitHub**: Actions: rustfmt, Clippy, the lint and typecheck of the TypeScript, then every scenario, the `@browser` ones too, against the compose database, in shards, on a pull request and on nothing else
- **Roll its own mediator, CQRS, event store**: Written in the application and infrastructure crates; no framework decides their shape
- **Layers: web, infrastructure, application, domain**: A crate each, enforced by Cargo, not by good intentions
- **`/specs` for `.feature` files**: Steps live beside their feature
- **No `/tests` folder**: Stated as a rule below so nobody adds one back
- **No ambient clock**: Every command carries `requestedAt`; the domain is told the time, never asks for it
- **A real browser for what only a browser can answer**: Playwright drives Chromium from Cucumber steps, a driver under the runner and not a second one: playwright-rs (§8.2)

**Two decisions confirmed, and recorded here so they are not reopened by accident:**

1. "Static pages for the public side" means _not a SPA_: HTML rendered on the server, cacheable and indexable, rather than a build-time export of files to a CDN.
2. HTTP itself is not rolled. axum handles parsing, routing and cookies, confined to `src/crates/web`: no other crate depends on it. Rolling a mediator is a modelling decision about this application; rolling an HTTP stack is not, and it buys nothing. The site already runs on tokio (sqlx, reqwest), and axum is tokio's own framework, so there is no second runtime; a hook in front of every route is a tower layer over the router, which can be specified alone; and a router is driven in process with `tower::ServiceExt::oneshot`, so no socket is opened. actix-web brings a runtime of its own, Rocket shapes the code with its macros, and the smaller frameworks have smaller communities. Had it gone another way, only the web crate would change.

---

## 2. The four layers

```
          web                HTTP: the API, the public pages, the admin SPA
           │
     infrastructure          Postgres, event store, OAuth clients, hashing
           │
      application            mediator, commands, queries, handlers, projections
           │
        domain               aggregates, events, value objects, rules
```

Each is a crate of `src/crates/`, and dependencies point inwards and never outwards:

- **domain** depends on no crate of the workspace. It does not know the other layers exist.
- **application** depends on `domain`.
- **infrastructure** depends on `application` and `domain`.
- **web** depends on all three, and names the infrastructure only where the site is built: `server.rs`, the composition root, where concrete implementations are chosen and wired, and the programs of `src/bin`.

Cargo holds this: a crate cannot name one it does not depend on. When an inner layer needs something it cannot do itself — hash a password, verify a Google token, read a row, send mail — it declares a trait describing what _it_ wants, and `infrastructure` implements it. The trait is written for the layer that needs it, never shaped around what an implementation would find convenient.

One trait is implemented by `web` instead: writing an email's words. The email queue is infrastructure, and needs an email written before it can send it, but the words are the reader's, kept in the same catalogue as every word a page shows, so that a language is added to the site by adding one catalogue. Writing them is presentation, which is `web`'s. So the application declares an email writer, `web` implements it from the catalogue, and `server.rs` hands that to the queue. It is the one place `web` implements a service; anything else that needs words a reader will see should come the same way rather than keep words of its own.

---

## 3. Layout

```
/src                       the Cargo workspace, and rust-toolchain.toml
  /crates
    /domain                aggregates, events, value objects, rules
    /application           what the site is asked to do (src/operations), the
                           mediator it is asked through (src/mediator), and
                           what it asks of the infrastructure (src/ports)
    /infrastructure        Postgres, the event store, read models, identity,
                           email, and the administrator's programs (src/bin),
                           grouped by what each supplies: the database, the
                           events, the keys, email, the services outside,
                           the logs, passwords and the world rankings
      /migrations          numbered SQL files, applied in order
    /web                   axum: the site, the API, the public pages, the
                           languages, and the site's programs (src/bin),
                           with what every page shares in page/, how things
                           are written for a reader in writing/, and what is
                           kept of a reader in readers/
    /web-specs             the runner of specs/web, and the help's
                           screenshots, taken of the site
  /target                  what cargo builds, not kept
  /spa/admin               the React SPA, its own tsconfig, built by Vite
    /shared                what its pages share: the tie-breaks, the validation,
                           and what it says as the site's own pages say it, in
                           a folder for each kind (dialogs, forms, help, icons,
                           lists, people, tabs)
  /help                    the help, in Markdown, one folder for each language,
                           built by croquetscores-build-help into dist/help
  /assets                  css and images served as static files
/data/world-rankings       the world rankings' lists of events, which the site
                           reads
/specs
  /domain, /application    the specs of the crates, each beside its steps
  /infrastructure          the infrastructure's
  /web-units               the web crate's
  /web                     the website by its address alone: black-box specs
  /tooling                 the specs of the repository's own tooling, in
                           TypeScript, carried out by Cucumber for JavaScript:
                           the specs of the scripts, in scripts/, each in the
                           folder its script is in, and the World they share,
                           in support/
/scripts                   the repository's own tooling: running the site's
                           programs, and deploying
  /dev                     serving the site on a development computer
  /test                    running the scenarios
  /claude                  Claude Code's hooks
/docs                      these documents, and how the website is run
                           (operations/)
```

The infrastructure's crate finds its migrations in its own folder (`migrate.rs`), and the site finds the lists in `data/` from the root of the repository (`server.rs`), which a crate finds three folders above its own (`src/crates/<crate>`). Vite builds the admin from `src/spa/admin/` (`vite.config.ts`).

Rules across the tree:

- A feature and its step definitions share a folder. Under `specs/` the names are Rust's: files and folders are snake case, as the module and its folder are in `src/crates/domain/src`, so the path of a spec is the path of its source — `specs/domain/read_only_date.feature` for `src/crates/domain/src/read_only_date.rs` — and a folder of a method's features is named as the method is, and a folder of features that span several methods for the behaviour they share. A feature grown too long to read whole, past a thousand lines or so, is split along its rules into the folder it already had to itself, or else into a folder named as it was, with its steps moved in beside the parts, each part named for what its rules share, as `read_models/tournament_contents/` is. Each feature is a test target of its crate's `Cargo.toml`, but those of `specs/web`, which are one target. The specs in TypeScript, the tooling's, are named as the scripts they describe are, in lower case and hyphenated where a name runs to more than one word, files and folders alike, and sit in the folder their script sits in: `specs/tooling/scripts/claude/claude-guard.feature` for `scripts/claude/claude-guard.mjs`.
- The specs obey the import rule of the layer they describe, and since Cargo cannot hold it for them, `specs/application/layers.feature` does. The application's steps, in `specs/application/support/` and a folder there for each area of the operations as `operations/` has, beside the worlds and what every area shares, name nothing of the infrastructure: their world holds what the application asks for, as the application's own traits, and the infrastructure's steps in `specs/infrastructure/support/` stand it up, Postgres and all. An application feature carried out against Postgres has a runner in the infrastructure's crate that includes the two halves and puts them together, and defines no steps of its own. The web tier's steps are under `specs/web-units/` and run by its crate, and no file of the steps beneath it names the web tier's crate or includes a file of its steps.
- `specs/web/` imports **nothing** of the repository: not `src/`, not `specs/tooling/`, and not another spec folder. It starts the site as a process of its own and knows it by its address, so a scenario there is a statement about the website and not about how it is built (§8.3). Cargo holds it as far as dependencies go: its runner, `cargo test --test web`, is a test target of a crate of its own, `src/crates/web-specs`, which depends on no crate of the repository, so a step cannot `use` the site's code. A file brought in by its path (`#[path]`, `include!`) is not a dependency, and nothing checks for one, as `layers.feature` checks the layers' specs; that is left to review.
- Where a feature describes an interface, the fake that satisfies it sits beside that feature, so the fake and the scenarios defining it stay together.
- **There is no `/tests` folder.** Anything worth testing is worth stating as behaviour in a `.feature` file.

---

## 4. Package and dependencies

The workspace's dependencies are in the crates' `Cargo.toml`, each with why it was chosen beside it, and locked in `src/Cargo.lock`. Every cargo command is run with `--locked`, so that a build is of what the lockfile says.

The npm packages are those the TypeScript needs:

- `react`, `react-dom`, `vite`, `@vitejs/plugin-react` and `markdown-it`: the admin, and its Preview of a note, drawn as its page draws it.
- `@cucumber/cucumber` and `tsx`: the steps of the tooling, run as TypeScript with no build step.
- `typescript`, `eslint`, `typescript-eslint`, `@eslint/js` and `prettier`, with the types of Node and React.

The browser the site's `@browser` scenarios drive is not an npm package: it is playwright-rs's (§8.2).

- `markdown-it` is set with HTML turned off, so that it draws Markdown and nothing else, as the site's own Markdown does (`src/crates/web/src/writing/markdown.rs`).

---

## 5. TypeScript configuration

Two configs, because the admin compiles for a browser and the rest for Node: `tsconfig.json` at the root, for the specs, and `src/spa/admin/tsconfig.json`, which extends it with the DOM, Vite's types and React's JSX. The root config includes only the specs and the admin's includes only its own folder, so browser globals never reach Node code and Node globals never reach the browser. Neither emits anything: `npm run typecheck` runs both with `--noEmit`, and Vite compiles the admin as it bundles it.

`strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` and `verbatimModuleSyntax` are on, and `types` is named explicitly, since TypeScript 6 stops including everything under `node_modules/@types`. `NodeNext` ESM means relative imports carry `.js` even in TypeScript sources.

---

## 6. Postgres

`compose.yaml`:

```yaml
# The name Docker Desktop shows the group by. Without it, it is the name of the
# folder this is in, which is croquetscorescom here and is different in every
# checkout that is not called the same.
name: croquet_scores_development

services:
  postgres:
    image: postgres:18-alpine
    # Fixed, so that Docker Desktop, docker ps and a person all call it one
    # thing. The cost is that a second checkout cannot bring up its own: it
    # would clash on the name as it already does on port 5432. Stop one before
    # starting the other.
    container_name: croquet_scores_development
    environment:
      POSTGRES_DB: croquet_scores_development
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
    # Nothing written here is kept past npm run db:down, so none of it is worth
    # waiting on the disk for. Making and dropping a database for every
    # @postgres scenario is mostly that waiting: with these off, dropping one
    # went from 256 milliseconds to 48 and the database scenarios from eleven
    # minutes to nine. What is given up is surviving a crash of the machine or
    # of Docker, after which the database may be unreadable and is made again
    # with db:down and db:up.
    command:
      - -c
      - fsync=off
      - -c
      - synchronous_commit=off
      - -c
      - full_page_writes=off
    ports:
      - "5432:5432"
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 2s
      timeout: 3s
      retries: 30

# Named, not left to be worked out from the folder, which is where
# croquetscorescom_default came from and which changes with the checkout.
networks:
  default:
    name: croquet_scores_development
```

The credentials here are not a secret: they reach a development container on a developer's own machine, and writing them down is what lets a fresh clone run the specs without anyone being told anything first. Anything real is configured per environment (§6.1). A Postgres already listening on 5432 must be stopped before bringing this one up, or used in place of it (below).

Postgres is told not to wait for the disk: `fsync`, `synchronous_commit` and `full_page_writes` are off. Every `@postgres` scenario makes a database and drops it (§8.1), and with six at a time most of that was Postgres waiting on writes being made safe against a crash, for databases that last one scenario. Dropping one went from 256 milliseconds to 48, and the `@postgres` scenarios from 11 minutes to 9. The development database runs the same way, since it is the same container, and after a crash of the machine or of Docker it may not come back; `npm run db:down` and `npm run db:up` make it again, as they would anyway. Anything real runs on a Postgres configured for its environment, never this one.

**A Postgres already installed can stand in for the container.** Docker is a convenience and not a requirement: the specs ask only for a Postgres at the address `DATABASE_URL` names, with a database of that name already in it, and a role that may create and drop databases, which the `postgres` superuser does. Each `@postgres` scenario makes and drops a database of its own (§8.1), named with the `zzz_delete_me_spec_` prefix, and touches nothing else. It was tried on a Windows install of Postgres 18.6, from WSL 2. Three things are different from the container:

- `DATABASE_URL` in `.env` names that Postgres's own password for `postgres`, in place of the container's `postgres`. `.env` is git-ignored, so this stays on the machine.
- It is slower. The container has `fsync` and its two companions off; an install has them on, and every scenario's database is made and dropped. They can be turned off in its `postgresql.conf` for a Postgres that holds nothing worth keeping, as the container's are, and only for one.
- Nothing here starts or stops it, so `npm run db:up` and `npm run db:down` are not used, and the message the harness gives when no database answers still names `db:up`, which is the way to fix it only for the container.

**From WSL 2 to a Postgres installed in Windows,** `localhost` is not Windows by default. WSL is on a network of its own, Windows Firewall drops the connection from it, and `pg_hba.conf` accepts only `127.0.0.1` and `::1` as installed. Opening all of that for a development machine is more settings to keep right than the alternative, which is **mirrored networking**: in `C:\Users\<you>\.wslconfig`,

```
[wsl2]
networkingMode=mirrored
```

and then `wsl --shutdown` in PowerShell, and WSL is started again. `wslinfo --networking-mode` says `mirrored` when it has taken. `localhost` in WSL is then `localhost` in Windows, the connection arrives from `127.0.0.1`, and neither Postgres nor the firewall is changed. It applies to everything run in WSL, not just this repository, and removing the file and shutting WSL down again puts it back. The `psql` that WSL has is only a wrapper until a `postgresql-client` package is installed; the specs do not use it, and connect with sqlx, as the site does.

### 6.1 Configuration

Settings are read once, at startup, by `config.rs` in the infrastructure's crate, which validates them and hands out a typed value. Nothing else reads the environment. Values come from environment variables. The programs read nothing else, and in development the npm scripts that run them read a `.env` file — git-ignored — into their environment for them:

```
DATABASE_URL=postgres://postgres:postgres@localhost:5432/croquet_scores_development
SESSION_COOKIE_SECRET=
TOKEN_SIGNING_KEY=
TRUSTED_PROXY=
GOOGLE_CLIENT_ID=
GOOGLE_CLIENT_SECRET=
```

A database named `localhost` is connected to as `127.0.0.1` (`pool.rs`, `pool.feature`), and no other host is changed. Where `localhost` is looked up as `::1` before `127.0.0.1`, as it is on Windows with Docker Desktop, nothing answers on `::1`, and a client waits a quarter of a second before it tries the other, on every new connection. It is left alone where the connection is encrypted, since a certificate made out to `localhost` does not match `127.0.0.1`, and it is done for the name and not for production alone, because nothing says which is which and it is the same computer either way.

Which website a request is for is not a setting. One server answers for `croquetscores.com`, `try.croquetscores.com`, `gateballscores.com` and `try.gateballscores.com`, and reads which from the host each request was addressed to (`website.feature`, `unknown_host.feature`). That says which of the two sites is served, which the sports and formats on offer follow, whether it is a try website, which puts a banner on every page saying that anything entered may be removed at any time (`layout.feature`), and which tournaments are listed, since a tournament belongs to the website it was made on. `localhost` and `127.0.0.1` on any port are development, which keeps and reads `croquetscores.com`'s tournaments and accounts, and is Croquet Scores and not a try website; that is what `npm run dev`, `npm run dev:admin` and the `@browser` scenarios (§8.2) are reached as, none of which can be given a fixed port. Any other host is answered `421 Misdirected Request` before anything else is done, because a Gateball Scores that fell back to development would quietly offer croquet.

What the site is called follows the same way and is not a setting either: Croquet Scores on `croquetscores.com`, `try.croquetscores.com` and development, Gateball Scores on `gateballscores.com` and `try.gateballscores.com`. It is where every page a reader is served and every email sent takes the name from (`language.feature`, `email_writer.feature`). It was `SITE_NAME`, and the address emails link to was `CANONICAL_HOST`; both went when the site began answering for more than one website, and an environment still setting them, or `WEBSITE`, is setting something nothing reads.

An email is queued with the website its request was for, and written with that website's name and address when the queue sends it, outside any request. A link is made from the website's address (`https://` and its host, `http://` for development) and never from a request's host, which is whatever its sender wrote: a link made from one could be pointed at anybody's site. An `Origin` is judged against the host the request was addressed to (§7.7), so a form on `try.croquetscores.com` cannot change anything on `croquetscores.com`.

Behind a proxy, the host the reader typed has to reach the site: the proxy forwards it as `X-Forwarded-Host`, which is believed from `TRUSTED_PROXY` and from nowhere else, and the one Kamatera server has the four domains pointing at it.

`TRUSTED_PROXY` is what forwards requests to the site, if anything: the proxies whose word for where a request came from is believed, written as addresses or ranges — `10.0.0.0/8`, `2001:db8::/32` — separated by commas. Several of the site's limits count by the address a request came from: how often one may ask for a way back in, how often signing in may fail from one, how often pages and the site's files are asked for, how much the public API is asked with no key, how often the help is asked a question and how often whether Advantage is offered is asked with no session (§7.8). Behind a load balancer every connection comes in from the load balancer, so counting by the connection counts every reader as one and holds them all to one reader's share. The reader's own address is in `X-Forwarded-For`, which anything that can reach the site can write for itself, so it is believed from the proxies named here and from nowhere else. A value that is not addresses stops the site starting, rather than quietly meaning none, and so does a range that fixes no bits — `0.0.0.0/0` is every address there is, which is the yes this setting exists to avoid. It stays blank in development, where nothing sits in front of the site, and anything deployed behind one sets it.

`.env.example` is committed with the keys and no values. `npm run dev:setup` copies it if absent and fills the two local secrets with fresh random bytes, leaving anything already present untouched — regenerating a signing key would invalidate every token signed with it. OAuth credentials stay blank until real ones are pasted in, and the site fails at startup, loudly, if something it needs is missing.

### 6.2 Migrations

Numbered SQL files in `src/crates/infrastructure/migrations/`, applied in filename order by a runner of ours (`migrate.rs`, `croquetscores-migrate`, `npm run db:migrate`) that records each applied name in a `schema_migrations` table within the same transaction as the migration itself. A migration framework would be more machinery than this needs.

A migration arrives with whatever needs it — the first came with the Postgres event store — and what is in it is decided there rather than here: this document says how migrations are run, not what any of them contains.

The site is in production and holds real data, so `0001-initial.sql` is never rewritten: it is the schema as it was when the site first went live, and every change since is a migration of its own, numbered after it, since a database that has applied one is told it has by its name. A change that removes or renames something is put up with the site stopped (`docs/operations/deploying.md` §4, "a migration the old code cannot live with"). The events are never rewritten, and what a change to one may and may not do is in `AI.md` §9.

---

## 7. What gets built, in order

Each step is finished when its `.feature` files pass. Write the feature first, have it accepted, then the steps, then the code under `src/crates/`.

This is the order the site was built in. A type is named as Rust names it, and its file is the type's name in snake case in its crate: `AggregateRoot` is `aggregate_root.rs` in the domain's crate, `EventStore` is `ports/events/event_store.rs` in the application's, and `PostgresEventStore` is `postgres/event_store.rs` in the infrastructure's. The public API's tokens (§7.7) are not built.

### 7.1 Domain foundations

`Uuid`, `Result`, and validation. There is no clock: nothing in the domain asks what the time is, because a rule that reads the clock cannot be put to a scenario twice and get the same answer. The time arrives as a value, on the command (§7.4). Failures are reported as codes rather than sentences: a code is contract and belongs in the `.feature` file, while the wording a person reads is the caller's business and can change without breaking anything.

### 7.2 Event sourcing in the domain

`DomainEvent`; an `AggregateRoot` that records uncommitted events and rebuilds itself by replaying a stream; and the registry mapping the name an event was stored under to the type that reads it. That registry is what keeps a five-year-old event readable, and the rules that make it work — a name is never reused, a shape only ever gains optional fields — are specified with it.

### 7.3 The mediator

In the application's crate, `mediator.rs` and a file to each beneath it in `mediator/`, and small:

```rust
pub trait Command: Send + Sync + 'static {
    type Answer: Send + 'static;
    fn stamp(&self) -> &Stamp; // when it was asked for, and by whom
    fn runs_its_own_transactions(&self) -> bool { false }
}

pub trait Query: Send + Sync + 'static {
    type Answer: Send + 'static;
}

#[async_trait]
pub trait CommandHandler: Send + Sync + 'static {
    type Command: Command;
    async fn handle(&self, command: &Self::Command)
        -> Result<<Self::Command as Command>::Answer, Failure>;
}

pub trait CommandValidator: Send + Sync + 'static {
    type Command: Command;
    fn validate(&self, command: &Self::Command) -> Vec<BrokenRule>;
}

#[async_trait]
pub trait QueryHandler: Send + Sync + 'static {
    type Query: Query;
    async fn handle(&self, query: &Self::Query) -> Result<<Self::Query as Query>::Answer, Failure>;
}

pub trait QueryValidator: Send + Sync + 'static {
    type Query: Query;
    fn validate(&self, query: &Self::Query) -> Vec<BrokenRule>;
}

#[async_trait]
pub trait Behaviour: Send + Sync + 'static {
    async fn invoke<'a>(&self, request: &'a Request, about: About, next: Next<'a>) -> Outcome;
}

impl Mediator {
    pub fn handle_command<H: CommandHandler>(&mut self, handler: H) -> Result<(), Refused>;
    pub fn handle_query<H: QueryHandler>(&mut self, handler: H) -> Result<(), Refused>;
    pub async fn send<C: Command>(&self, command: C) -> Result<C::Answer, Failure>;
    pub async fn query<Q: Query>(&self, query: Q) -> Result<Q::Answer, Failure>;
}
```

The signatures are abridged; the files are the code. A command says when it was asked for, and who asked if anybody signed in did; it is refused where it is made if it cannot say when. A query says nothing about itself, and is a trait of its own so that it can be told from a command: asking a command as a query does not compile, as sending a query as a command does not. Every handler and validator names the request it is for, so registering one takes nothing else. `send` and `query` each find the one handler registered for what they were given, wrap it in that side's behaviour pipeline and run it. What every command, handler and validator shares is specified in `specs/application/mediator/`: `command.feature`, `command_handler.feature`, `command_validator.feature`, `query_handler.feature` and `query_validator.feature`.

A second handler for a request is refused when it is registered. A request with **no** handler cannot be caught the same way: the mediator learns that a request exists only when something registers a handler for it, so it has no way to know about one nobody registered. That is refused when the request is sent instead. Catching it at startup would take the composition root declaring every request the web layer can send and checking each against the registrations — which is not built, and would be its own feature.

Which door a request came through is settled before anything else is asked of it, so a query handed to `send` is refused as the wrong door rather than anything else about it. A command that does not say when it was asked for never gets as far as the mediator, because every event it records is stamped with that time (§7.4) and it is refused where it is made. Behaviours wrap the handler like layers: the first registered is the outermost, the first to see a request going in and the last to see its answer, or its failure, coming out. The codes each refusal carries, and the rest of this as scenarios, are in `specs/application/mediator.feature`.

There are two pipelines because the two sides need different things of them. A command runs **validation → transaction → handler**: validation rejects it before a transaction is opened, and the transaction behaviour commits the unit of work, appends the events the aggregates recorded together with the projections those events drive, and publishes only after the commit succeeds. A command may say that it runs its own transactions, and one that does is passed straight through and given none. That is for the few commands with slow work to do partway through — a request to Have I Been Pwned over the network, which takes as long as another site takes — where a transaction held open across it would hold a pooled connection doing nothing, and enough of those at once leaves the site with no connections at all. Such a handler reads what it needs, lets go of it, does the slow work with nothing held, and opens the transaction it writes in only then; it takes on for itself everything the transaction behaviour otherwise guarantees. Changing a password, importing the world ranking players and bringing their names up to date are among them, and each says so on its command (`runs_its_own_transactions`). A query runs **validation → read-only transaction → handler**: a transaction so that everything answering one query reads the database as of one moment, and read-only so that a write on the read side is refused by Postgres rather than by a rule somebody has to remember. One moment takes repeatable read rather than the read committed a transaction gets by default, because read committed takes a fresh snapshot for every statement: a query reading twice inside one of those still reads two moments, and the transaction would be buying nothing a query wants. A command keeps read committed, because repeatable read would have it fail over anything another command touched while it ran. Both pipelines are specified in `specs/infrastructure/` (`transaction_behaviour.feature`, `read_only_transaction_behaviour.feature`), against Postgres, because what is worth knowing about a commit is whether anything was written.

The unit of work holding the connection a request is running on, and the two behaviours that open and finish its transaction, are in the infrastructure's crate (`unit_of_work.rs`, `transaction_behaviour.rs`, `read_only_transaction_behaviour.rs`). An earlier draft of this document had the unit of work among the interfaces the application names, and it does not belong there: everything that asks for a connection is an adapter, and what it gets back is a Postgres client. An interface in the application would either name a Postgres type, which is the layering broken, or hide it behind an opaque one that every adapter casts its way back out of.

Keeping both on one mediator is what lets the web layer hold a single dependency and lets a behaviour be written once. Keeping them as two methods is what stops a caller writing through the read side by accident.

### 7.4 CQRS

A **command** changes something and returns a result carrying either error codes or a small success type. A **query** changes nothing and returns a shape built for its caller. They share the mediator and nothing else: a command works through aggregates rebuilt from the event store, and a query reads a read-model table directly. Nothing answers a query by replaying events, and nothing writes to a read model except a projection.

**Which handlers may read the event store.** The commands, and the admin's queries, which have yet to be moved: a command's handler is given the aggregate repositories (`AggregateRepository`) and loads the aggregates it changes. Every public query reads a read model, through an interface the application names and the infrastructure keeps (`TournamentPages`, `CompetitionGames`, `AccountNames` and the rest). That holds for the public pages of a tournament (`public_*`, and `games_of_tournament`, which is its own page) and for the answers made for apps (`*_for_apps`). Nothing holds it but review. It does not yet hold for the queries behind the admin's pages, such as `managers_of_tournament`, which still load aggregates. The rule is on the public names because those are the queries every reader's request reaches, and one built on aggregates would rebuild a tournament from its events each time. Where a query needs something no read model keeps yet, the thing to add is the read model, with its feature, as `AccountNames` was for the name of a commentary's writer, and not the aggregate to load for it.

Every command carries `requestedAt`: the moment the request was made, decided once at the edge in the web layer and passed down. Aggregates are given it, events are stamped with it, and validators can compare against it. Nothing below the web layer reads a clock, so a scenario can set the time to whatever it needs and get the same answer every run, and a command replayed for diagnosis behaves exactly as it did the first time.

`src/crates/application/src/operations/<area>/` keeps a command, its validator, its handler and its answer together in a file of its own, so one thing the application can be asked to do is one file.

### 7.5 The event store

`EventStore` is a trait of the application's crate (`ports/events/event_store.rs`), one of the ports it names for the infrastructure to implement, saying what the application wants of the place events are kept: append to a stream, and read one back. It cannot read across streams, because no command or query has any business doing so. `PostgresEventStore` in the infrastructure's crate implements it.

What the store must do is specified in `specs/application/ports/events/event_store.feature`, and both the trait and every implementation are held to those scenarios. So those scenarios run against Postgres, and need a database, because that is the store the application keeps its events in. What keeping them in Postgres adds is specified beside the store, in `specs/infrastructure/postgres/event_store.feature`. Nothing about either — the shape of a call, what is refused and when, or what any of it looks like in a table — is written down here, because a second description is a second thing to keep true and this one cannot go red when it stops being.

Projections are not checkpointed and do not chase the log. A projection runs **in the same transaction as the append that produced the events**, so a command either records what happened and updates every read model it touches, or does neither. That trades throughput for two things worth more here: a read model is never stale, and there is no half-applied middle state to reason about, no catch-up worker to supervise, and no checkpoint to drift.

Rebuilding a read model is therefore a deliberate act rather than a background one, and an infrastructure task rather than an application one: `npm run db:rebuild-read-models` (`croquetscores-rebuild-read-models`) empties every read model and replays what has been stored through all of them, in one transaction, so that a rebuild that fails leaves them as they were. It goes through `build_application`, which keeps the list of read models that can be rebuilt beside the list of projections, so the program cannot rebuild a different set from the one the site keeps; reading every stream is on the Postgres store and not on the `EventStore` the application hands out, so only `Application::rebuild_read_models` can ask for every event, and no route calls it. Each stream is replayed in the order it was stored, and a read model works whichever stream comes first, since the table records no order across streams. Projections stay idempotent so a rebuild can be run twice without harm. The site is stopped first, since an event appended while the rebuild is reading is missing from what it reads.

The read models of tournaments are not each a copy of the tournament. The `tournaments` and `competitions` tables are held once, by the tournaments projection (`tournaments.rs` in the infrastructure's crate), with what is true of a tournament whoever asks. The home page's list, the admin's and the search keep only what is theirs beside them (who has a part, when a game was added, a name folded for searching) and join to those when they are asked. So a tournament changed is one row changed, and the tournaments projection is listed before them, so that it is projected and rebuilt first. The search also keeps the people of each website, one row to a person with the name they are shown by, so that a search for players reads no tournament (`people_by_website.feature`). Those are worked out of the tournaments' rows, the contents' and the search's own, so the search is listed after both, and they are worked out once at the end of the transaction rather than after each event. The folded names stay as columns, since a search compares them rather than folding every name there is.

### 7.6 Accounts and the two ways in

An `Account` aggregate holding an email address, an optional password credential, and a Google account keyed by its subject. Its events: registered, password set, email address confirmed, external login linked, signed in, closed.

1. **Email address and password.** argon2id, one hash per account, never logged and never returned. A wrong password and an unknown email address report the same failure and take the same time.
2. **Google.** OIDC. Browsers go through a redirect with PKCE and `state`; mobile apps post the `id_token` their native SDK obtained. Both verify against Google's JWKS and match on the `sub` claim — never on the email address, which can change hands where a subject cannot.

**The two keys an account depends on, and which can be changed.** `ACCOUNT_ENCRYPTION_KEY` encrypts each account's own key, and each of those encrypts what is personal in that account's events; changing it re-encrypts the account keys and the emails waiting with no account, and no event. `npm run db:change-site-key` (`croquetscores-change-site-key`) does so in one transaction, with the key the site is using in `ACCOUNT_ENCRYPTION_KEY` and the new one in `NEW_ACCOUNT_ENCRYPTION_KEY`, and afterwards the setting is changed to the new key; the site is stopped meanwhile. `ACCOUNT_EMAIL_ADDRESS_HASH_KEY` is never changed. The hash it makes of an email address is kept in the event that registered the account, and events are never rewritten, so a new key would find no account by its address, and rebuilding would not help since the rebuild reads the same events. The alternative, keeping every key the hash has been made with and finding an address by each, was not taken: it would make every lookup as many lookups as there have been keys, for a key nobody has a reason to change. If it is ever lost or leaked, the way forward is a decision to be made then, with accounts being asked for their address again, and not a script made now.

**Forgetting an account rewrites its events, the first of two places the log is changed.** As the event that records the forgetting is kept, in the same transaction, `AccountEventSealing` rewrites every earlier event of the account that holds a name, an email address or a Google account to hold what a forgotten account is called instead (`Forgotten Account {uuid}`, `forgotten-account-{uuid without hyphens}@example.com`, `google-account-forgotten-{uuid}`), encrypted with the account's key, which is kept and marked forgotten. What was kept of the person is then kept no longer, rather than kept out of reach of a key. A backup written before an account was forgotten still has what was kept of it (`cli/backup.feature`).

**Anonymising a player rewrites their tournament's events, the second.** As the event that records a player of a tournament, or of one of its teams, being anonymised is kept, in the same transaction, every earlier event of the tournament that added or updated that player is rewritten. Its name, slug and world ranking name become what an anonymised player is called (`Anonymised Player {uuid}`, `anonymised-player-{uuid}`, the uuid being the player's own), and the world ranking player they were tied to becomes nobody. A tournament's events are not encrypted, so the name is rewritten as plain text. The games and every other event are left as they were. The new event changes the tournament's fingerprint, so the export copies it again. A backup, the data repository's history and the tables the import keeps still hold the name. A player anonymised before anonymising took out the tie to a world ranking player still has it, in their tournament's events and in the read models' rows, since what was anonymised then is not gone over again.

What happens when a Google sign-in arrives carrying the email address of an existing password account is a security decision, not an implementation detail. It gets its own scenarios and its own acceptance.

### 7.7 Two ways of holding a session

- **Browser:** an opaque session id in an `HttpOnly`, `Secure`, `SameSite=Lax` cookie, stored hashed in a `sessions` table.
- **Mobile, through the public API once it exists:** a token request returns a signed JWT access token (short-lived, EdDSA via `jose`) and an opaque refresh token, stored hashed and **rotated on every use**. A refresh token presented twice means it leaked, so the whole family is revoked.

Both arrive at one `RequestContext` carrying the account id and its permissions. Nothing below the web layer knows which door was used.

**A change asked for by another site is refused, and no token is needed to tell.** A page elsewhere can make a reader's browser post here, and the browser sends everything it holds for this site when it does — which is what a CSRF token exists to guard against. But browsers now say where a request came from: `Sec-Fetch-Site` on every current one, and `Origin` on the ones too old for that. So every `POST`, `PUT`, `PATCH` and `DELETE` is refused with `403 Request.CrossSite` unless `Sec-Fetch-Site` is `same-origin` or `none`, or, failing that header, `Origin` names the host the request was addressed to (§6.1). A request carrying neither header is taken to be no browser at all — a mobile app, a script, another server — with no cookies of a reader's to be spent, and it is let through.

**A read of the site's own API is judged the same way.** `/api/site` and everything under it is for this site's pages and nobody else's, so a `GET`, `HEAD` or `OPTIONS` there is refused, as a change is, when the browser says it came from somewhere else. No CORS headers are sent, so another site's script cannot read the answers, but the reader's session cookie is still sent with the request, and `SameSite=Lax` sends it on a top-level `GET` as well. Refusing the request before it reaches a route keeps another site from spending a reader's session on these reads at all, by a link, an image, a script or a `fetch`, which leaves less room for timing and the other leaks CORS does not cover. It still holds if a read there ever comes to change something, or CORS is ever opened by mistake, and it keeps another site's page from calling the reads that need no session through a visitor's browser. It does not keep the API to the website: a request with neither header is still let through, so a script, `curl`, another server and whatever watches `/api/site/health` can call it, and keeping scripts off the reads that need no session would be a job for rate limiting. Reads anywhere else are left alone, since a link to a page here from another site has to keep working.

That last step is a judgement, not a proof: a browser old enough to send neither header exists (Firefox sent no `Origin` on form posts before 70, and `Sec-Fetch-Site` arrived in 90), and a proxy or an extension can strip `Origin` from a current one. A forgery from one of those is not caught. For readers on browsers of this decade that is a risk worth carrying rather than threading a token through every form, and it is recorded here so it is carried knowingly; if it ever stops being worth carrying, the place to change is the one hook.

That is one hook on the server, in front of every route, rather than a token threaded through every form and checked in every handler. It holds whether or not there is a session to hang a token on, which is why the first form that needed it — the theme choice — could have it before sessions exist. `SameSite=Lax` does not do this job: it governs whether a cookie is sent with a cross-site request, not whether the response to one may set a cookie, and a hostile page was shown setting the theme cookie through it before this was added.

### 7.8 The web tier

`server.rs` in the web crate is the composition root, and the only file of it naming a concrete implementation, with the programs of `src/bin`. It builds what the site runs on, registers handlers with the mediator, and routes:

- `/api/site/*`: JSON, for the admin SPA. Session cookie
- `/api/v1/*`: the public API, for apps and other people's software. An API key, sent as a bearer token
- `/auth/*`: Sign-in with Google, its redirect and callback
- `/assets/*`: css and images, hashed filenames, long cache
- `/admin`, `/admin/*`: The built SPA; every path falls back to its `index.html`, rendered
- `/*`: Server-rendered public pages

Three routes of `/api/site` answer with no session, and each is limited for each address or left out with the reason (`requests/anonymous_limit.rs`): `/api/site/help/search` to 60 questions a minute, counted with the form on the help's first page; `/api/site/advantage-golf-croquet` to 60 a minute, a reader who is signed in not counted; and `/api/site/health` not at all, since the load balancer, the container's healthcheck and the deployment ask it often from one or two addresses, and a refused health check marks a working site as down. A refusal is `429` with `Retry-After`.

A public page works with JavaScript switched off. The admin SPA builds from `src/spa/admin/` into `dist/admin/`; in development Vite's dev server (`npm run dev:admin`) proxies `/api` and `/auth` to the site on port 3000.

Errors map in one place. A request refused for breaking its rules becomes `422` carrying every rule it broke, by code — except from a form, which shows itself again with each rule beneath its field (`form.rs`). An unknown route becomes `404`, and anything else unhandled, the mediator's other refusals included, `500` with a correlation id written to the log and nothing else said to the caller.

The log is written to standard output and nowhere else. On the server systemd puts it in a journal namespace of the site's own, `croquetscores` (server-setup.md §6 and §7), which keeps it for 90 days, and the site reads it back from there by running `journalctl --namespace=croquetscores --output=json` (`journal_server_log.rs`), so that an administrator can read it at `/admin/administrator/logs` and find the lines of a reference a reader was shown, or every line of a request by its id, without being on the machine. The morning summary reads it the same way. There is no copy in Postgres to keep in step or to prune: the journal is the log, it already keeps it for a set time and size, and reading it back costs a program run per page. The reader stops `journalctl` once it has as many entries as were asked for, newest first, so a long journal is not read to its end. The page reads a range of time, entered on Sydney's clock and made into UTC by the application. `journalctl` refuses `--since` together with the entry a page starts from, so on an older page the reader stops at the first entry taken before the range. Where there is no journal (the scenarios, and development), `JOURNALCTL` names a stand-in that answers from a file (`croquetscores-journal-stand-in`).

---

## 8. Cucumber

The specs are carried out by two runners. The site's features, every feature under `specs/` but the tooling's, are Cucumber for Rust's: those of `specs/domain`, `specs/infrastructure`, `specs/web-units` and `specs/web` are carried out by one test target each, and those of `specs/application` by two (below, and §8.3), each a program that reads the features and calls the steps beside them, and `cargo test --locked --test <name>` in `src/` runs one. The features of the repository's own tooling, in `specs/tooling/`, are Cucumber.js's, run through `scripts/test/run-cucumber.mjs` by `npm run test:tooling` and `npm run test:changed`. `npm test` runs every feature of both, through `scripts/test/test-all.mjs`: it builds the admin and the help, which the scenarios of `specs/web` are run against (§8.3), then runs `test:tooling`, then `test:without-web`, every feature of the site's but those of `specs/web`, and then `test:web`, stopping at the first that fails. `npm run test:without-web` (`scripts/test/test-without-web.mjs`) builds those features' test targets once with cargo and runs their programs in shards side by side, as many as `test:web` has, each runner that carries out a share told its share and the others in the order of their names to each shard in turn, as CI's are, each in its crate's folder as cargo would run it. Each shard writes what its targets say to `reports/without-web-shards/<shard>/output.txt`, and once all have finished the targets that failed in any are named together, each as the command that runs it again on its own, and kept in `reports/without-web-failed.txt` (`test-without-web.feature`). What the two share is in `scripts/test/shards.mjs`. It needs Postgres up (`npm run db:up`). `npm run test:web` (`scripts/test/test-web.mjs`) runs the features of `specs/web` in shards side by side, half as many as the computer has cores and no more than four, since each shard's sites hold a dozen or more connections to Postgres, which takes a hundred by default, unless told `--shards`, each a runner told its share with `--shard` (§8.3) and with a site, a database and a browser of its own, since one runner runs its scenarios one at a time. Each shard writes what it says and its reports to `reports/web-shards/<shard>/`, and once all have finished the scenarios that failed in any are named together and kept in `reports/web-failed.txt`, and what their sites were asked is gathered into `reports/route-hits`, where `npm run test:routes` reads it (`test-web.feature`). It refuses any argument, since a run of everything has nothing to be told and an argument passed on would reach `cargo test` as a filter and quietly run less (`test-all.feature`). Which folders are the tooling's is said once, in `scripts/test/tooling-specs.mjs`, for Cucumber.js's settings and both scripts.

Every feature of `specs/domain` is carried out by one runner, `specs/domain/domain.rs`, run by `cargo test --locked --test domain` in `src/`. A program to each steps file was linked with all it stood on, and building them was most of what a build of the domain's specs did: one does about a third of the work, measured as the time the processor spends, though on a computer with many cores it is no sooner done, since the many small programs were built side by side and the one is mostly built on one core. Each steps file is a module of the runner and still a world of its own, which carries out its own features, so the runner carries them out one world after another; an aggregate's world carries out the features of its folder but those with steps of their own beside them (`support/aggregate_features.rs`). The runner is told features by a glob from the root of the repository and scenarios by name, as the runner of `specs/web` is, and nothing else:

```bash
cargo test --locked --test domain -- --input specs/domain/text/slug.feature
cargo test --locked --test domain -- --input 'specs/domain/accounts/**/*.feature' --name 'its name'
```

Cargo does not list the steps files, so the runner does, and fails before anything is run where a steps file under `specs/domain` is not carried out, a feature under it is carried out by no steps, or a steps file has no feature of its own where it says. A run told features or scenarios that match none fails too, so that a mistyped path or name does not read as passing, and a run that fails ends by naming each steps file whose features failed, with the command that carries them out again (`domain.feature`). Editing one steps file builds the whole runner again, where it built one small program before, which is the price.

The features of `specs/application` are carried out by two runners, from the same parts as the domain's (`specs/domain/support/runner.rs`) and told features and scenarios as it is. Those carried out against nothing but the application are carried out by `specs/application/application.rs`, a test target of the application's crate, run by `cargo test --locked --test application` in `src/`. The rest are carried out against Postgres, which only the infrastructure may name, so they are carried out by `specs/application/over_postgres.rs`, a test target of the infrastructure's crate, run by `cargo test --locked --test application_over_postgres`. It loads the steps those features share, the application's in `specs/application/support/` and what the infrastructure stands behind them in `specs/infrastructure/support/`, once, under the names the steps files gave them, and runs every feature on one runtime, so that the template their scenarios' databases are made from is made once for the run, where each program made its own. It carries out a quarter of an hour of features, so each of CI's shards, and each of `npm run test:without-web`'s, carries out a share of its steps files, told `--shard 2/8` for the second of eight, rather than one shard all of them. Each runner reads which steps files the other carries out from the modules the other declares, and before anything is run fails where a steps file under `specs/application` is carried out by neither, or a feature there by no steps. Since every step the runner over Postgres loads is matched against every feature it carries out, no step is defined twice for one world among them, which `application.feature` checks before a feature can find it ambiguous.

```bash
cargo test --locked --test application -- --input specs/application/mediator.feature
cargo test --locked --test application_over_postgres -- --input specs/application/ports/accounts/sessions.feature
```

The features of `specs/infrastructure` are carried out by one runner too, `specs/infrastructure/infrastructure.rs`, a test target of the infrastructure's crate, run by `cargo test --locked --test infrastructure` in `src/` and told features, scenarios and a share as the others are. As the runner over Postgres does, it loads what its steps files share once and runs every world that needs a runtime on one, so that the template their scenarios' databases are made from is made once for the run, and each of CI's shards, and of `npm run test:without-web`'s, carries out a share of its steps files. Before anything is run it fails where a steps file under `specs/infrastructure` is not carried out, or a feature there by no steps but one with steps of Cucumber.js's beside it, a `.steps.ts` file, which is the tooling's. Each steps file keeps its world, so no step is defined twice for one world among what the runner loads, steps files included, and no two of its worlds have one name, since steps are told apart by the name of their world (`infrastructure.feature`).

```bash
cargo test --locked --test infrastructure -- --input specs/infrastructure/config.feature
```

The features of `specs/web-units` are carried out by one runner as well, `specs/web-units/web_units.rs`, a test target of the web crate, run by `cargo test --locked --test web_units` in `src/` and told features, scenarios and a share as the infrastructure's is. A program to each steps file was linked with the whole site and all it stands on. It loads what the steps files share once, and runs on one runtime every world that needs one and brings none of its own, so that the template the scenarios' databases are made from is made once for the run, and the browser is started once, and the example site the browser features open served once, for all of them (`support/browser.rs`). A steps file that brings a runtime of its own, as those whose time stands still do, still does. Its checks are the infrastructure's, made of `specs/web-units`: no steps file or feature is left out, no step is defined twice for one world, which the browser features, each of whose steps files says steps for `Browsing`, would meet first, and no two worlds have one name (`web_units.feature`).

```bash
cargo test --locked --test web_units -- --input specs/web-units/page/theme.feature
```

`scripts/test/cucumber.mjs` holds a profile for each kind of run of Cucumber.js. It is in `scripts/test/` and not in the root, where Cucumber looks for its configuration unless it is told otherwise, so every script that runs Cucumber says `--config scripts/test/cucumber.mjs`, and a person running it by hand, or an editor's Cucumber extension, has to as well. The paths and the loader in it are still read from the root, which is where it is run from. What they share is written once and spread into each; what tells them apart is which features they run and where they report:

- `default`, from `npm run test:tooling`: every feature of the tooling. Reports under `reports/cucumber`.
- `changed`, from `npm run test:changed`, which takes the features on the command line: the features `scripts/test/test-changed.mjs` names. Reports under `reports/cucumber-changed`. The site's feature files are left out of it, since cargo carries them out and Cucumber.js has no steps for them. Both scripts say so, and a run that was asked for nothing else fails with that said, since a run that left out everything it was given has run nothing (`specs/tooling/scripts/`).

- JavaScript rather than JSON, so the import list, the loader and the number of workers are said once, and the reasons can sit beside the settings as comments, which JSON has no room for.
- Every profile writes two reports, each named after the profile, so running one script does not overwrite what another last reported: `.html`, the whole run to be read in a browser; and `-summary.txt`, the count of scenarios and steps and the time the run took as a whole.
- Undefined and pending steps fail the run, so an unimplemented feature file cannot report green.
- Scenarios run six at a time, each on a worker thread of its own. Six is the cores of the machine it is worked on; a runner in CI has two, and is asked for two with `npm run test:tooling -- --parallel 2`, which overrides the file.
- tsx is applied twice over, once to each kind of thread. The runner starts Cucumber's bin through tsx, which is what the main thread loads the steps with. A worker thread does not inherit that, so `loader` names `scripts/test/cucumber-loader.mjs`, which Cucumber registers in each worker before loading anything: tsx's own hooks, handed the empty options that Cucumber does not give them and without which tsx takes itself to have been started with Node's deprecated `--loader` flag and refuses to run.

The scenarios of `specs/web` are run against what was built and not against the source, so the admin and the help are built before they are run (`npm run build:admin:alongside`, `npm run build:help`), and the runner builds the site's programs itself when cargo starts it: a run against a stale build tests yesterday's site and fails, or worse passes, for reasons that are nowhere in the code. `build:admin:alongside` writes the new build of the admin beside the old one rather than emptying `dist/admin/` first, as `build:admin` does, so that a build made while a run or `npm run dev` is under way does not delete the admin its site is serving; an asset's name changes with its content, so the new build only adds files. What it costs is that old assets pile up in `dist/admin/` until the next `npm run build`, which empties it.

### 8.1 Scenarios that need a database

Most scenarios reach nothing outside the process and run on a machine with no Postgres anywhere near them. Those that do are tagged `@postgres`.

Each `@postgres` scenario of the crates' features runs in isolation, over a database of its own, made from a template the run migrated once and dropped when the scenario is over (`specs/infrastructure/support/database/database.rs`). Scenarios cannot share one: two of them writing the same tables would pass or fail according to the order they ran in. Every database made there is named for the `zzz_delete_me_spec_` prefix, which sorts them after every real database in a list and says what they are to whoever finds one there, and for the process that made it, so that one left behind by a run that was killed is dropped by the next, and a run still going is not touched. A run of `specs/web` makes one database for its site instead (§8.3).

A database that is not running is the ordinary way for these to fail, and it is not a fault in any of this. The harness says so in those words and names `npm run db:up`, rather than letting a connection refusal surface as a trace that reads like a bug in the harness and never mentions that a container is involved.

### 8.2 Scenarios that need a browser

Some claims cannot be checked by reading the thing that makes them. Whether a menu opens with JavaScript switched off, whether a control is on the page at one width and gone at another, whether something meant for a thumb is big enough for one — a browser answers these and nothing else does. Those scenarios are tagged `@browser`, and like `@postgres` they are the exception rather than the rule.

A `@browser` scenario gets a browser context of its own and a page in it, and **scripting is switched off** unless the scenario asks for it back. That is not caution, it is the subject: the public pages are required to work without JavaScript, and a browser that has been given none is what turns that requirement into a test rather than an intention. Each scenario gets a context of its own, so no cookie is carried from one scenario to the next.

The admin a `@browser` scenario drives is the one built into `dist/admin/`, not its source, which is why it is built before they are run (§8).

The help is built the same way and for the same reason: `npm run build:help` runs `croquetscores-build-help`, which turns `src/help` into `dist/help/` (a JSON file of title and HTML for each page of each language, and each language's pictures), and fails where a page links to a page or shows a picture that is not there. The site reads a page or a picture from `dist/help/` when it is asked for, in the reader's language and in English where that language has none, so a page edited while `npm run dev` runs needs only `npm run build:help` and a reload.

The help is searched from Postgres (`help_search_pages`), which holds a copy of each page's title, headings and words, with the rules of the page's language that cut them into words. The site makes it as it starts, from `dist/help`, and again only when what the build wrote differs from what the copy was made from; the fingerprint of that is kept in `help_search_state`. So a page edited while `npm run dev` runs is read at once but searched only after a restart. A failure to make the copy is logged and the site carries on, with the search finding what was there before.

The pictures are made by `npm run help:screenshots -- <language folder>…` (`croquetscores-help-screenshots`), which is run by hand and not by any of the scripts above. It walks the guide in a browser against the site, creating the example tournaments through the admin's own forms and dialogs, and photographing each screen as the guide describes it, in the language asked for. It needs Postgres up (`npm run db:up`) and a font for each script it draws: Arabic and Greek draw as empty boxes without `fonts-noto-core`. Each language's pictures sit in `src/help/<language>/…/images/`, beside the pages that show them.

The `@browser` scenarios drive Chromium, and only Chromium, since a second engine is a second download on every run and wants a reason, with [playwright-rs](https://github.com/padamson/playwright-rust) (`playwright-rs` 0.22, a dev-dependency of `src/crates/web` and a dependency of `src/crates/web-specs`, with its default features off and `ring` on, since the default brings OpenSSL by way of native-tls). It runs Playwright's own driver, so a step is written with Playwright's own locators and waiting; the support the browser features share is `specs/web-units/support/browser.rs` and `specs/web/support/browsing/browser.rs`, and a site the first opens is served on a socket of its own there, on a port the machine chooses. What it costs: it is before 1.0 and a community project rather than Playwright's own, and it brings Playwright's Node driver and a browser of its own. Its build script fetches the driver, Node and `playwright-core`, into `~/.cache/playwright-rust/<version>/`, and its version rides `Cargo.lock`: 0.22.0 wants driver 1.65.2, which wants Chromium revision 1255, and nothing else pairs. The support refuses to launch a browser unless the driver it finds says it is the version the crate was built for, since behind it in the order the crate looks in is any Playwright installed globally by npm, which would drive a browser of another revision.

The browser itself is installed by hand, once, with the driver's own command, into `~/.cache/ms-playwright`: `~/.cache/playwright-rust/1.65.2/playwright-1.65.2-linux-node26.13.1/node ~/.cache/playwright-rust/1.65.2/playwright-1.65.2-linux-node26.13.1/package/cli.js install chromium`. Where `PLAYWRIGHT_BROWSERS_PATH` is set, as it is in a container that has a browser of its own for another Playwright, it is unset for the install and for the run, or the scenarios look for revision 1255 beside one that is not it. Behind a proxy that signs TLS again, the build script's own download fails, since it trusts only the certificates it bundles: the cache is then filled by hand from `registry.npmjs.org` and `nodejs.org`, checking `playwright-core`'s digest against npm's and Node's against its `SHASUMS256.txt`, and the install is given the proxy's certificates with `NODE_EXTRA_CA_CERTS`. CI's `specs` and `web` jobs, and `browser.yml`, install Chromium with the driver's `cli.js` as above, after a build has fetched the driver, and caches `~/.cache/playwright-rust` and `~/.cache/ms-playwright` between runs, keyed on `Cargo.lock`. Had another crate been chosen, such as one speaking to Chromium directly over its DevTools protocol, only the browser steps of the web crate would change: the specs, the site and what it serves would not.

### 8.3 Specs of the website alone

`specs/web/` holds the scenarios that are about the website as a reader meets it, and nothing else. They import nothing of the repository. The site is **started as a process of its own** (`croquetscores-site`, on a port that is free and never 3000) over **a database of its own**, and a scenario knows it only by its address: a browser, or a plain request. What is started is a command, and what it is told is settings, as whoever deploys it would tell it.

The programs are `croquetscores-site` and `croquetscores-migrate` of the same build as the runner, found beside it in `src/target/debug`, or in the target `CARGO_TARGET_DIR` names, and built first when cargo starts the runner, so that the site a run holds to these scenarios is the one in the working tree. Every feature is carried out by one runner, `cargo test --locked --test web` in `src/`, with every step loaded together, since a feature uses steps defined beside others. It is told which features by a path or a glob from the root of the repository, and which scenarios by name:

```bash
cargo test --locked --test web -- --input specs/web/common/security_headers/security_headers.feature
cargo test --locked --test web -- --input 'specs/web/common/**/*.feature' --name 'its name'
```

`-- --shard 2/16` runs a sixteenth of the features, as CI's shards each do, shared out by how long each took when last timed, which `specs/web/durations.txt` keeps, and `-- --tags @browser` the `@browser` scenarios, as `browser.yml` does. The CI workflow runs them all on every pull request, `@browser` scenarios included (§13).

A run that fails ends, after its summary, by naming each scenario that failed with its feature file and line, and the command that runs it again on its own, and keeps the same names in `web-failed.txt` among the reports, written afresh by every run, so that they can still be read once a long run has scrolled out of the terminal (`web.feature`, `specs/web/support/running/failures.rs`).

Starting a site takes longer than most scenarios do, so a run starts one site and one database, and runs its scenarios one at a time, each beginning by telling the site to forget what the last one left. The database is named `zzz_delete_me_spec_w…`, made from a template that was migrated once, and dropped with the site when the run ends (`specs/web/support/running/site.rs`).

What a scenario needs that no page lets it do is done through the site's **test control** (`test_control.rs` in the web crate, and the files beside it whose names begin `test_control`): setting the clock, forgetting what was kept, making and forgetting an account, handing back a session to be held as the cookie, and adding what a tournament is made of through the commands the site's own pages send (tournaments, blocks, knockouts, Swiss draws, players, teams, tests, entries, scores, manager notes, commentaries and comments, with moving, withdrawing and archiving them). A scenario names a thing by what it called it and the control answers with its id, which the world of `specs/web/support` keeps. What a scenario sets up is stamped at the moment it last had the clock read, or a usual one, so that what a page says of how long ago it was does not depend on how long the scenario took; an account and its links are stamped by the machine's clock, so that a clock set into the past does not make them stale. For the account pages it also tells what email is queued for an address (and what filled it in), what an account is called and whether it is confirmed, how many accounts, sessions and failed sign ins there are, whose session a cookie is, sends a way back in or the asking to forget, makes an imported account, gives and takes away a role, and says how many emails, askings and failed sign ins were written before. Never Google: reCAPTCHA judges as the scenario says and keeps the tokens it was asked about, and reCAPTCHA and Have I Been Pwned can each be taken down and brought back. The harness reads the site's log as it is written. The site is given the control by one setting, `TEST_CONTROL_TOKEN`, and guarded twice, each guard enough alone:

- The site **refuses to start** with a token unless its database is named as the specs name theirs, which no real database is. A token left in a real site's settings stops it starting instead of opening it.
- Every call carries the token in `x-test-control`, or is answered exactly as a page that is not there would be, so that nobody without the token learns the routes exist.

A site that has the control also has what a spec run must not do without it: it never asks Have I Been Pwned, and it offers the test locale (`en-XA`, English with every phrase marked, made from the English catalogue by `test_locale.rs`), which nobody else is offered. The control grows as the scenarios need it: a thing a scenario cannot do through a page is added to it, with a scenario that says so, and never done by reaching into the site's code.

The words a reader sees are written in the features and steps **literally**, in English. They are not read from the site's catalogues, so that a changed wording fails the scenarios that say it, which is what they are for.

A scenario that needs a site told settings of its own, such as no proxy believed, search engines welcome, the emergency contacts, the administrator or the version, starts a second site over the same database with them in its environment (`site_told`, `specs/web/support/running/site.rs`), as a deployment is told them; settings told one after another are told together. The version and the countries the world rankings list are settable only on a site that has the test control. What stands outside the site is stood in for by servers of the run's own: the world rankings' lists and Google (`specs/web/support/stand_ins/fake_world_rankings.rs`, `google_stand_in.rs`), which the site is told where to find as a deployment is told where the real ones are (`WORLD_RANKING_AC_ADDRESS`, `WORLD_RANKING_GC_ADDRESS`, `WORLD_RANKING_WAIT_MILLISECONDS`; and, for a site that has the test control only, `TEST_GOOGLE_ADDRESS`). What a scenario reads of what the site kept, it reads from the test control as plain data (`specs/web/support/running/kept.rs`).

A statement about how the site is built rather than what it does, such as a function of the web crate or a router put together for the purpose, is a feature of `specs/web-units/` instead.

Every route the site registers is asked by some scenario, and a pull request that adds one nobody asks fails for it. A run keeps what its sites were asked, read from the site's log, in `reports/route-hits/` (`specs/web/support/running/route_hits.rs`); `npm run test:routes` runs `croquetscores-check-routes` (`route_check.feature`), which asks the site program for its routes (`croquetscores-site --list-routes`), and names the routes no request reached. The site reads them from axum's router as it is written out for debugging, since axum has no other way to be asked; a version of axum that writes it otherwise makes the site list none, which the feature's own scenarios fail on. CI runs it after every shard of the site's scenarios has passed, over what all eight kept. A route asked is not a route asserted, which is for the feature to say; what this finds is the route no scenario reached. A route knowingly left unasked is written in `specs/web/routes-not-asked.txt` with its reason, and is reported once it is asked after all. A run of some of the features reaches some of the routes, so locally the check is only meaningful after the whole of `specs/web`, with `reports/route-hits/` emptied first by hand, since the runner adds to what is there and an earlier run would be counted.

### 8.4 Gherkin conventions

- A `.feature` file describes behaviour. Method names, signatures and encodings belong in the step definitions and in the types of `src/crates/`, where a reviewer sees them.
- Steps are written to be reused: one value to a step, and a set asserted by naming each member.
- Land a large feature one `Rule:` block at a time, so review stays tractable.
- Shared state between steps is declared on the World of the runner the feature is in.

---

---

## 9. Lint, format, and enforcing the layers

The Rust is held by rustfmt and by Clippy, with every warning an error (`cargo clippy --all-targets --locked -- -D warnings` in `src/`), and with the lints the workspace turns on in `src/Cargo.toml` and `src/clippy.toml`. The layers are held by the crates' dependencies (§2), and the specs' layers by `layers.feature` (§3).

The TypeScript is held by `eslint.config.js`, with `typescript-eslint`'s type-checked rules, and by Prettier (`.prettierrc.json`: `{ "semi": true, "singleQuote": false, "trailingComma": "all" }`). Beyond the recommended rules it holds one thing: what the admin shares, in `src/spa/admin/shared/`, names nothing of the admin's pages. It lints no Rust, and is told to leave alone what cargo builds, in `src/target`, which has JavaScript in it once `cargo doc` has run.

`disableTypeChecked` covers the plain JavaScript — the configuration and the scripts — because there is no `tsconfig.json` that includes them and so no types to check them against; the handful of Node globals they use are named there rather than pulled in from a `globals` package, on the grounds that a short list that is true beats a long one. The admin gets a block naming its own `tsconfig.json`, since the root one excludes it.

---

## 10. npm scripts

`package.json` is where the scripts are; what each family of them does:

- `build:admin`, `build:admin:alongside` and `dev:admin`: Vite, for the admin.
- `build:help`, `build:version`, `db:*` (but `db:up` and `db:down`, which are Docker's), `export:tournaments`, `summarise:log`, `email:tournaments-added`, `help:screenshots`, `deploy` and `ssh`: a program of the site's each, run by `scripts/run-program.mjs`, which reads `.env` for it where there is one, builds it with cargo in `src/`, where rustup finds the toolchain `rust-toolchain.toml` names, and runs it from where it was asked, so that a file named on the command line is found. Run from the root with `--manifest-path`, cargo would build with whatever toolchain the computer has by default. What follows `--` is the program's: `npm run db:access -- on`.
- `build:site`: the site and its migrations as programs, for `test:routes` and `help:screenshots`. `build`: the admin, the help and the version.
- `dev`: migrates the development database and serves the site, with `.env` (`scripts/dev/dev.mjs`). It does not watch for changes: stop it and run it again, which builds only what changed.
- `test`: every feature, the tooling's and the site's (§8). `test:tooling` and `test:changed`: the scenarios of the tooling. `test:without-web` and `test:web`: the site's features, but for and of `specs/web`, in shards side by side. `test:routes`: the check that every route was asked (§8.3).
- `typecheck`, `lint` and `format`: §9.

On the server there is no cargo, so there the script builds nothing and runs the program a deploy brought into `src/target/release` instead. It knows them by the file `commit` beside them, which only a deploy brings, so that a developer's own `cargo build --release` is never run in place of a build of the code in front of them, and it refuses programs of another commit than the one checked out. Where there is neither cargo nor a deploy's programs, it says so, and gives the program's own name to run instead (`specs/tooling/scripts/run-program.feature`, `docs/operations/deploying.md` §1).

---

## 11. README and LICENSE

### README.md

Written for whoever arrives at the repository knowing nothing: what this is, how to get it running, and where to look next. It is not this document. `docs/SETUP.md` says how the repository was built and why; the README says how to use it, and links here for the rest.

It is short on purpose. Anything that has to be kept in step with the code — the list of operations, the shape of an endpoint — belongs in a `.feature` file, which cannot go stale without the build going red.

It says what this is, how to get it running — including the browser the scenarios drive, which `npm ci` does not fetch — what the checks are, and which document to read for what. `README.md` is the copy that counts; repeating it here would be a second one to keep true, and it drifted within a day of being written.

### LICENSE

The GNU Affero General Public License, version 3, as the Free Software Foundation publishes it, unchanged: the text at <https://www.gnu.org/licenses/agpl-3.0.txt>. The code is open source. Until this change it was proprietary ("all rights reserved").

The Affero license, and not the ordinary GPL, because the code is a website. The GPL asks nothing of someone who changes it and runs it as a service, since they distribute nothing; the AGPL asks them to offer their users the source of what they run, which is what stops a changed copy of the site being kept closed. It does not stop anyone using the code commercially, and does not try to: no license that did could be called open source.

It is `AGPL-3.0-only` and not `-or-later`: this is a decision to be bound by version 3 and not by whatever a later version says. Moving to `-or-later` can be done by the copyright holder at any time; moving back cannot.

The file is named `LICENSE` with no extension, which is where GitHub looks, and GitHub recognises it and shows the badge. `package.json` carries `"license": "AGPL-3.0-only"`, which is the SPDX name, and `"private": true` (§4), which stays: it is what stops the site being published to npm by accident, and says nothing about the license.

The code is Tim Murphy's alone, apart from the dependency updates Dependabot proposes, so the license could be chosen without asking anyone. Contributions from others would need to be accepted under the same license, and say so in whatever asks for them.

---

## 12. Git housekeeping

`.gitignore`:

```
node_modules/
dist/
reports/
coverage/
*.tsbuildinfo
.env
.vscode/settings.json
```

`.gitattributes`, so `.feature` files keep LF endings on Windows:

```
* text=auto eol=lf
```

---

## 13. CI

`.github/workflows/cla.yml` is one of the other workflows that run on a pull request, and it is not CI. It asks the author of a pull request to sign the agreement in `CLA.md`, records who has in a file on a branch of its own (`cla-signatures`), and sets a `CLA` status. It is written here, in `.github/scripts/cla.mjs`, with GitHub's own `actions/github-script` and no other action, because the usual one for this (the CLA Assistant's) was archived by its owner and runs on a Node that GitHub is retiring, and a workflow that may write to any pull request is not one to leave on code nobody keeps. It runs on `pull_request_target`, which gives it the rights to comment on a pull request from a fork, so it never checks out the pull request's code: what a pull request contributes is read as data through the API. Making the `CLA` status required before a merge is a setting on `main`'s branch rule, not something the workflow can do.

GitHub blocks `pull_request_target` in a public repository unless an Actions policy allows it, and a blocked run ends in `startup_failure` with no jobs, saying only that the workflow file is likely at fault. The policy that allows it here is a setting and not a file (Settings, Actions, Policies): `Allow pull_request_target for the CLA check`, which targets `.github/workflows/cla.yml` alone and allows it `pull_request_target` and `issue_comment`. An event added to that workflow's triggers has to be added to the policy, and so does the new path if the file is renamed.

`.github/workflows/ci.yml` is CI. It runs on every pull request and on nothing else, since `main` is only reached by squash-merging a pull request whose run passed on its own branch, and the file itself is where what each job does is said, with why beside it:

- `check` runs `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`.
- `tooling` lints and typechecks the TypeScript, builds the admin, and runs the scenarios of the repository's own tooling (`npm run test:tooling`).
- `specs` runs every feature under `specs/` but those of `specs/web`, as `npm run test:without-web` does, in eight shards side by side. Each shard takes every eighth of the workspace's test targets in the order of their names, as `cargo metadata` lists them, the runner of `specs/domain` being one of them (§8), and builds and runs only those, since building them is most of the time, and a feature added to a crate's `Cargo.toml` is taken up without the workflow being told. Each shard installs Chromium with playwright-rs's driver (§8.2) and brings up a Postgres of its own.
- `web-build` builds, once, what the shards of `web` run: the runner of `specs/web`, the site's programs, the admin and the help, since the site serves them and does not build them. It hands them on as an artifact.
- `web` runs the features of `specs/web` against the site, `@browser` scenarios included, in sixteen shards, each with a Postgres of its own and Chromium. The features are shared out by how long each took when last timed (`specs/web/durations.txt`), so that the shards finish together.
- `routes` waits on `web`, and names any route that no scenario of any shard of `web` asked (§8.3).

`check`, `specs` and `web-build` start from the dependencies as `main` built them, which `.github/workflows/cache.yml` builds and keeps on every merge to `main`. CI saves no build of its own: a cache a pull request saves is for its own runs alone, and GitHub keeps ten gigabytes in all, which builds of pull requests would fill, pushing out `main`'s. It does save playwright-rs's driver and Chromium where it finds none to restore, a few hundred megabytes rather than gigabytes, since `web-build` hands them to the shards of the same run that way.

A shard that fails does not stop the others, so that a run names every scenario that failed. The Rust code is not analysed by CodeQL: it was taken out of GitHub's default setup for the repository, which analyses the admin's TypeScript and the workflows, weekly and on every pull request.

`.github/workflows/browser.yml` runs every `@browser` scenario of `specs/web` on request, in one job, and `.github/workflows/deploy.yml` builds the programs the server runs and deploys them (`docs/operations/deploying.md` §8). Both are started by hand.

`.github/workflows/audit.yml` runs `cargo audit` over `src/Cargo.lock` on every pull request, every day on `main`, and on request. It fails on any advisory of a vulnerability that RustSec has published about a dependency, whatever its severity, since many carry none; a crate that is only unmaintained, unsound or yanked is reported without failing it. An advisory that does not reach the site is ignored in `src/.cargo/audit.toml`, with the reason beside it. cargo-audit is installed at a fixed version, as the third-party actions are named by a whole commit, since it runs on `main`. Its second job runs `scripts/npm-audit.mjs`, which asks `npm audit` about every package in `package-lock.json`, those npm calls dependencies of development included, since React is one and is built into the admin. It fails on an advisory of high or critical severity and reports the rest. npm audit has no ignore list of its own, so an advisory that does not reach the site is written in `npm-audit-ignore.json` with its reason; an entry with no reason, or for an advisory no longer reported, fails the run (`specs/tooling/scripts/npm-audit.feature`). Dependabot (`.github/dependabot.yml`) is what moves the dependencies on; this is what says when one has to be.

`.github/workflows/scan.yml` has OWASP ZAP attack the site each week on `main`, and on request on any branch. It starts a copy of the site on the runner, with a database of its own and no mail server, and never scans the live site: `SECURITY.md` asks nobody to, and the four websites share one server, so a scan of a `try` website is a scan of `croquetscores.com` too. ZAP crawls every page it can reach without signing in, looks over what each answers, then attacks each address and form it found. `.github/zap/plan.yaml` is what it does: a finding of medium or high risk fails the run, and one ZAP reports that is not so of the site is marked a false positive there, with the reason beside it. The report is kept as the run's artifact for a day. A second job emails `ADMINISTRATOR_EMAIL_ADDRESS` whether the scan passed, failed or did not finish, through Brevo. It needs five secrets of the repository, under Settings, Secrets and variables, Actions: `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER_NAME`, `SMTP_PASSWORD` and `ADMINISTRATOR_EMAIL_ADDRESS`, with the same values as the site's settings of those names (`docs/operations/configuration.md`). They are the repository's and not the `production` environment's, which only `main` can read, so that a scan of a branch is emailed too. The run fails where one is missing. ZAP's image is named by its digest, as the third-party actions are named by a whole commit. The same scan of a copy of one's own is `docker run` as the workflow has it, once the site is running.

`.github/workflows/delete-closed-pr-caches.yml` runs when a pull request is closed, merged or not, and on request. It deletes the caches of every closed pull request, which no other run can read.

`.github/workflows/comment-on-closed-issues.yml` runs when a pull request is merged, and comments `Implemented, deployment pending` on each issue of this repository that it closes, since the issue is closed at the merge and what it asked for reaches the site only at the next deploy. A pull request from a fork is passed over, since its run's token cannot comment and `pull_request_target` is not allowed here for anything but the CLA check.

`.github/workflows/comment-on-deployed-issues.yml` runs when a run of Deploy has succeeded. It takes the commits `main` moved by since the commit the Deploy run before it that succeeded put up, and comments `Deployed v1234 at 19 December 2026 14:03:22 UTC, 20 December 2026 01:03:22 AEDT` on each issue that their pull requests closed and that is still closed: the version as the site's footer shows it, and the time the run finished, in UTC and in eastern Australia (AEDT or AEST, as the date has it). It is a workflow of its own, not a job of `deploy.yml`, so that a comment that could not be made does not show a good deploy as failed. With no earlier Deploy run that succeeded, or one whose commit is not behind this one's, it tells no issue.

Nothing is kept of a run but what GitHub shows of it: a failing scenario is read off the log of the shard it failed in, and run again locally.

CI brings up the same `compose.yaml` a developer does, rather than declaring a `services:` block. A second description of the database is a second thing to keep in step.

---

## 14. Done when

```bash
cd src && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cd ..
npm run lint        # clean
npm run typecheck   # clean, the specs and the admin
npm run build       # dist/admin/, dist/help/ and, with whole history, dist/version.json
npm run db:up
npm test            # every feature passes, the tooling's and the site's
npm run test:routes # every route was asked
npm run db:down
```

and, by inspection:

- `README.md` and `LICENSE` are present, and the README's commands are the ones that actually work.
- `/tests` does not exist and nothing invites anyone to create it.
- The domain's crate depends on no other crate of the workspace.
- `server.rs` and the programs of `src/bin` are the only files of the web crate that name the infrastructure's.
- The public side renders with JavaScript switched off, and `/admin` loads the SPA on a deep link.
- With Rust and Node installed, a fresh clone reaches green with `npm ci`, the browser installed as §8.2 says, `npm run db:up` and `npm test` — and nothing else, and nobody had to be asked anything.
