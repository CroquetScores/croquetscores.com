# SETUP.md — Repository Setup Specification

Taking this empty repository to a working skeleton. TypeScript throughout, Postgres in Docker, three things served over HTTP, Gherkin as the only tests, CI on GitHub, and a mediator, CQRS and event store written here rather than installed.

This document specifies the **setup**. It does not specify behaviour: behaviour belongs in `.feature` files under `/specs`, and this says how those come to run.

---

## 1. Requirements, and the decisions they force

- **TypeScript**: Node 22 LTS, npm, ESM, `NodeNext` resolution, `strict`
- **Postgres in Docker**: `compose.yaml`, Postgres 18, port 5432, one definition used by developers and CI
- **Auth: email address + password**: argon2id hashing, opaque session cookie for browsers
- **Auth: Google and Facebook**: Google over OIDC, Facebook over OAuth 2.0 + Graph
- **Auth: the public API, for mobile apps and other people's software**: Bearer JWT access token + rotating refresh token. Not built yet
- **Web: an API for the site's own pages**: `/api/site`, JSON, for the admin SPA. The public API, for mobile apps and other people's software, will be designed apart from it and take `/api/v1`
- **Web: static pages for the public side**: Server-rendered HTML, no client framework, works without JavaScript
- **Web: a SPA at `/admin`**: React built by Vite, served as static files with a history fallback
- **Gherkin**: Cucumber.js, the only test runner
- **CI via GitHub**: Actions: lint, typecheck, build, then every scenario, the `@browser` ones too, against the compose database, in eight shards, on a pull request and on nothing else
- **Roll its own mediator, CQRS, event store**: Written in `src/application` and `src/infrastructure`; no framework decides their shape
- **Layers: web, infrastructure, application, domain**: Enforced by ESLint, not by good intentions
- **`/src` for source, `/specs` for `.feature` files**: Steps live beside their feature
- **No `/tests` folder**: Stated as a rule below so nobody adds one back
- **No ambient clock**: Every command carries `requestedAt`; the domain is told the time, never asks for it
- **A real browser for what only a browser can answer**: Playwright drives Chromium from Cucumber steps: a driver under the one runner, not a second one. The Rust port drives it with playwright-rs (section 8.2), which runs the same Playwright

**Two decisions confirmed, and recorded here so they are not reopened by accident:**

1. "Static pages for the public side" means _not a SPA_: HTML rendered on the server, cacheable and indexable, rather than a build-time export of files to a CDN. Should an export ever be wanted, only `src/web/public/` changes how it delivers; the page modules stay as they are.
2. HTTP itself is not rolled. Fastify handles parsing, routing and cookies. Rolling a mediator is a modelling decision about this application; rolling an HTTP stack is not, and it buys nothing. Fastify is confined to `src/web/`. The Rust port's framework is axum, confined in the same way to `rust/crates/web`: no other crate depends on it. The port already runs on tokio (sqlx, reqwest), and axum is tokio's own framework, so there is no second runtime; what the TypeScript site does with a Fastify hook is a tower layer over the router, which can be specified alone; and a router is driven in process with `tower::ServiceExt::oneshot`, as the TypeScript specs drive Fastify with `inject`, so no socket is opened. actix-web brings a runtime of its own, Rocket shapes the code with its macros, and the smaller frameworks have smaller communities. Had it gone another way, only the web crate would change.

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

Dependencies point inwards and never outwards:

- **domain** imports from `domain` only. It does not know the other layers exist.
- **application** may import from `domain`. Never from `infrastructure`, never from `web`.
- **infrastructure** may import from `application` and `domain`.
- **web** may import from `application` and `domain`. It may name `infrastructure` in exactly one file — `src/web/server.ts`, the composition root, where concrete implementations are chosen and wired.

When an inner layer needs something it cannot do itself — hash a password, verify a Google token, read a row, send mail — it declares an interface in its own `services/` folder describing what _it_ wants. `infrastructure` implements that interface at the mirrored path. The interface is written for the layer that needs it, never shaped around what an implementation would find convenient.

One interface is implemented by `web` instead: writing an email's words. The email queue is infrastructure, and needs an email written before it can send it, but the words are the reader's, kept in the same catalogue as every word a page shows, so that a language is added to the site by adding one catalogue. Writing them is presentation, which is `web`'s. So the application declares an email writer in `services/`, `web` implements it from the catalogue, and `server.ts` hands that to the queue. The queue imports only the application's declaration, and nothing in `infrastructure` reaches into `web`. It is the one place `web` implements a service; anything else that needs words a reader will see should come the same way rather than keep words of its own.

ESLint enforces all of this (§9); breaking it fails CI.

---

## 3. Layout

```
/src
  /domain
    /common                Uuid, Result, DomainEvent, AggregateRoot, the event
                           registry, validation primitives
    /aggregates            one folder per aggregate root
      /{aggregate}         the root, and the id it is known by
        /events            concrete domain events
        /value-objects
    /services              interfaces the domain names
  /application
    /common                Mediator, Command, Query, Handler, Behaviour, the
                           behaviours that need nothing outside the application,
                           and the one repository every aggregate is loaded and
                           saved through, over the event store
    /operations            one folder per area, holding commands, queries,
                           validators, handlers and result types together
    /projections           read-model builders: events in, rows out
    /services              interfaces the application names — EventStore,
                           PasswordHasher, IdentityProvider
  /infrastructure
    /config                settings and secret loading
    /database              connection pool, migration runner, /migrations/*.sql,
                           the unit of work and the two transaction behaviours
    /event-store           the Postgres event store, append and replay
    /read-models           query implementations over projected tables
    /identity              argon2id hashing, token issuing, Google, Facebook
    /services              every other adapter, at the path it mirrors
  /web
    server.ts              composition root: builds everything, starts Fastify
    /api/site              JSON endpoints, for the admin SPA only
    /auth                  sign-in, sign-out, OAuth redirect and callback,
                           token issue and refresh
    /public                server-rendered public pages and their templates
    /admin                 the React SPA, its own tsconfig, built by Vite
    /common                request context, error mapping, cookies, CSRF
/specs                     mirrors /src; each .feature sits with its .steps.ts
  /support                 World, hooks, the example requests and events, shared
                           step helpers
  /domain /application /infrastructure
                           the specs of the layer of the same name
  /web                     the website by its address alone: black-box specs
  /web-units               the specs of the web tier that run in-process, and
                           have not (or cannot be) been made black-box
/scripts                   the repository's own tooling: building, testing,
                           deploying, and looking after the database and the site
/assets                    css and images served as static files
/docs/help                 the help, in Markdown, one folder for each language
```

Rules across the tree:

- A feature and its step definitions share a folder, and both are named after the source file they describe, casing and all: `Mediator.feature` and `Mediator.steps.ts` for `Mediator.ts`. The folder is named for the same thing in lower case, hyphenated where it runs to more than one word — `specs/domain/common/read-only-date/ReadOnlyDate.feature` — so a capital letter in a path always means a file, and a file with one holds a type. The code they drive sits under the matching path in `/src`. Under `specs/rust/` the names are Rust's instead: files and folders are snake case, as the module and its folder are in `rust/crates/domain/src`, so the path of a spec is the path of its source — `specs/rust/domain/read_only_date.feature` for `src/read_only_date.rs` — and a folder of a method's features is named as the method is, and a folder of features that span several methods for the behaviour they share.
- Where a class has more to say than one feature can be read as, each of its methods gets a feature of its own, in a folder beneath the class's named for the method, the feature cased as the method is: `specs/domain/aggregates/accounts/account/set-new-password/setNewPassword.feature` for `Account.setNewPassword`.
- `specs/support/` is the exception: it holds what every feature shares, so it is loaded everywhere and may not reach into `src/infrastructure/`.
- A spec obeys the import rule of the layer it describes. `specs/domain/` may reach `src/domain/` and no further out. `specs/infrastructure/` is the one place a spec touches a concrete implementation, because that is precisely what it is describing.
- The Rust port's specs obey the same rule, and since Cargo cannot hold it for them, `specs/rust/application/layers.feature` does. The application's steps, in `specs/rust/application/support/`, name nothing of the infrastructure: their world holds what the application asks for, as the application's own traits, and the infrastructure's steps in `specs/rust/infrastructure/support/` stand it up, Postgres and all, as `specs/infrastructure/support/` does for the TypeScript site. An application feature carried out against Postgres has a runner in the infrastructure's crate that includes the two halves and puts them together, and defines no steps of its own. The web tier's steps are under `specs/rust/web-units/` and run by its crate, and no file of the steps beneath it, the domain's, the application's or the infrastructure's, names the web tier's crate or includes a file of its steps.
- `specs/web/` imports **nothing** of the repository: not `src/`, not `specs/support/`, not another layer's specs, and not `specs/web-units/`. It starts the site as a process of its own and knows it by its address, so a scenario there is a statement about the website and not about how it is built (§8.3). ESLint enforces it (`black-box/only-the-site` in `eslint.config.js`), and so does the way Cucumber is run (§8.3), so breaking it fails the build rather than being noticed in review.
- Where a feature describes an interface, the fake that satisfies it sits beside that feature, so the fake and the scenarios defining it stay together.
- **There is no `/tests` folder.** Anything worth testing is worth stating as behaviour in a `.feature` file.
- `NodeNext` ESM means relative imports carry `.js` even in TypeScript sources: `import { Account } from "../Account.js";`

---

## 4. Package and dependencies

```bash
npm init -y
npm pkg set name="croquetscores" type="module" private=true license="AGPL-3.0-only"
npm pkg set engines.node=">=22.13.0"
```

Runtime:

```bash
npm install \
  fastify @fastify/cookie @fastify/static @fastify/formbody \
  pg @node-rs/argon2 jose markdown-it
```

Development:

```bash
npm install --save-dev \
  typescript@^5 @types/node @types/pg tsx \
  @cucumber/cucumber playwright \
  eslint typescript-eslint @eslint/js prettier \
  vite @vitejs/plugin-react react react-dom @types/react @types/react-dom \
  @types/markdown-it
```

The browser binaries are not in the package, and are fetched once:

```bash
npx playwright install chromium
```

- `@node-rs/argon2` ships prebuilt binaries, so a fresh clone needs no compiler.
- `playwright` is the library, not `@playwright/test`. The runner here is Cucumber and stays Cucumber; what Playwright adds is a browser for step definitions to drive.
- `jose` signs and verifies the mobile JWTs and validates Google's `id_token` against its JWKS. Facebook needs nothing beyond `fetch`.
- `markdown-it` draws what the site's writers write in Markdown: a commentary's comments, a tournament's subtitle in the header, and the notes its managers write, both on their pages and in the admin's Preview, which draws a note as its page does so that what a manager sees is what a reader will (`markdown.ts`). It is set with HTML turned off, so that it draws Markdown and nothing else, and HTML typed in a comment is shown as the characters it is. That is the whole of the guard: a comment is kept as it was typed, since taking its tags out as it was kept, as a browser would tell them, was tried, and was more than a comment needs and the source of fault after fault. A parser of the site's own was the other way, and was not taken: Markdown has more corners than it looks, and a renderer that gets one wrong is a way into the page.
- `typescript` is pinned to `^5`; TypeScript 6 stops auto-including everything under `node_modules/@types`, which is why the configs below name `types` explicitly.

---

## 5. TypeScript configuration

Three configs, because the SPA compiles for a browser and the rest for Node.

`tsconfig.json` — server, specs, and the shared base:

```json
{
  "compilerOptions": {
    "target": "ES2023",
    "lib": ["ES2023"],
    "types": ["node"],
    "module": "NodeNext",
    "moduleResolution": "NodeNext",

    "rootDir": ".",
    "outDir": "dist",

    "strict": true,
    "noUncheckedIndexedAccess": true,
    "noImplicitOverride": true,
    "exactOptionalPropertyTypes": true,
    "noFallthroughCasesInSwitch": true,

    "verbatimModuleSyntax": true,
    "isolatedModules": true,
    "moduleDetection": "force",

    "allowImportingTsExtensions": false,
    "esModuleInterop": true,
    "skipLibCheck": true,

    "declaration": true,
    "sourceMap": true
  },
  "include": ["src/**/*.ts", "specs/**/*.ts"],
  "exclude": ["dist", "node_modules", "src/web/admin"]
}
```

`tsconfig.build.json` — the server build:

```json
{
  "extends": "./tsconfig.json",
  "compilerOptions": {
    "rootDir": "src"
  },
  "include": ["src/**/*.ts"],
  "exclude": ["src/web/admin"]
}
```

The build emits only `src/`, so `src/` is its root and the output is `dist/web/server.js` rather than `dist/src/web/server.js`. That matters because the server finds the repository root — and with it `assets/` and `dist/admin/` — by walking up from its own directory, and the walk has to be the same length whether it is running from source through tsx or from `dist` through node.

`src/web/admin/tsconfig.json` — the SPA:

```json
{
  "extends": "../../../tsconfig.json",
  "compilerOptions": {
    "lib": ["ES2023", "DOM", "DOM.Iterable"],
    "types": ["vite/client"],
    "module": "ESNext",
    "moduleResolution": "Bundler",
    "jsx": "react-jsx",
    "noEmit": true,
    "allowImportingTsExtensions": true
  },
  "include": ["**/*.ts", "**/*.tsx"],
  "exclude": []
}
```

The admin app is excluded from the root config so browser globals never reach server code and Node globals never reach the browser. `"exclude": []` is what stops that exclusion being inherited here, where it would otherwise leave the SPA's own config with nothing to compile.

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

and then `wsl --shutdown` in PowerShell, and WSL is started again. `wslinfo --networking-mode` says `mirrored` when it has taken. `localhost` in WSL is then `localhost` in Windows, the connection arrives from `127.0.0.1`, and neither Postgres nor the firewall is changed. It applies to everything run in WSL, not just this repository, and removing the file and shutting WSL down again puts it back. The `psql` that WSL has is only a wrapper until a `postgresql-client` package is installed; the specs do not use it, and use the `pg` package the application does.

### 6.1 Configuration

Settings are read once, at startup, by `src/infrastructure/config/`, which validates them and hands out a typed object. Nothing else reads the environment. Values come from environment variables, with a `.env` file — git-ignored — for development:

```
DATABASE_URL=postgres://postgres:postgres@localhost:5432/croquet_scores_development
SESSION_COOKIE_SECRET=
TOKEN_SIGNING_KEY=
TRUSTED_PROXY=
GOOGLE_CLIENT_ID=
GOOGLE_CLIENT_SECRET=
FACEBOOK_APP_ID=
FACEBOOK_APP_SECRET=
```

A database named `localhost` is connected to as `127.0.0.1` (`createPool`, `pool.feature`), and no other host is changed. Where `localhost` is looked up as `::1` before `127.0.0.1`, as it is on Windows with Docker Desktop, nothing answers on `::1`, and node waits a quarter of a second before it tries the other, on every new connection. It is left alone where the connection is encrypted, since a certificate made out to `localhost` does not match `127.0.0.1`, and it is done for the name and not for production alone, because nothing says which is which and it is the same computer either way.

Which website a request is for is not a setting. One server answers for `croquetscores.com`, `try.croquetscores.com`, `gateballscores.com` and `try.gateballscores.com`, and reads which from the host each request was addressed to (`Website.feature`, `unknownHost.feature`). That says which of the two sites is served, which the sports and formats on offer follow, whether it is a try website, which puts a banner on every page saying that anything entered may be removed at any time (`layout.feature`), and which tournaments are listed, since a tournament belongs to the website it was made on. `localhost` and `127.0.0.1` on any port are development, which keeps and reads `croquetscores.com`'s tournaments and accounts, and is Croquet Scores and not a try website; that is what `npm run dev`, `npm run dev:admin` and the `@browser` scenarios (§8.2) are reached as, none of which can be given a fixed port. Any other host is answered `421 Misdirected Request` before anything else is done, because a Gateball Scores that fell back to development would quietly offer croquet.

What the site is called follows the same way and is not a setting either: Croquet Scores on `croquetscores.com`, `try.croquetscores.com` and development, Gateball Scores on `gateballscores.com` and `try.gateballscores.com`. It is where every page a reader is served and every email sent takes the name from (`language.feature`, `emailWriter.feature`). It was `SITE_NAME`, and the address emails link to was `CANONICAL_HOST`; both went when the site began answering for more than one website, and an environment still setting them, or `WEBSITE`, is setting something nothing reads.

An email is queued with the website its request was for, and written with that website's name and address when the queue sends it, outside any request. A link is made from the website's address (`https://` and its host, `http://` for development) and never from a request's host, which is whatever its sender wrote: a link made from one could be pointed at anybody's site. An `Origin` is judged against the host the request was addressed to (§7.7), so a form on `try.croquetscores.com` cannot change anything on `croquetscores.com`.

Behind a proxy, the host the reader typed has to reach the site: the proxy forwards it as `X-Forwarded-Host`, which is believed from `TRUSTED_PROXY` and from nowhere else, and the one Kamatera server has the four domains pointing at it.

`TRUSTED_PROXY` is what forwards requests to the site, if anything: the proxies whose word for where a request came from is believed, written as addresses or ranges — `10.0.0.0/8`, `2001:db8::/32` — separated by commas. Two of the site's limits count by the address a request came from, how often one may ask for a way back in and how often signing in may fail from one, and behind a load balancer every connection comes in from the load balancer, so counting by the connection counts every reader as one and holds them all to one reader's share. The reader's own address is in `X-Forwarded-For`, which anything that can reach the site can write for itself, so it is believed from the proxies named here and from nowhere else. A value that is not addresses stops the site starting, rather than quietly meaning none, and so does a range that fixes no bits — `0.0.0.0/0` is every address there is, which is the yes this setting exists to avoid. It stays blank in development, where nothing sits in front of the site, and anything deployed behind one sets it.

`.env.example` is committed with the keys and no values. `npm run dev:setup` copies it if absent and fills the two local secrets with fresh random bytes, leaving anything already present untouched — regenerating a signing key would invalidate every token signed with it. OAuth credentials stay blank until real ones are pasted in, and the config loader fails at startup, loudly, if something it needs is missing.

### 6.2 Migrations

Numbered SQL files in `src/infrastructure/database/migrations/`, applied in filename order by a runner of ours that records each applied name in a `schema_migrations` table within the same transaction as the migration itself. A migration framework would be more machinery than this needs.

A migration arrives with whatever needs it — the first came with the Postgres event store — and what is in it is decided there rather than here: this document says how migrations are run, not what any of them contains.

The site is in production and holds real data, so `0001-initial.sql` is never rewritten: it is the schema as it was when the site first went live, and every change since is a migration of its own, numbered after it, since a database that has applied one is told it has by its name. A change that removes or renames something is put up with the site stopped (`docs/website/deploying.md` §4, "a migration the old code cannot live with"). The events are never rewritten, and what a change to one may and may not do is in `AI.md` §9.

---

## 7. What gets built, in order

Each step is finished when its `.feature` files pass. Write the feature first, have it accepted, then the steps, then the code under `/src`.

### 7.1 Domain foundations

`Uuid`, `Result`, and validation. There is no clock: nothing in the domain asks what the time is, because a rule that reads the clock cannot be put to a scenario twice and get the same answer. The time arrives as a value, on the command (§7.4). Failures are reported as codes rather than sentences: a code is contract and belongs in the `.feature` file, while the wording a person reads is the caller's business and can change without breaking anything.

### 7.2 Event sourcing in the domain

`DomainEvent`; an `AggregateRoot` that records uncommitted events and rebuilds itself by replaying a stream; and the registry mapping the name an event was stored under to the type that reads it. That registry is what keeps a five-year-old event readable, and the rules that make it work — a name is never reused, a shape only ever gains optional fields — are specified with it.

### 7.3 The mediator

In `src/application/common/`, and small:

```ts
export abstract class Command<TResult> {
  get requestedAt(): ReadOnlyDate;
  get requestedBy(): AccountId | undefined;
}

export abstract class Query<TResult> {}

export abstract class CommandHandler<
  TCommand extends Command<TResult>,
  TResult,
> {
  abstract readonly handles: RequestType<TCommand>;
  abstract handle(command: TCommand): Promise<TResult>;
}

export abstract class CommandValidator<TCommand extends Command<unknown>> {
  abstract readonly validates: RequestType<TCommand>;
  abstract validate(command: TCommand): readonly string[];
}

export abstract class QueryHandler<TQuery extends Query<TResult>, TResult> {
  abstract readonly handles: RequestType<TQuery>;
  abstract handle(query: TQuery): Promise<TResult>;
}

export abstract class QueryValidator<TQuery extends Query<unknown>> {
  abstract readonly validates: RequestType<TQuery>;
  abstract validate(query: TQuery): readonly string[];
}

export interface Behaviour {
  invoke<T>(request: Command<T> | Query<T>, next: () => Promise<T>): Promise<T>;
}

export class Mediator {
  handleCommand(handler: CommandHandler<TCommand, TResult>): void;
  handleQuery(handler: QueryHandler<TQuery, TResult>): void;
  send<TResult>(command: Command<TResult>): Promise<TResult>;
  query<TResult>(query: Query<TResult>): Promise<TResult>;
}
```

A command says when it was asked for, and who asked if anybody signed in did; it is refused where it is made if it cannot say when. A query says nothing about itself, and is a class so that it can be told from a command: asking a command as a query does not compile, as sending a query as a command does not. Every handler and validator names the request it is for, so registering one takes nothing else, and a handler naming the other side's request is refused as the wrong door. `send` and `query` each find the one handler registered for what they were given, wrap it in that side's behaviour pipeline and run it. What every command, handler and validator shares is specified in `specs/application/common/`: `command/`, `command-handler/`, `command-validator/`, `query-handler/` and `query-validator/`.

A second handler for a request is refused when it is registered. A request with **no** handler cannot be caught the same way: the mediator learns that a request exists only when something registers a handler for it, so it has no way to know about one nobody registered. That is refused when the request is sent instead. Catching it at startup would take the composition root declaring every request the web layer can send and checking each against the registrations — which is not built, and would be its own feature.

Which door a request came through is settled before anything else is asked of it, so a query handed to `send` is refused as the wrong door rather than anything else about it. A command that does not say when it was asked for never gets as far as the mediator, because every event it records is stamped with that time (§7.4) and it is refused where it is made. Behaviours wrap the handler like layers: the first registered is the outermost, the first to see a request going in and the last to see its answer, or its failure, coming out. The codes each refusal carries, and the rest of this as scenarios, are in `specs/application/common/mediator/Mediator.feature`.

There are two pipelines because the two sides need different things of them. A command runs **validation → transaction → handler**: validation rejects it before a transaction is opened, and the transaction behaviour commits the unit of work, appends the events the aggregates recorded together with the projections those events drive, and publishes only after the commit succeeds. A command may say that it runs its own transactions, and one that does is passed straight through and given none. That is for the few commands with slow work to do partway through — a request to Have I Been Pwned over the network, which takes as long as another site takes — where a transaction held open across it would hold a pooled connection doing nothing, and enough of those at once leaves the site with no connections at all. Such a handler reads what it needs, lets go of it, does the slow work with nothing held, and opens the transaction it writes in only then; it takes on for itself everything the transaction behaviour otherwise guarantees. Confirming an email address and setting a new password are the two, and each says so on its command (`RunsItsOwnTransactions`). A query runs **validation → read-only transaction → handler**: a transaction so that everything answering one query reads the database as of one moment, and read-only so that a write on the read side is refused by Postgres rather than by a rule somebody has to remember. One moment takes repeatable read rather than the read committed a transaction gets by default, because read committed takes a fresh snapshot for every statement: a query reading twice inside one of those still reads two moments, and the transaction would be buying nothing a query wants. A command keeps read committed, because repeatable read would have it fail over anything another command touched while it ran. Both pipelines are specified in `specs/infrastructure/database/`, against Postgres, because what is worth knowing about a commit is whether anything was written.

The unit of work holding the connection a request is running on, and the two behaviours that open and finish its transaction, are in `src/infrastructure/database/`. An earlier draft of this document had the unit of work among the interfaces the application names, and it does not belong there: everything that asks for a connection is an adapter, and what it gets back is a Postgres client. An interface in the application would either name a Postgres type, which is the layering broken, or hide it behind an opaque one that every adapter casts its way back out of.

Keeping both on one mediator is what lets the web layer hold a single dependency and lets a behaviour be written once. Keeping them as two methods is what stops a caller writing through the read side by accident.

### 7.4 CQRS

A **command** changes something and returns a result carrying either error codes or a small success type. A **query** changes nothing and returns a shape built for its caller. They share the mediator and nothing else: a command works through aggregates rebuilt from the event store, and a query reads a read-model table directly. Nothing answers a query by replaying events, and nothing writes to a read model except a projection.

**Which handlers may read the event store.** The commands, and the admin's queries, which have yet to be moved: a command's handler is given the aggregate repositories (`AggregateRepository`) and loads the aggregates it changes. Every public query reads a read model, through an interface the application names and the infrastructure keeps (`TournamentPages`, `CompetitionGames`, `AccountNames` and the rest). That holds for the public pages of a tournament (`Public*`, and `GamesOfTournament`, which is its own page) and for the answers made for apps (`*ForApps*`), and ESLint enforces it for those: a handler under `src/application/operations/tournaments/` so named that imports `AggregateRepository` or `EventStore` fails the build. It does not yet hold for the queries behind the admin's pages, such as `ManagersOfTournament`, which still load aggregates. The rule is on the public names because those are the queries every reader's request reaches, and one built on aggregates would rebuild a tournament from its events each time. Where a query needs something no read model keeps yet, the thing to add is the read model, with its feature, as `AccountNames` was for the name of a commentary's writer, and not the aggregate to load for it.

Every command carries `requestedAt`: the moment the request was made, decided once at the edge in the web layer and passed down. Aggregates are given it, events are stamped with it, and validators can compare against it. Nothing below the web layer reads a clock, so a scenario can set the time to whatever it needs and get the same answer every run, and a command replayed for diagnosis behaves exactly as it did the first time.

`src/application/operations/<area>/` keeps a command, its validator, its handler and its result type together, so one thing the application can be asked to do is one directory listing.

### 7.5 The event store

`EventStore` is an interface in `src/application/services/`, saying what the application wants of the place events are kept: append to a stream, and read one back. It cannot read across streams, because no command or query has any business doing so. `PostgresEventStore` in `src/infrastructure/event-store/` implements it.

What the store must do is specified in `specs/application/services/event-store/`, and both the interface and every implementation are held to those scenarios. So those scenarios run against Postgres, and need a database, because that is the store the application keeps its events in. What keeping them in Postgres adds is specified beside the store, in `specs/infrastructure/event-store/`. Nothing about either — the shape of a call, what is refused and when, or what any of it looks like in a table — is written down here, because a second description is a second thing to keep true and this one cannot go red when it stops being.

Projections are not checkpointed and do not chase the log. A projection runs **in the same transaction as the append that produced the events**, so a command either records what happened and updates every read model it touches, or does neither. That trades throughput for two things worth more here: a read model is never stale, and there is no half-applied middle state to reason about, no catch-up worker to supervise, and no checkpoint to drift.

Rebuilding a read model is therefore a deliberate act rather than a background one, and an infrastructure task rather than an application one: `npm run db:rebuild-read-models` (`scripts/rebuild-read-models.mjs`) empties every read model and replays what has been stored through all of them, in one transaction, so that a rebuild that fails leaves them as they were. It goes through `buildApplication`, which keeps the list of read models that can be rebuilt beside the list of projections, so the script cannot rebuild a different set from the one the site keeps; `readAll` is on the Postgres store and not on the `EventStore` the application hands out, so only `Application.rebuildReadModels` can ask for every event, and no route calls it. Each stream is replayed in the order it was stored, and a read model works whichever stream comes first, since the table records no order across streams. Projections stay idempotent so a rebuild can be run twice without harm. The site is stopped first, since an event appended while the rebuild is reading is missing from what it reads.

The read models of tournaments are not each a copy of the tournament. The `tournaments` and `competitions` tables are held once, by the `Tournaments` projection (`src/infrastructure/read-models/Tournaments.ts`), with what is true of a tournament whoever asks. The home page's list, the admin's and the search keep only what is theirs beside them (who has a part, when a game was added, a name folded for searching) and join to those when they are asked. So a tournament changed is one row changed, and `Tournaments` is listed before them, so that it is projected and rebuilt first. The folded names stay as columns, since a search compares them rather than folding every name there is.

### 7.6 Accounts and the three ways in

An `Account` aggregate holding an email address, an optional password credential, and external logins keyed by `(provider, subject)`. Its events: registered, password set, email address confirmed, external login linked, signed in, closed.

1. **Email address and password.** argon2id, one hash per account, never logged and never returned. A wrong password and an unknown email address report the same failure and take the same time.
2. **Google.** OIDC. Browsers go through a redirect with PKCE and `state`; mobile apps post the `id_token` their native SDK obtained. Both verify against Google's JWKS and match on the `sub` claim — never on the email address, which can change hands where a subject cannot.
3. **Facebook.** OAuth 2.0, then a Graph `/me` call for the id and, where granted, the email address. Facebook may withhold it entirely, so nothing may require an account to have one.

**The two keys an account depends on, and which can be changed.** `ACCOUNT_ENCRYPTION_KEY` encrypts each account's own key, and each of those encrypts what is personal in that account's events; changing it re-encrypts the account keys and the emails waiting with no account, and no event. `npm run db:change-site-key` (`scripts/change-site-key.mjs`) does so in one transaction, with the key the site is using in `ACCOUNT_ENCRYPTION_KEY` and the new one in `NEW_ACCOUNT_ENCRYPTION_KEY`, and afterwards the setting is changed to the new key; the site is stopped meanwhile. `ACCOUNT_EMAIL_ADDRESS_HASH_KEY` is never changed. The hash it makes of an email address is kept in the event that registered the account, and events are never rewritten, so a new key would find no account by its address, and rebuilding would not help since the rebuild reads the same events. The alternative, keeping every key the hash has been made with and finding an address by each, was not taken: it would make every lookup as many lookups as there have been keys, for a key nobody has a reason to change. If it is ever lost or leaked, the way forward is a decision to be made then, with accounts being asked for their address again, and not a script made now.

**Forgetting an account rewrites its events, the one place the log is changed.** As the event that records the forgetting is kept, in the same transaction, `AccountEventSealing` rewrites every earlier event of the account that holds a name, an email address or a Google account to hold what a forgotten account is called instead (`Forgotten Account {uuid}`, `forgotten-account-{uuid without hyphens}@example.com`, `google-account-forgotten-{uuid}`), encrypted with the account's key, which is kept and marked forgotten. What was kept of the person is then kept no longer, rather than kept out of reach of a key. A backup written before an account was forgotten still has what was kept of it (`backupCli.feature`).

What happens when a Google sign-in arrives carrying the email address of an existing password account is a security decision, not an implementation detail. It gets its own scenarios and its own acceptance.

### 7.7 Two ways of holding a session

- **Browser:** an opaque session id in an `HttpOnly`, `Secure`, `SameSite=Lax` cookie, stored hashed in a `sessions` table.
- **Mobile, through the public API once it exists:** a token request returns a signed JWT access token (short-lived, EdDSA via `jose`) and an opaque refresh token, stored hashed and **rotated on every use**. A refresh token presented twice means it leaked, so the whole family is revoked.

Both arrive at one `RequestContext` carrying the account id and its permissions. Nothing below the web layer knows which door was used.

**A change asked for by another site is refused, and no token is needed to tell.** A page elsewhere can make a reader's browser post here, and the browser sends everything it holds for this site when it does — which is what a CSRF token exists to guard against. But browsers now say where a request came from: `Sec-Fetch-Site` on every current one, and `Origin` on the ones too old for that. So every `POST`, `PUT`, `PATCH` and `DELETE` is refused with `403 Request.CrossSite` unless `Sec-Fetch-Site` is `same-origin` or `none`, or, failing that header, `Origin` names the host the request was addressed to (§6.1). A request carrying neither header is taken to be no browser at all — a mobile app, a script, another server — with no cookies of a reader's to be spent, and it is let through.

That last step is a judgement, not a proof: a browser old enough to send neither header exists (Firefox sent no `Origin` on form posts before 70, and `Sec-Fetch-Site` arrived in 90), and a proxy or an extension can strip `Origin` from a current one. A forgery from one of those is not caught. For readers on browsers of this decade that is a risk worth carrying rather than threading a token through every form, and it is recorded here so it is carried knowingly; if it ever stops being worth carrying, the place to change is the one hook.

That is one hook on the server, in front of every route, rather than a token threaded through every form and checked in every handler. It holds whether or not there is a session to hang a token on, which is why the first form that needed it — the theme choice — could have it before sessions exist. `SameSite=Lax` does not do this job: it governs whether a cookie is sent with a cross-site request, not whether the response to one may set a cookie, and a hostile page was shown setting the theme cookie through it before this was added.

### 7.8 The web tier

`src/web/server.ts` is the composition root and the only file outside `infrastructure` naming a concrete implementation. It builds the container, registers handlers with the mediator, and mounts:

- `/api/site/*`: JSON, for the admin SPA. Session cookie
- `/auth/*`: Sign-in, sign-out, OAuth redirect and callback, token and refresh
- `/assets/*`: `/assets` — css and images, hashed filenames, long cache
- `/admin`, `/admin/*`: The built SPA; every path falls back to its `index.html`, rendered
- `/*`: Server-rendered public pages

A public page is a module exporting the query it needs and a function returning HTML. It sets `ETag` and `Cache-Control` and works with JavaScript switched off. The admin SPA builds from `src/web/admin/` into `dist/admin/`; in development Vite's dev server proxies `/api` and `/auth` to Fastify.

Errors map in one place. A request refused for breaking its rules is thrown as `Request.Invalid` rather than returned, and becomes `422` carrying every rule it broke, by code — except from a form, which shows itself again with each rule beneath its field (`src/web/common/form.ts`). An unknown route becomes `404`, and anything else unhandled, the mediator's other refusals included, `500` with a correlation id written to the log and nothing else said to the caller.

The log is written where it always was, to standard output, and a copy of each line from Warn upwards is kept in Postgres for seven days (`server_log`, `src/infrastructure/logging/ServerLogStream.ts`) so that an administrator can read it at `/admin/administrator/logs` and find the line for a correlation id a reader was shown, without being on the machine. The copy is Warn and above whatever `LOG_LEVEL` lets the file hold, since a line for every request would fill the table and push out the lines that matter at seven days. The file stays the log and the copy is a convenience: a line goes to the file first, untouched, and a database that cannot be written to is said on standard error and never stops the server. Old entries are removed as new ones are kept, at most once an hour, so nothing has to run only to do it. A scenario that says where its log goes keeps no copy.

---

## 8. Cucumber

`scripts/cucumber.mjs` holds a profile for each npm script that runs scenarios. It is in `scripts/` and not in the root, where Cucumber looks for its configuration unless it is told otherwise, so every script that runs Cucumber says `--config scripts/cucumber.mjs`, and a person running it by hand, or an editor's Cucumber extension, has to as well. The paths and the loader in it are still read from the root, which is where it is run from. What they share is written once and spread into each; what tells them apart is which features they run and where they report:

- `default`, from `npm test` and `npm run test:features`: every feature. Reports under `reports/cucumber`.
- `nodb`, from `npm run test:nodb`: every feature, less `@postgres`. Reports under `reports/cucumber-nodb`.
- `db`, from `npm run test:db`: every feature, only `@postgres`. Reports under `reports/cucumber-db`.
- `browser`, from `npm run test:browser`: every feature, only `@browser`. Reports under `reports/cucumber-browser`.
- `nobrowser`, from `npm run test:nobrowser`: every feature, less `@browser`. Reports under `reports/cucumber-nobrowser`.
- `changed`, from `npm run test:changed`, and from `npm run test:browser:changed`, which adds `--tags @browser` and takes the features on the command line, for running only the browser scenarios of those a change touched: the features `scripts/test-changed.mjs` names. Reports under `reports/cucumber-changed`. Feature files under `specs/rust/` are left out of it, since cargo carries them out (`npm run test:rust`) and Cucumber for JavaScript has no steps for them.

- JavaScript rather than JSON, so the import list, the loader and the number of workers are said once. Six copies of them in JSON would be six things to keep in step, and a support folder added to five and missed in the sixth would fail one script's scenarios for a reason nowhere in the code. It also lets the reasons sit beside the settings as comments, which JSON has no room for.
- Every profile writes two reports, each named after the profile, so running one script does not overwrite what another last reported: `.html`, the whole run to be read in a browser; and `-summary.txt`, the count of scenarios and steps and the time the run took as a whole, which the progress bar prints and then scrolls away, so one run's time can be set against the next.
- A tag given on the command line is added to the profile's rather than replacing it: `npm run test:nodb -- --tags @browser` runs the scenarios that are both.
- The globs match by extension at any depth, which is what lets a `.feature` and its `.steps.ts` share a folder.
- Undefined and pending steps fail the run, so an unimplemented feature file cannot report green.
- Scenarios run six at a time, each on a worker thread of its own, because one at a time the whole suite took twenty-four minutes and six at a time it takes five. Six is the cores of the machine it is worked on; CI has two, and asks for two with `npm run test:features -- --parallel 2`, which overrides the file. Not `npm test -- --parallel 2`: `test` runs `test:features` through a second `npm run`, and what follows the `--` never reaches Cucumber, which is why CI asks of a script that runs Cucumber directly. The scenarios were already kept apart: every `@postgres` scenario has a database of its own, every worker claims a run number of its own (§8.1), and every server a scenario stands up listens on a port the operating system chose.
- tsx is applied twice over, once to each kind of thread. The npm script runs Cucumber's bin through tsx, which is what the main thread loads the steps with. A worker thread does not inherit that, so `loader` names `scripts/cucumber-loader.mjs`, which Cucumber registers in each worker before loading anything: tsx's own hooks, handed the empty options that Cucumber does not give them and without which tsx takes itself to have been started with Node's deprecated `--loader` flag and refuses to run. Steps execute as TypeScript with no build step either way.

### 8.1 Scenarios that need a database

Most scenarios reach nothing outside the process and run on a machine with no Postgres anywhere near them. Those that do are tagged `@postgres`, so `npm run test:nodb` is the fast loop while working on anything else.

Each `@postgres` scenario runs in isolation, over a database of its own: made under a name no other scenario has, copied in a `Before` hook from a template the run migrated once, used by that scenario and nothing else, and dropped in an `After` hook. Scenarios cannot share one: two of them writing the same tables would pass or fail according to the order they ran in. Anything the scenario opens on its database — a pool, an application — is closed before the database is dropped. The template is made and migrated when a worker's first `@postgres` scenario starts, and dropped when the run ends. Copying it takes a fraction of the time that running every migration into an empty database did, which was a fifth of all the time the suite spent in its steps.

Runs are kept apart the same way. A second terminal, or an editor running one scenario while the suite runs, is a second run against the same Postgres, and neither may touch what the other made. So a database's name carries the run that made it as well as the `zzz_delete_me_spec_` prefix, which sorts them after every real database in a list and says what they are to whoever finds one there, and a run holds a Postgres advisory lock on its own number for as long as it lasts. A database left behind by a run that was interrupted is dropped at the start of the next one; one whose run still holds its lock is left alone. Postgres lets go of the lock when the connection holding it closes, however the run ended, so this needs no clean shutdown, and it works whether or not the run and Postgres are on one machine, which asking the operating system about a process would not.

That harness lives in `specs/infrastructure/support/`, not `specs/support/`, because it reads the configuration and reaches infrastructure, and `specs/support/` is loaded by every spec in the repository and may not.

A database that is not running is the ordinary way for these to fail, and it is not a fault in any of this. The harness says so in those words and names `npm run db:up`, rather than letting a connection refusal surface as a stack trace through the Postgres client that reads like a bug in the harness and never mentions that a container is involved.

### 8.2 Scenarios that need a browser

Some claims cannot be checked by reading the thing that makes them. Whether a menu opens with JavaScript switched off, whether a control is on the page at one width and gone at another, whether something meant for a thumb is big enough for one — a browser answers these and nothing else does. Those scenarios are tagged `@browser`, and like `@postgres` they are the exception rather than the rule.

A `@browser` scenario gets a browser context of its own and a page in it, and **scripting is switched off** unless the scenario asks for it back. That is not caution, it is the subject: the public pages are required to work without JavaScript, and a browser that has been given none is what turns that requirement into a test rather than an intention.

What the browser talks to depends on whether the scenario keeps anything:

- A scenario tagged `@browser` alone only looks at pages. It keeps nothing and reads nothing kept, so every such scenario shares one application, started by the first of them. Sharing it is what keeps them quick.
- A scenario tagged `@browser @postgres` registers, signs in, confirms, or writes something else down, and runs in isolation. The `@postgres` hooks give it a database of its own (§8.1), and it gets an application of its own over that database, listening on a port of its own and reading a clock the scenario sets. It is closed with the database, before the drop. Two such scenarios sharing one application would share its tables, and a scenario that moves the clock would move it for whichever scenario came next.

Every application listens on whatever port is free, and never on a fixed one. A fixed port would collide with a development server, or with another scenario's application, and the first person to run two at once would find out the hard way. The browser starts once, on the first `@browser` scenario, and each scenario gets a context of its own in it, so no cookie is carried from one scenario to the next. Nothing here starts in `BeforeAll`, because Cucumber runs `BeforeAll` ahead of tag filtering, and a run that wants neither should pay for neither.

The admin a `@browser` scenario drives is the one built into `dist/admin/`, not its source, so a scenario run against a stale build tests yesterday's admin and fails, or worse passes, for reasons that are nowhere in the code. Every script that runs scenarios — `test:features`, and through it `test`, as well as `test:nodb`, `test:db`, `test:browser`, `test:nobrowser` and `test:changed` — has a `pre` script that builds the admin first, which npm runs on its own. `test:nodb` needs one as much as the others, since a `@browser` scenario that keeps nothing is not `@postgres` (`admin.feature` among them). The build takes about a second, so it is done every time rather than only when something changed: working out whether anything did would cost more to keep right than it saves. CI builds it twice, once in `npm run build` and once before the scenarios, and a second is what that costs.

The help is built the same way and for the same reason: `build:help` turns `docs/help` into `dist/help/` (a JSON file of title and HTML for each page of each language, and each language's pictures), and is run by the same `pre` scripts and by `npm run build`. It fails where a page links to a page or shows a picture that is not there. The site reads a page or a picture from `dist/help/` when it is asked for, in the reader's language and in English where that language has none. Nothing is held in memory, so a page edited while `npm run dev` runs needs only `npm run build:help` and a reload, not a restart; `tsx watch` does not watch `docs/help` and does not need to.

The help is searched from Postgres (`help_search_pages`), which holds a copy of each page's title, headings and words, with the rules of the page's language that cut them into words. The site makes it as it starts, from `dist/help`, and again only when what the build wrote differs from what the copy was made from; the fingerprint of that is kept in `help_search_state`. So a page edited while `npm run dev` runs is read at once but searched only after a restart. The pages of what's new are left out. A failure to make the copy is logged and the site carries on, with the search finding what was there before. It is off for anything that builds the application for another purpose (the scripts, the scenarios), and the site that is served turns it on.

The pictures are made by `npm run help:screenshots -- <language folder>…`, which is run by hand and not by any of the scripts above. It makes a database of its own beside the development one, runs the site over it in the same process, and walks the guide in a browser: creating the example tournaments through the admin's own forms and dialogs, and photographing each screen as the guide describes it, in the language asked for. It needs Postgres up (`npm run db:up`) and a font for each script it draws: Arabic and Greek draw as empty boxes without `fonts-noto-core`. Each language's pictures sit in `docs/help/<language>/…/images/`, beside the pages that show them.

Those builds of the admin are `build:admin:alongside`, which writes the new build beside the old one rather than emptying `dist/admin/` first, as `build:admin` does. Two runs at once are expected, which is why every application listens on a port of its own, and a run starting while another is under way would otherwise delete the admin that the first one's applications are serving. It does no harm to them: an application reads the page once, when it starts, and lists the assets there are then, and an asset's name changes with its content, so the new build only adds files beside the ones already being served. What it costs is that old assets pile up in `dist/admin/` until the next `npm run build`, which empties it, and is what anything deployed is built with.

The `@postgres` hooks have to run before the `@browser` ones, because a scenario's application is built over a database that must already exist. Cucumber runs hooks in the order they were defined, so the browser harness imports the database harness before it defines its own.

That harness lives in `specs/web-units/support/`, for the same reason the database one lives in `specs/infrastructure/support/`: it reaches into the layer it describes, and `specs/support/` may not. It is the harness of the in-process specs. The specs of the website by its address alone have a harness of their own, which names nothing of the site's code (§8.3).

The `tests` job in CI runs the `@browser` scenarios with the rest, every shard installing Chromium, and runs `test:features`. `browser.yml` runs every one of them again on request and on no schedule, in one job, on whichever branch is chosen. Both install Chromium and only Chromium: a second engine is a second download on every run, and wants a reason.

The `@browser` scenarios are about two fifths of the scenarios and about five sixths of the runner time: all of them took about an hour and a half of it, against a quarter of an hour for the rest. A pull request pays that, spread over eight shards, so that a change under `src/web/` with no feature file beside it is seen by its own pull request and not found a night later. What a pull request cannot see is two pull requests that each passed alone and do not together, and a scenario that fails only now and then. A nightly run of `main` used to catch those, and was stopped; `browser.yml` is how to look at `main` when it is wanted.

The Rust port's browser scenarios drive Chromium with [playwright-rs](https://github.com/padamson/playwright-rust) (`playwright-rs` 0.21, a dev-dependency of `rust/crates/web`, with its default features off and `ring` on, since the default brings OpenSSL by way of native-tls). It runs Playwright's own driver, so a step of the TypeScript specs converts almost line for line, with the same locators and the same waiting; the support the browser features share is `specs/rust/web-units/support/browser.rs`, and a site the browser opens is served on a socket of its own there, on a port the machine chooses. What it costs: it is before 1.0 and a community project rather than Playwright's own, and it brings Playwright's Node driver and a browser of its own. Its build script fetches the driver, Node and `playwright-core`, into `~/.cache/playwright-rust/<version>/`, and its version rides `Cargo.lock`: 0.21.1 wants driver 1.65.1, which wants Chromium revision 1255, and nothing else pairs. The support refuses to launch a browser unless the driver it finds says it is the version the crate was built for, since behind it in the order the crate looks in is any Playwright installed globally by npm, which would drive a browser of another revision.

The browser itself is installed by hand, once, with the driver's own command, into `~/.cache/ms-playwright`: `~/.cache/playwright-rust/1.65.1/playwright-1.65.1-linux-node26.13.1/node ~/.cache/playwright-rust/1.65.1/playwright-1.65.1-linux-node26.13.1/package/cli.js install chromium`. Where `PLAYWRIGHT_BROWSERS_PATH` is set, as it is in a container that has a browser of its own for another Playwright, it is unset for the install and for the run, or the scenarios look for revision 1255 beside one that is not it. Behind a proxy that signs TLS again, the build script's own download fails, since it trusts only the certificates it bundles: the cache is then filled by hand from `registry.npmjs.org` and `nodejs.org`, checking `playwright-core`'s digest against npm's and Node's against its `SHASUMS256.txt`, and the install is given the proxy's certificates with `NODE_EXTRA_CA_CERTS`. The Rust workflow's `specs` job installs Chromium with the driver's `cli.js` as above, after a build has fetched the driver, and caches `~/.cache/playwright-rust` and `~/.cache/ms-playwright` between runs, keyed on `Cargo.lock`. Had another crate been chosen, such as one speaking to Chromium directly over its DevTools protocol, only the browser steps of the web crate would change: the specs, the site and what it serves would not.

### 8.3 Specs of the website alone

`specs/web/` holds the scenarios that are about the website as a reader meets it, and nothing else. They import nothing of the repository. The site is **started as a process of its own** (`tsx src/web/server.ts`, on a port that is free and never 3000) over **a database of its own**, and a scenario knows it only by its address: a browser, or a plain request. What is started is a command, and what it is told is settings, as whoever deploys it would tell it.

Which command is a setting too, so that the Rust port is held to the same scenarios: `WEB_SPECS_SITE_COMMAND` starts the site and `WEB_SPECS_MIGRATE_COMMAND` makes its database's tables, each a program and its arguments separated by spaces, a program named by a path being found from the root of the repository. Told nothing, they are the TypeScript site's. The Rust site's are its two programs, built by `cargo build --bins` in `rust/`:

```bash
WEB_SPECS_SITE_COMMAND=rust/target/debug/croquetscores-site \
WEB_SPECS_MIGRATE_COMMAND=rust/target/debug/croquetscores-migrate \
npm run test:changed -- specs/web/common/security-headers/securityHeaders.feature
```

The Rust site is held to every feature of `specs/web`, as the TypeScript site is, so that it can take the TypeScript site's place. The Rust workflow runs them all on every pull request that it runs on, `@browser` scenarios included (§13).

Starting a site takes longer than most scenarios do, so each Cucumber worker starts one site and one database, on its first scenario, and each scenario begins by telling the site to forget what the last one left. The database is named `zzz_delete_me_spec_w…`, made from a template that was migrated once, and dropped with the site when the worker ends (`specs/web/support/site.ts`).

What a scenario needs that no page lets it do is done through the site's **test control** (`src/web/testControl.ts`, `testControlReaders.ts`, `testControlTournaments.ts`; specified in `specs/web-units/common/test-control/testControl.feature`): setting the clock, forgetting what was kept, making and forgetting an account, handing back a session to be held as the cookie, and adding what a tournament is made of through the commands the site's own pages send (tournaments, blocks, knockouts, Swiss draws, players, teams, tests, entries, scores, manager notes, commentaries and comments, with moving, withdrawing and archiving them). A scenario names a thing by what it called it and the control answers with its id, which `specs/web/support` keeps. What a scenario sets up is stamped at the moment it last had the clock read, or a usual one, so that what a page says of how long ago it was does not depend on how long the scenario took; an account and its links are stamped by the machine's clock, so that a clock set into the past does not make them stale. For the account pages it also tells what email is queued for an address (and what filled it in), what an account is called and whether it is confirmed, how many accounts, sessions and failed sign ins there are, whose session a cookie is, sends a way back in or the asking to forget, brings an account over from the old site, gives and takes away a role, and says how many emails, askings and failed sign ins were written before. Never Google: reCAPTCHA judges as the scenario says and keeps the tokens it was asked about, and reCAPTCHA and Have I Been Pwned can each be taken down and brought back. The harness reads the site's log as it is written. The site is given the control by one setting, `TEST_CONTROL_TOKEN`, and guarded twice, each guard enough alone:

- The site **refuses to start** with a token unless its database is named as the specs name theirs, which no real database is. A token left in a real site's settings stops it starting instead of opening it.
- Every call carries the token in `x-test-control`, or is answered exactly as a page that is not there would be, so that nobody without the token learns the routes exist.

A site that has the control also has what a spec run must not do without it: it never asks Have I Been Pwned, and it offers the test locale (`en-XA`, English with every phrase marked, made from the English catalogue by `src/web/testLocale.ts`), which nobody else is offered. The control grows as the scenarios need it: a thing a scenario cannot do through a page is added to it, with a scenario in `specs/web-units/common/test-control/`, and never done by reaching into the site's code.

The words a reader sees are written in the features and steps **literally**, in English. They are not read from the site's catalogues, so that a changed wording fails the scenarios that say it, which is what they are for.

Cucumber is run in two families, because the two kinds of spec define steps in the same words and cannot be loaded together. `scripts/cucumber.mjs` defines each profile twice, `x` for the in-process specs and `webX` for `specs/web`, and `scripts/run-cucumber.mjs` runs them in turn and exits with the worse status. Every `test:*` script goes through it, and so does `test:changed`, which sends each feature to the family it is in. A third kind belongs to neither family: the Rust port's features under `specs/rust/`, which cargo carries out with Cucumber for Rust (`npm run test:rust`). Both scripts leave them out and say so, and a run that was asked for nothing else fails with that said, since a run that left out everything it was given has run nothing (`specs/infrastructure/scripts/`).

A feature moves into `specs/web/` when its steps can be written against the website alone. What cannot is a statement about how the site is built (a function of `src/web`, a pipeline put together by hand, an example route mounted for the purpose), and stays in `specs/web-units/`. Features that were written before the split are moved a slice at a time: `git mv` the feature, rewrite its steps against `specs/web/support/` (adding to the test control what they need), and run it with `npm run test:changed -- specs/web/…`.

What is left in `specs/web-units/` is left for one of these reasons, which is also where the next slice of work is:

- **It is a statement about how the site is built**, not what it does: the languages' catalogues, security headers, trusted proxies, request stamping, the email writer and the queue's sending, the form and dialog examples, canonical links read by function, the help library's search, rebuilding read models.
- **It needs what a scenario cannot give a running site**: a help library handed to it (the help pages, the help landing page, what's new, the home screen link), its database made to fail (`database-unavailable`), or tens of thousands of tournaments (the sitemap's paging). A scenario that needs a site told settings of its own, such as no proxy believed, search engines welcome, the emergency contacts, the administrator or the version, starts a second site over the same database with them in its environment (`siteTold`, `specs/web/support/site.ts`), as a deployment is told them; settings told one after another are told together. The version and the countries the world rankings list are settable only on a site that has the test control.
- **It stands in for something outside the site**: the world rankings' lists and Google are stood in for by servers of the run's own (`specs/web/support/fakeWorldRankings.ts`, `googleStandIn.ts`), which the site is told where to find as a deployment is told where the real ones are (`WORLD_RANKING_AC_ADDRESS`, `WORLD_RANKING_GC_ADDRESS`, `WORLD_RANKING_WAIT_MILLISECONDS`; and, for a site that has the test control only, `TEST_GOOGLE_ADDRESS`). A feature that needs Google says the site has been given its credentials.
- **Its steps read the site's state as the application holds it** and not as a page shows it. What the admin's tournament pages (`admin/{year}/...`), list and new tournament page read of what was kept, they read from the test control as plain data: what a tournament holds (`GET /__test/tournaments/kept`), what a competition holds, its players with their carry forward and its games (`GET /__test/competitions/kept`), and the notes (`GET /__test/tournaments/notes/kept`), through `specs/web/support/kept.ts`. What the admin's other pages set up is done through the control too: database access (a switch the site keeps outside its database, left on again after every scenario, and served by the site whatever its state so that a scenario can do so), log entries, the build the site names, the countries the world rankings list. Some steps those features shared with the in-process specs are kept in `specs/web-units/admin/` for the features there that still use them.

Every route the site registers is asked by some scenario of `specs/web`, and a pull request that adds one nobody asks fails for it. Each worker keeps what its sites were asked, read from the site's log, in `reports/route-hits/` (`specs/web/support/routeHits.ts`); `npm run test:routes` builds the site, asks Fastify for its routes as each is registered, matches every request to the route the router would have chosen, and names the routes no request reached. CI runs it after every shard has passed, over what all eight kept. A route asked is not a route asserted, which is for the feature to say; what this finds is the route no scenario reached. A route knowingly left unasked is written in `scripts/routes-not-asked.txt` with its reason, and is reported once it is asked after all. A run of some of the features reaches some of the routes, so locally the check is only meaningful after the whole of `specs/web`, and the folder is emptied first (`reports/route-hits`) so that an earlier run is not counted.

The Rust site's check is `croquetscores-check-routes` (`route_check.feature`), run by the Rust workflow's routes job after every shard of both runs of the site's scenarios, `specs/rust/web` and `specs/web` against the Rust site, has passed, over what all sixteen kept (`specs/rust/web/support/route_hits.rs` keeps the first's). It asks the site program for its routes (`croquetscores-site --list-routes`), which reads them from axum's router as it is written out for debugging, since axum has no other way to be asked; a version of axum that writes it otherwise makes the site list none, which the feature's own scenarios fail on. Locally, after a whole run of both: `rust/target/debug/croquetscores-check-routes`.

### 8.4 Gherkin conventions

- A `.feature` file describes behaviour. Method names, signatures and encodings belong in the step definitions and in the `/src` types, where a reviewer sees them.
- Steps are written to be reused: one value to a step, and a set asserted by naming each member.
- Land a large feature one `Rule:` block at a time, so review stays tractable.
- Shared state between steps is declared on the World in `specs/support/`.

---

## 9. Lint, format, and enforcing the layers

`eslint.config.js`:

```js
import js from "@eslint/js";
import tseslint from "typescript-eslint";

/**
 * @param {string} message
 * @param {...string} groups
 * @returns {import("eslint").Linter.RulesRecord}
 */
const forbid = (message, ...groups) => ({
  "no-restricted-imports": [
    "error",
    { patterns: groups.map((group) => ({ group: [group], message })) },
  ],
});

export default tseslint.config(
  { ignores: ["dist", "reports", "node_modules", "assets"] },
  js.configs.recommended,
  ...tseslint.configs.recommendedTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ["*.js", "*.ts", "*.mjs", "scripts/*.mjs"],
        },
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },
  // Configuration and tooling are plain JavaScript with no project of their
  // own, so there are no types to check them against.
  {
    files: ["**/*.js", "**/*.mjs"],
    ...tseslint.configs.disableTypeChecked,
    languageOptions: {
      // Named rather than pulled from a globals package: this is the whole list
      // these files use, and a short list that is true beats a long one.
      globals: { console: "readonly", process: "readonly" },
    },
  },
  // The admin SPA has its own tsconfig, which the project service finds.
  {
    files: ["src/web/admin/**/*.tsx", "src/web/admin/**/*.ts"],
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },
  {
    files: ["src/domain/**/*.ts", "specs/domain/**/*.ts"],
    rules: forbid(
      "domain does not know that application, infrastructure or web exist.",
      "**/application/**",
      "**/infrastructure/**",
      "**/web/**",
    ),
  },
  // What every aggregate shares names no aggregate, or it stops being shared.
  // The one exception is who did it: every event says which account caused it,
  // so the account's id is named here by everything. It is excepted by name so
  // that a second such import fails the build rather than following the first.
  // A later block replaces an earlier one's rule outright, so the domain's own
  // restrictions are said again.
  {
    files: ["src/domain/common/**/*.ts"],
    rules: {
      "no-restricted-imports": [
        "error",
        {
          patterns: [
            ...["**/application/**", "**/infrastructure/**", "**/web/**"].map(
              (group) => ({
                group: [group],
                message:
                  "domain does not know that application, infrastructure or web exist.",
              }),
            ),
            {
              // A regex rather than a group: a group is read as gitignore
              // would read it, and a file cannot be let back in from under a
              // directory that has been shut out.
              regex: "/aggregates/(?!accounts/AccountId\\.js$)",
              message:
                "domain/common is shared by every aggregate and names none of them, except the id of the account that caused an event.",
            },
          ],
        },
      ],
    },
  },
  {
    files: [
      "src/application/**/*.ts",
      "specs/application/**/*.ts",
      "specs/support/**/*.ts",
    ],
    rules: forbid(
      "application names the interface; infrastructure implements it.",
      "**/infrastructure/**",
      "**/web/**",
    ),
  },
  {
    files: ["src/web/**/*.ts", "src/web/**/*.tsx"],
    ignores: ["src/web/server.ts"],
    rules: forbid(
      "only the composition root, src/web/server.ts, may name infrastructure.",
      "**/infrastructure/**",
    ),
  },
);
```

The one exception written into the layer rules is `src/domain/common/`, which is shared by every aggregate and so names none of them — except the id of the account that caused an event, which every event carries. That is excepted by name, so a second import of an aggregate fails the build rather than following the first through a door left open. It takes a regex rather than a group, because a group is read the way `.gitignore` reads one and will not let a file back in from under a directory that has been shut out.

Three things beyond the layer rules earn their place. `disableTypeChecked` covers the plain JavaScript — this file and the scripts — because there is no `tsconfig.json` that includes them and so no types to check them against; the handful of Node globals they use are named there rather than pulled in from a `globals` package, on the grounds that a short list that is true beats a long one. `scripts/*.mjs` joins `allowDefaultProject`, whose patterns match only at the root. And the admin SPA gets a block naming its own `tsconfig.json`, since the root one excludes it.

`.prettierrc.json`:

```json
{ "semi": true, "singleQuote": false, "trailingComma": "all" }
```

---

## 10. npm scripts

```bash
npm pkg set scripts.build="tsc -p tsconfig.build.json && npm run build:admin && npm run build:help"
npm pkg set scripts.build:help="tsx scripts/build-help.mjs"
npm pkg set scripts.build:admin="vite build"
npm pkg set scripts.build:admin:alongside="vite build --emptyOutDir=false"
npm pkg set scripts.dev="tsx watch src/web/server.ts"
npm pkg set scripts.dev:admin="vite"
npm pkg set scripts.dev:rust="node --env-file=.env scripts/dev-rust.mjs"
npm pkg set scripts.dev:setup="node scripts/dev-setup.mjs"
npm pkg set scripts.typecheck="tsc --noEmit && tsc --noEmit -p src/web/admin"
npm pkg set scripts.lint="eslint ."
npm pkg set scripts.format="prettier --write ."
npm pkg set scripts.test="npm run test:features"
npm pkg set scripts.test:features="node scripts/run-cucumber.mjs default"
npm pkg set scripts.test:nodb="node scripts/run-cucumber.mjs nodb"
npm pkg set scripts.test:db="node scripts/run-cucumber.mjs db"
npm pkg set scripts.test:browser="node scripts/run-cucumber.mjs browser"
npm pkg set scripts.test:nobrowser="node scripts/run-cucumber.mjs nobrowser"
npm pkg set scripts.db:up="docker compose up -d --wait && npm run dev:setup"
npm pkg set scripts.db:down="docker compose down -v"
npm pkg set scripts.db:migrate="tsx src/infrastructure/database/migrate-cli.ts"
npm pkg set scripts.db:drop-tables="tsx src/infrastructure/database/drop-tables-cli.ts"
npm pkg set scripts.predev="npm run build:admin:alongside && npm run build:help"
npm pkg set scripts.predev:rust="npm run build:help && npm run build:version"
npm pkg set scripts.pretest:features="npm run build:admin:alongside && npm run build:help"
npm pkg set scripts.pretest:nodb="npm run build:admin:alongside && npm run build:help"
npm pkg set scripts.pretest:db="npm run build:admin:alongside && npm run build:help"
npm pkg set scripts.pretest:browser="npm run build:admin:alongside && npm run build:help"
npm pkg set scripts.pretest:nobrowser="npm run build:admin:alongside && npm run build:help"
npm pkg set scripts.pretest:changed="npm run build:admin:alongside && npm run build:help"
npm pkg set scripts.pretest:browser:changed="npm run build:admin:alongside && npm run build:help"
```

Working on one feature:

```bash
npm run test:features -- specs/domain/aggregates/accounts/account/confirm/confirm.feature
npm run test:features -- --tags "@wip"
npm run test:nodb
```

---

## 11. README and LICENSE

### README.md

Written for whoever arrives at the repository knowing nothing: what this is, how to get it running, and where to look next. It is not this document. `SETUP.md` says how the repository was built and why; the README says how to use it, and links here for the rest.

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

# Review output, written here to be read and acted on rather than kept.
code-review.md
```

`.gitattributes`, so `.feature` files keep LF endings on Windows:

```
* text=auto eol=lf
```

---

## 13. CI

`.github/workflows/cla.yml` is one of the other workflows that run on a pull request, and it is not CI. It asks the author of a pull request to sign the agreement in `CLA.md`, records who has in a file on a branch of its own (`cla-signatures`), and sets a `CLA` status. It is written here, in `.github/scripts/cla.mjs`, with GitHub's own `actions/github-script` and no other action, because the usual one for this (the CLA Assistant's) was archived by its owner and runs on a Node that GitHub is retiring, and a workflow that may write to any pull request is not one to leave on code nobody keeps. It runs on `pull_request_target`, which gives it the rights to comment on a pull request from a fork, so it never checks out the pull request's code: what a pull request contributes is read as data through the API. Making the `CLA` status required before a merge is a setting on `main`'s branch rule, not something the workflow can do.

GitHub blocks `pull_request_target` in a public repository unless an Actions policy allows it, and a blocked run ends in `startup_failure` with no jobs, saying only that the workflow file is likely at fault. The policy that allows it here is a setting and not a file (Settings, Actions, Policies): `Allow pull_request_target for the CLA check`, which targets `.github/workflows/cla.yml` alone and allows it `pull_request_target` and `issue_comment`. An event added to that workflow's triggers has to be added to the policy, and so does the new path if the file is renamed.

Which of the two sites a pull request is checked against is one word in `.github/ci-target`, `rust` or `typescript`, read by `.github/scripts/ci-target.sh` at the start of both workflows below, and changed in the pull request that is to be checked the other way. While it says `rust`, the Rust workflow runs on every pull request and every job of CI is skipped. While it says `typescript`, CI runs on every pull request as described next, and the Rust workflow only on one that changes what the Rust port is made of. A job skipped by a condition reports as passed, so a pull request is not held up by the one that was not asked for. Deploying and the browser scenarios are started by hand and are not affected.

`.github/workflows/ci.yml` runs on every pull request and on nothing else, since `main` is only reached by squash-merging a pull request whose run passed on its own branch. It is a `target` job that reads the file above, and then three jobs that run only where it says `typescript`, and the file itself is where what each does is said, with why beside it:

- `build` installs, lints, typechecks and builds.
- `tests` waits on it, and runs every scenario, the `@browser` ones included (`npm run test:features`), in eight shards side by side, each on a runner of its own with a Postgres of its own and Chromium, an eighth of the suite each with Cucumber's `--shard`, two workers to a runner. A shard that fails does not stop the others.

`.github/workflows/rust.yml` is the third. It is a `target` job, as CI's is, and then these, the first three side by side:

- `check` runs `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`.
- `specs` runs every feature under `specs/rust/`, as `npm run test:rust` does, in eight shards side by side. Each shard takes every eighth of the workspace's test targets in the order of their names, as `cargo metadata` lists them, and builds and runs only those, since building them is most of the time, and a feature added to a crate's `Cargo.toml` is taken up without the workflow being told. Each shard installs Chromium with playwright-rs's driver (§8.2) and brings up a Postgres of its own. A shard that fails does not stop the others.
- `site-build` builds the Rust site and its migrations as programs (`cargo build --locked --bins`), once, and hands them on as an artifact.
- `site` waits on it, and runs every feature of `specs/web` against the Rust site, `@browser` scenarios included, in eight shards side by side, each with a Postgres of its own and Chromium, and the admin and the help built, since the Rust site serves them and does not build them. A shard that fails does not stop the others. Nor is the Rust code analysed by CodeQL: it was taken out of GitHub's default setup for the repository, which analyses only the TypeScript and the workflows, weekly and on every pull request, until the port is done. It runs on every pull request while the target is `rust`, and while it is `typescript` on one that changes `rust/`, the workflow itself or `.github/scripts/ci-target.sh`, so that a change to the port does not wait on the eight shards. It is not one of the checks a pull request must pass; since it is skipped by a condition on its job and not by a filter on its trigger it could be made one.

`.github/workflows/delete-closed-pr-caches.yml` runs when a pull request is closed, merged or not, and on request. It deletes the caches of every closed pull request, which no other run can read.

Nothing is kept of a run but what GitHub shows of it: a failing scenario is read off the log of the shard it failed in, and run again locally.

CI brings up the same `compose.yaml` a developer does, rather than declaring a `services:` block. A second description of the database is a second thing to keep in step.

---

## 14. Done when

```bash
npm run lint        # clean, layer rules included
npm run typecheck   # clean, both server and SPA
npm run build       # dist/ and dist/admin/ both produced
npm run db:up
npm test            # every scenario under /specs passes
npm run db:down
```

and, by inspection:

- `README.md` and `LICENSE` are present, and the README's commands are the ones that actually work.
- `/tests` does not exist and nothing invites anyone to create it.
- Nothing under `src/domain/` imports from outside `src/domain/`.
- `src/web/server.ts` is the only file outside `src/infrastructure/` naming a concrete implementation.
- The public side renders with JavaScript switched off, `/admin` loads the SPA on a deep link, and `/api/site` answers a bearer token.
- A fresh clone reaches green with `npm ci`, `npm run db:up`, `npm test` — and nothing else, and nobody had to be asked anything.
