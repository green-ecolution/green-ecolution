# Contributing to Green Ecolution

Thank you for your interest in contributing to Green Ecolution! This document provides guidelines and information on how to contribute.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Making Changes](#making-changes)
- [Commit Guidelines](#commit-guidelines)
- [Pull Request Process](#pull-request-process)
- [Issue Guidelines](#issue-guidelines)
- [Coding Standards](#coding-standards)
- [Writing a Plugin](#writing-a-plugin)
- [License](#license)

## Code of Conduct

Be respectful and constructive in all interactions. We welcome contributors of all backgrounds and experience levels.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/green-ecolution.git`
3. Add upstream remote: `git remote add upstream https://github.com/green-ecolution/green-ecolution.git`

## Development Setup

### Requirements

- Rust toolchain (rustup, includes cargo)
- Node.js + pnpm (`corepack enable`)
- Docker + Docker Compose
- `just` — command runner (`cargo install just`)
- `wasm-pack` (`cargo install wasm-pack`) — builds the domain WASM bindings, required by `just build`
- `bacon` (`cargo install bacon`) — live reload, required by `just run-dev`
- `sqlx-cli` (`cargo install sqlx-cli --no-default-features --features rustls,postgres`) for migrations and offline-cache regeneration
- JDK 21 + Apache Maven — required to build the Keycloak login theme (`just build-keycloak-theme`)

### Installation

```bash
just setup       # cargo fetch + pnpm install + build frontend workspace packages + domain WASM
just infra-up    # Start infrastructure (Postgres, Keycloak, Valhalla, etc.)
just run-dev     # Backend + frontend dev via Traefik (bacon live reload)
```

Frontend dev server only (backend must run separately):

```bash
just frontend-dev    # alias: fe-dev
```

For a reproducible environment, use `nix develop`.

The local database runs PostgreSQL 18 (PostGIS 3.6) in the volume `db_data_18`. A setup
from before the switch kept its data in the PostgreSQL 17 volume `db_data`, which
PostgreSQL 18 cannot open; `just infra-up` therefore starts with an empty database. Run
`just seed-up` to fill it, or restore a dump taken with the old image. Once nothing in it
is needed any more, remove the old volume with `docker volume rm green-ecolution_db_data`.

### Common Commands

| Command                            | Description                                                                                                                         |
| ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `just test`                        | Run all tests (Rust workspace + frontend)                                                                                           |
| `just test-core`                   | Run the core tests (Rust `domain`, `server`, `testkit`; frontend with `GE_MODULES=`) and build the core frontend without any module |
| `just test-clean`                  | Remove testcontainer leftovers (only a hard kill of the test runner can leave any behind)                                           |
| `just lint`                        | Lint Rust workspace + frontend                                                                                                      |
| `just generate`                    | Run code generation                                                                                                                 |
| `just migrate-up`                  | Apply database migrations                                                                                                           |
| `just migrate-new <name> [module]` | Create a new migration in `backend/migrations`, or in `backend/crates/modules/<module>/migrations` when a module key is given       |
| `just generate-sqlx`               | Refresh sqlx offline query cache (after changing any `query!` / `query_as!`)                                                        |
| `just build-keycloak-theme`        | Build the Keycloak login theme (jar + exploded theme dir under `frontend/keycloak-theme/dist_keycloak/theme/`)                      |
| `just keycloak-theme-dev`          | Run the theme's Vite dev server against a mocked Keycloak context                                                                   |
| `just bench`                       | Run the micro-benchmarks of `domain` and `irrigation-domain` (Criterion)                                                            |
| `just bench-check`                 | Execute every benchmark once without measuring; this is what CI runs                                                                |

### geco (optional developer console)

`geco` starts the local stack as one dependency graph (compose services plus the backend via
bacon and the Vite dev server), merges their logs and shows them in a terminal UI. `just`
stays the documented default; geco is a convenience on top of it and reads its recipes and
variables from the justfile.

Inside `nix develop`, `geco` is already on the `PATH`. It is a small wrapper that builds geco
from the working tree on first use and again after every change, so it always matches the
checked-out branch; the build lands in `backend/target/geco`. `nix run .#geco` runs a geco
built from the flake without entering the shell. Without Nix, install it with cargo:

```bash
cargo install --path backend/crates/devcli --locked   # installs the `geco` binary
geco                      # TUI; starts the default profile if nothing runs yet
geco up [--detach]        # start without the TUI (foreground log stream, or in the background)
geco status [--json]      # unit states; exit code 1 while a unit is not ready
geco logs backend -f      # follow one or more units; -F 'level>=warn "jwks"' filters
geco trace <request-id>   # one request's log lines, indented by span (a unique prefix is enough)
geco doctor [--fix]       # known setup pitfalls with their fix; --deep adds the slow checks
geco profile [NAME]       # list the profiles, or switch the running stack to NAME
geco restart backend      # --cascade also restarts dependent units
geco run migrate-up       # run a just recipe as a task of the running stack (plain `just` without one)
geco completions zsh      # completion script; e.g. `source <(geco completions zsh)` in ~/.zshrc
geco down                 # stop everything geco started
```

In the TUI, `?` lists the keys of the current view in a box that closes with `?` or `Esc`.
`:` or `Ctrl-K` opens a command palette that searches every action: starting,
stopping and restarting units, switching profiles, running recipes, applying doctor fixes and
setting the log filter. Recipes with parameters ask for them in the status line. Recipes listed
under `[tasks] destructive` in `geco.toml` ask for confirmation first, and `geco run` does the
same unless `--yes` is given. That flag belongs to geco and goes before the recipe. The
recipe's own flags follow its arguments, for example
`geco run --yes import-staging staging.sql --yes`; directly after the recipe name, geco would
still read `--yes` as its own. Tasks run without stdin, so a recipe that prompts needs its own
flag to skip the question. A running recipe shows up as a temporary unit and disappears once it
succeeded.

While a local unit compiles Rust code, for example bacon after a file change or the `migrate`
build in `migrations`, the TUI shows a build panel above the status line. It lists cargo's
progress per unit with the crates done out of the total, the crates compiling right now and the
elapsed time, and keeps a finished or failed build there for five seconds. For this geco sets
`CARGO_TERM_PROGRESS_WHEN=always` and `CARGO_TERM_PROGRESS_WIDTH=200` for every local unit,
since cargo draws no progress bar into a pipe otherwise; a unit that sets either variable in
its `env` keeps its own value.

In a terminal, `geco up --detach` shows the start-up live and returns once all units are ready.
It exits with 1 when the start-up settled with failures; the supervisor keeps running in that
case, so `geco logs` and `geco restart` still work. Ctrl-C only stops watching and leaves the
start running in the background. Without a terminal, or with `NO_COLOR` set, it returns as soon
as the supervisor answers.

Units and profiles (`minimal`, `full`, `prod-like`) are defined in `geco.toml` at the
repository root; a profile can extend another and override local units. Switching profiles at
runtime restarts the units whose definition or dependencies changed, together with the units
that depend on them, and also starts units that were stopped or failed; everything else keeps
running. In the TUI, `p` switches the profile.
Runtime state lives in `.geco/` and is git-ignored. geco needs Linux or macOS.

The filter language combines terms with AND: `level>=warn`, `level:warn,error`,
`unit:backend,db`, `target:sqlx` (prefix), `req:<id prefix>`, `since:5m` and quoted or bare
text, matched case-insensitively against the message. In the TUI, `/` opens the same filter
and `t` lists the backend's requests next to the selected request's trace.

`geco doctor` checks for known local-setup pitfalls: a dev database behind the
migrations, a stale `migrate` binary, an outdated `.sqlx` cache, workspace packages built from
an old `dist`, a missing or stale `domain-wasm/pkg`, testcontainer leftovers, the missing
Keycloak theme or Valhalla tiles, missing tools and occupied ports. In the TUI, `d` lists the
findings and `f` runs a fix after asking. `r` checks again and `R` adds the slow checks; while a
check or fix runs, the doctor title and the status line show it with a spinner and the elapsed
time, and the status line reports the result once it is done.

### Benchmarks

There are two separate tools, because the two questions they answer need
different instruments.

`just bench` runs Criterion micro-benchmarks over the pure, database-free
domain functions in `backend/crates/domain/benches/` (authorization, settings
resolution) and `backend/crates/modules/irrigation/domain/benches/` (cluster
recalculation, watering status), parametrized over growing input sizes. They are
fast and deterministic, and `just bench-check` executes each of them once without
measuring, which is what backend PRs run to make sure they still compile.

The large-data harness is a separate binary, `benchdb` in the `irrigation-tools`
crate (`backend/crates/modules/irrigation/tools/`; it fills core and irrigation
tables together and migrates through `server::migrations`), which seeds a dedicated
Postgres database in steps and measures the real repository implementations
against it. It never runs automatically and it never runs against your
development database: the recipes require `BENCH_DATABASE_URL` and refuse to
start without it.

```bash
export BENCH_DATABASE_URL=postgres://postgres:postgres@localhost:5432/bench
just bench-db-seed s 90       # seed 10k trees with 90 days of sensor history
just bench-db-run             # measure once against what is there
just bench-db-campaign        # grow through every scale and measure after each
```

A campaign writes `results.csv`, the captured query plans and an
`environment.json` into `backend/target/bench/`. The CSV carries one row per
path and scale, so the growth from one scale to the next is read off it
directly.

Two things to plan for: the sensor time series dominates the data volume, so
the full default of 730 days at the largest scale is a multi-hour, multi-GB job
(pass a smaller `--history-days` for a routine run), and the absolute timings
come from your local Postgres and do not transfer to production hardware. What
transfers is the shape of the curve.

### Keycloak Login Theme

`just setup` builds the theme automatically, and `just infra-up` prints a warning if the built
theme directory is missing, but it is still worth knowing what can go wrong:

- The theme build needs a JDK and Apache Maven. `keycloakify build` packages the theme jar by
  shelling out to `mvn clean install`; without `mvn` on the `PATH` it aborts before writing
  anything. `nix develop` provides both; otherwise install a JDK and Maven from your
  distribution.
- If the theme was never built (or the build failed), `compose.yaml` mounts an empty directory
  into Keycloak's theme path, and Keycloak falls back to its default login page. This looks like
  nothing is wrong, so run `just build-keycloak-theme` and refresh the page if a local login
  doesn't look branded.

### User Handbook

The application's user documentation lives in `frontend/handbook/`. Chapters are Markdown
files with YAML frontmatter, one per file, under `frontend/handbook/content/de/`; a single
generator turns them into both the in-app help under `/help` and a PDF, so a chapter never
has to be written twice for the two outputs.

A change a user would notice belongs in the handbook in the same pull request: a new feature,
a renamed label, a changed workflow, a status that no longer exists. The `routes` list in a
chapter's frontmatter links the context-help button in the application to that chapter, so a
new or renamed route belongs there too. A chapter about a module's feature carries
`module: <key>` in its frontmatter, and only such a chapter may claim a route the module
provides; `frontend/app/src/lib/handbook/contextHelp.test.ts` rejects a core chapter that does.

Figures are part of that. `frontend/handbook/images/README.md` holds the brief and the capture
conditions for every screenshot in the handbook. A feature that needs its own figure gets a
brief there; a change that makes an existing screenshot wrong should say whether that figure
is to be re-shot, replaced by a different view, or dropped, rather than leaving a stale one in
place. You do not have to take the capture yourself: write a placeholder with `writePlaceholder`
from `frontend/handbook/src/placeholder.mjs` so the PDF still builds, and say so in the pull
request.

Only the Markdown constructs the generator can render identically in both outputs are
permitted, and that set is closed: anything outside it (an unsupported block or inline node,
a heading deeper than `###`, a bare relative link, and so on) fails the build with an error
naming what was rejected, rather than quietly rendering differently between the app and the
PDF. The generator itself (`frontend/handbook/src/blocks.mjs` and `inline.mjs`) is the source
of truth for what is allowed.

To render the PDF locally:

```bash
just handbook-pdf
```

This requires Typst, which ships in the Nix development shell (`nix develop`); outside Nix,
install it separately and match the version pinned in `frontend/Dockerfile`, since
`just handbook-pdf` warns when the local version drifts from it.

`just build-frontend` (and therefore `just build`) renders the PDF as well, because the
handbook page offers it as a download and a `dist` without it would serve the SPA fallback
under the download link. Typst is required for those builds too.

`just run-dev` and `just frontend-dev` render the PDF only when it is missing, so a normal
dev session does not pay for it on every start. Without Typst they print a warning and carry
on; the download link then answers 404 instead of handing out the app shell under a `.pdf`
name.

## Making Changes

### Branch Strategy

We use [Git-Flow](https://danielkummer.github.io/git-flow-cheatsheet/):

- `main` - Production-ready code
- `feature/*` - New features
- `bugfix/*` - Bug fixes
- `hotfix/*` - Urgent production fixes

**Create your branch from `main`:**

```bash
git checkout main
git pull upstream main
git checkout -b feature/your-feature-name
```

### Making Changes

1. Write your code
2. Add tests for new functionality
3. Ensure all tests pass: `just test`
4. Ensure linting passes: `just lint`
5. Update documentation if needed

## Commit Guidelines

We use [Conventional Commits](https://www.conventionalcommits.org/). This is important because commits directly affect changelog generation.

### Format

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

### Types

| Type       | Description                   | Changelog Section |
| ---------- | ----------------------------- | ----------------- |
| `feat`     | New feature                   | Features          |
| `fix`      | Bug fix                       | Bug Fixes         |
| `docs`     | Documentation only            | Documentation     |
| `style`    | Code style (formatting, etc.) | -                 |
| `refactor` | Code refactoring              | -                 |
| `perf`     | Performance improvement       | Performance       |
| `test`     | Adding/updating tests         | -                 |
| `chore`    | Maintenance tasks             | -                 |
| `ci`       | CI/CD changes                 | -                 |

### Breaking Changes

Use `!` after the type or add `BREAKING CHANGE:` in the footer:

```
feat!: remove deprecated API endpoint
```

### Examples

```bash
# Feature
feat(tree): add bulk import functionality

# Bug fix
fix(sensor): correct moisture calculation

# Breaking change
feat(api)!: change response format for tree endpoints

BREAKING CHANGE: Tree response now includes nested cluster object
```

## Pull Request Process

1. **Update your branch:**

   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

2. **Push your branch:**

   ```bash
   git push -u origin feature/your-feature-name
   ```

3. **Open a Pull Request** to `main` branch

4. **Fill out the PR template:**
   - Summary of changes
   - Link to issue (`close #123`)
   - Problem description
   - Solution description
   - Complete the Definition of Done checklist

### Definition of Done

Before requesting review:

- [ ] Code compiles without errors
- [ ] All tests pass (`just test`)
- [ ] No new linter warnings (`just lint`)
- [ ] Documentation updated (if applicable)
- [ ] Acceptance criteria from issue fulfilled

### Review Process

- At least 1 approval required
- Address all review comments
- Keep commits clean (squash if needed)

## Issue Guidelines

### Bug Reports

Use the [Bug Report template](https://github.com/green-ecolution/green-ecolution/issues/new?template=bug.yml):

- Clear description of the bug
- Steps to reproduce
- Expected vs actual behavior
- Version information

### Feature Requests

Use the [Feature Request template](https://github.com/green-ecolution/green-ecolution/issues/new?template=feature.yml):

- Clear description of the feature
- Use case explanation
- Acceptance criteria

### Before Creating an Issue

- Search existing issues to avoid duplicates
- Check if the issue is already addressed in `main`

## Coding Standards

### Rust (Backend)

- Format with `cargo fmt --all` and lint with `cargo clippy --workspace --all-targets --all-features -- -D warnings` before pushing.
- Build with `--locked` and rely on `SQLX_OFFLINE=true` for CI; refresh the cache with `just generate-sqlx` whenever a `query!` / `query_as!` invocation changes.
- Domain code (`backend/crates/domain/` and every module domain crate such as `backend/crates/modules/irrigation/domain/`) must not depend on `sqlx` (except behind the optional `sqlx` feature), `axum`, `tokio`, `reqwest`, `rumqttc`, or `tracing-subscriber`. `just check-portable` builds `domain` and every module domain crate with `--no-default-features --locked` and must stay green so the crates remain portable to WASM / mobile targets.
- `domain`, `module-kit` and `server` never depend on a module crate. A module crate depends only on `domain`, its own domain crate and `module-kit`, never on `server`, `testkit` or another module. Only `app` (and `domain-wasm` for the domain crates) knows the modules. `backend/crates/app/tests/crate_boundary.rs` checks the crate graph, and `module_sql.rs` checks that a module's SQL touches only its own tables and the published core tables (see [Modules](#modules)).
- Aggregate invariants live in private fields with intent-named methods that return `Vec<DomainEvent>`. HTTP handlers return `*View` types, never raw aggregates.
- Errors are typed: repository traits return `RepositoryError`; the HTTP layer maps to `ApiError`. Avoid `unwrap()` / `expect()` / `panic!` outside `reconstitute` paths and tests.
- Write tests next to the code (`#[cfg(test)] mod tests`) for unit tests. Integration tests live in the crate that owns the behaviour; see [Backend tests and seeds](#backend-tests-and-seeds).

### Backend tests and seeds

The core (`domain` and `server`) builds, starts and tests without any module, and every
module brings its own tests and seed data. Integration tests run against a real Postgres
started by testcontainers, so they need a local Docker daemon. Each crate has one
integration test binary under `tests/api/` (`main.rs` plus one file per topic), and the
place a test goes follows from what it exercises:

- Core behaviour (plans, routing, sensors, vehicles, organizations, roles, plugins, …)
  goes into `backend/crates/server/tests/api/`. These tests mount only the neutral
  `TestModule` from `testkit::test_module` (a `thing` target kind, a `thing_load` capacity
  kind, its own sensor models and migrations), never a real module, and they name no
  module either, not even as data such as a permission string or a capacity kind.
- A module's behaviour goes into `backend/crates/modules/<name>/tests/api/` (the harness crate
  `<name>-tests`), where the tests mount that module alone. A module's own server crate keeps
  only unit tests; they use the in-memory ports of `module_kit::fakes` instead of the server.
- `backend/crates/app/tests/` holds only what needs all registered modules at once: the
  composed OpenAPI document, the permission catalog, the merged migration history and
  interactions between modules.

All of them start the application through `testkit`, a dev-only crate that knows no
module. `TestAppBuilder::new(modules)` migrates a fresh database with exactly the core
and the given modules' migrations and starts the app; `.auth(..)`, `.routing(url)` with
`.station_kinds(..)`, `.plugins()`, `.plugin_proxy(..)` and `.configure(..)` adjust the
settings before `.spawn()`. `testkit::auth` provides a mocked Keycloak with signed tokens,
and the module-agnostic fixtures (organizations, users with permissions, module switches,
vehicles) are exported from `testkit` instead of being copied into each test binary.
Run a single test with the crate's package name:

```bash
cd backend
SQLX_OFFLINE=true cargo test --locked -p server --test api -- <name> --nocapture
SQLX_OFFLINE=true cargo test --locked -p irrigation-tests --test api -- <name> --nocapture
SQLX_OFFLINE=true cargo test --locked -p waste-tests --test api -- <name> --nocapture
SQLX_OFFLINE=true cargo test --locked -p app --test api -- <name> --nocapture
```

`backend/crates/app/tests/crate_boundary.rs` and `module_sql.rs` guard the module boundary
from the other side, see [Modules](#modules).
`backend/crates/app/tests/core_boundary.rs` scans `domain`, `server`, `testkit`, `module-kit` and the
core seeds for module names. It derives the forbidden terms from the registered modules,
so a new module is covered automatically; an exception belongs into its `ALLOWED` list
with a reason. `just test-core` runs the Rust core crates and the frontend without any
module, and CI does the same on every pull request.

Seed data (`just seed-up`, `just seed-reset`) belongs to its owner as well: core rows in
`backend/crates/server/seeds/`, a module's rows in `backend/crates/modules/<name>/seeds/`,
which the module returns from `Module::seeds()` (usually `module_kit::seeds::seeds_from_dir`
over an `include_dir!`). Each file is `NN_name.sql` with an optional
`NN_name.down.sql`; all files are applied in one order sorted by name across the core and
the modules, so the number prefix decides where a module's rows land, and a name used
twice stops the run. Core seeds carry no module data, not even a module's capacity kind
on a depot.
A down file stays within its owner's data, because `seed-down` runs the down files of the
core and every module in one reverse order. It empties the owner's own tables (`trees`,
`waste_bins`, `vehicles`). In a table it shares with others it removes only what it can
attribute to itself: plans and sensor attachments by `module_key`, sensors and readings by
the seeded ids, capacities by the module's own kind. Emptying the own tables is
deliberate: every resource row points at its organization with `ON DELETE RESTRICT`, so a
row left behind in a seeded organization would stop the down file that removes those
organizations. `seed-down` therefore returns a development database to its empty state
and does not preserve hand-made or imported rows.

### Writing a new list query

The cluster, vehicle and sensor list endpoints (and every list endpoint since) are built
on a shared builder, `ListSpec` in `backend/crates/server/src/infra/list/mod.rs`. A
repository's `view_search` method constructs one `ListSpec` with the `FROM` clause and
primary key (`ListSpec::new("vehicles v", "v.id")`), attaches the scope predicates that
are not the caller's own filters (organization visibility, provider), attaches the
caller's filter predicates, sets the sort, and calls `.fetch::<RowType>(&self.pool,
COLUMNS)`. `ListSpec` runs the count, the pre-filter count and the page itself from that
one description, so the three statements cannot drift apart the way three hand-written
queries would.

To add a predicate, reach for one of the constructors in `infra/list/predicate.rs`, then
pass the result to `.filter(...)` on the spec: `Predicate::text_search` for a search
field, `Predicate::any_of` for a multi-select filter, `Predicate::equals` or
`Predicate::is_present` for a single value or a presence check, and `Predicate::archived`
for the include/active-only/archived-only three-way a list with archiving needs. Each
constructor returns `None` for an absent or empty filter, so a repository can chain
`.filter(...)` calls unconditionally without an `if` for every optional query parameter.

To add a sort column, add an entry to the repository's own `&'static` `SortColumns` table
(for example `VEHICLE_SORT_COLUMNS` in `pg_vehicle.rs`), mapping the sort key string to
the SQL expression(s) that implement it. That key string comes from the domain enum's
`as_sql_key()` (`VehicleSortField` in `crates/domain/src/vehicle/sort.rs`, and its
counterparts for the other aggregates), which is the only place a new sort option
originates: add the variant there, wire it through the HTTP sort DTO, and extend the sort
column table to match. Each of these domain sort enums carries a test asserting that
`as_sql_key()` produces exactly the set of strings the corresponding `SortColumns` table
expects (`sql_keys_are_exactly_the_contracted_set` in `vehicle/sort.rs` is the pattern to
copy); adding a sort option without extending that test leaves the contract unchecked, so
update it in the same change.

Finally, add an integration test per filter and per sort option in
`backend/crates/server/tests/api/` (or the module's harness crate `tests/api/` for a module list), following the existing naming
(`vehicle_list_searches_plate_model_and_description`,
`vehicle_list_filters_by_derived_status`, `vehicle_list_sorts_by_the_capacity_of_one_kind`,
`vehicle_list_can_include_and_isolate_archived_vehicles`). These are what actually catch a
wrong column name or a sort direction applied to the wrong expression.

That last point matters because these queries are deliberately not covered by sqlx's
compile-time checks: `ListSpec` assembles its SQL at runtime through `QueryBuilder`, since
the set of active filters and the sort column are only known once a request arrives, and
`query!`/`query_as!` can only check a query whose text is fixed at compile time. A typo in
a column name inside a `SortColumns` table or a `Predicate` expression therefore compiles
without complaint and fails only when a test (or a request) actually runs it, which is
exactly why every filter and sort key needs its own integration test rather than relying
on the workspace build to catch a mistake here.

This is safe regardless, for two reasons that hold in every repository built on
`ListSpec`. Every value a request supplies, a search term, a selected status, a page
number, reaches SQL only through `push_bind`, never through string interpolation, so a
request body can never inject SQL text no matter what it contains. And the query text
itself, meaning table names, joins, column names and the `WHERE` clause structure, is
authored entirely in the repository by whoever writes the code; a request can only ever
select among fixed, closed alternatives (a domain enum's variants, a boolean, a UUID from a
known set), never supply a column name or expression of its own. `infra/list/mod.rs`
states this as the module's own invariant, and it is what makes runtime-assembled SQL
here no less safe than a `query!` macro would be.

### TypeScript/React (Frontend)

- Use TypeScript strict mode
- Follow ESLint configuration
- Use existing UI components from `@green-ecolution/ui`
- Keep components focused and reusable

#### User-facing text

All user-facing text lives in the translation catalogs, never hardcoded in a
component. Add the German string to `frontend/app/src/locales/de/<namespace>.json`
and the English one to `.../en/<namespace>.json`, then read it with
`useTranslation('<namespace>')`. Component copy in `frontend/packages/ui` goes
into that package's own catalog at `src/i18n/catalog.ts` instead.

`frontend/app` enforces this with the `i18next/no-literal-string` ESLint rule
(`frontend/app/eslint.config.js`), scoped to `src/**/*.{ts,tsx}` with an
allowlist for product names, technical literals (units, aria roles, test ids,
routes) and the debug routes/components, which are deliberately untranslated.
`frontend/packages/ui` has no equivalent lint rule — its exposure is low since
its copy is already centralized in one catalog file — so reviewers reject a
hardcoded JSX text node or quoted sentence there on sight. The `de`/`en`
parity test fails when only one of the two catalogs is updated.

#### Accessibility

`eslint-plugin-jsx-a11y` runs in its `strict` configuration in `frontend/app`,
`frontend/packages/ui` and `frontend/keycloak-theme`, at error level, so an
accessibility regression fails the build rather than a review. Two deviations are
configured rather than left to individual files: the app allows `onBlur`/`onFocus`
on a `<form>`, because those handlers delegate from the natively focusable controls
inside it, and the rules are off in test files, where an `<a>` stub standing in for
a router link is not a defect.

Everything else is expected to be fixed rather than silenced, and a disable is the
last resort, not the first reflex. Most findings have a restructuring that removes
them for real: a primitive that spreads `{...props}` onto a heading or anchor can
destructure `children` and render them, which is what the rule was asking for; a
key handler on a container with roving tabindex belongs on the items that actually
receive focus; and an `autoFocus` inside a Radix dialog is usually redundant,
because the dialog already moves focus to the first control.

Only where a rule is genuinely wrong about correct markup, disable that one rule on
that one line with `eslint-disable-next-line` and a comment saying why. Three such
cases exist today: the input group whose click only forwards focus the way a
`<label>` does, and the two `autoFocus` uses whose behaviour is deliberate. Note
what does not count as a fix: replacing `autoFocus` with a ref and an effect
produces exactly the same behaviour where the linter cannot see it, so the disable
that records the decision is the better artefact. A blanket disable for a whole file
or directory is not acceptable either.

The linter only sees markup. It cannot tell whether focus order, colour contrast or
a live region actually work, so it is a floor and not a substitute for testing a
change with the keyboard and a screen reader.

### General

- Prefer editing existing files over creating new ones
- Keep changes minimal and focused
- Don't add features beyond what's requested
- Avoid over-engineering

## Project Structure

```
backend/                  Cargo workspace (Rust API)
  Cargo.toml                 workspace manifest (resolver = "3")
  crates/
    domain/                  portable domain layer (aggregates, value objects,
                             repository traits, domain events, EventBus port).
                             No dependency on sqlx, axum, tokio — reusable on
                             WASM / mobile targets.
    module-kit/              the only part of the core a module crate uses: the
                             `Module` contract and `ModuleContext`, ports for the
                             core services (authorization, users, sensors, plans,
                             comments), module configuration, HTTP and list
                             helpers, the published core tables and in-memory
                             fakes for unit tests. Contains no core service or
                             route.
    server/                  server library (axum router, Postgres adapters,
                             Keycloak, MQTT, application services). Uses `domain`
                             with the `sqlx` feature enabled. `src/startup.rs`
                             starts the application with any module list
                             (`Application::build`), `src/migrations.rs` and
                             `src/seeds.rs` merge core and module migrations and
                             seeds. Core seed data in `seeds/`, core integration
                             tests in `tests/api/`.
    testkit/                 integration-test harness (`TestAppBuilder`,
                             fixtures, mocked Keycloak, the neutral
                             `TestModule`); a dev-dependency only.
    app/                     composition: registered modules in
                             `src/modules.rs` and the `green-ecolution`,
                             `migrate` and `dump-openapi` binaries. Its
                             `tests/` cover all registered modules together
                             and scan the core for module names.
                             `legacy_migrations/` holds the old migration
                             history for switching existing databases.
    domain-wasm/             wasm-bindgen wrapper over the core and module
                             domain drafts, used by the frontend for validation.
    modules/
      irrigation/domain/     `irrigation-domain`: clusters, tree states, soil
                             physics; portable like `domain`.
      irrigation/server/     `irrigation-server`: the irrigation module's
                             services, Postgres adapters, routes and event handlers;
                             depends on the core only through `module-kit`.
      irrigation/seeds/      the irrigation module's seed data.
      irrigation/tests/      `irrigation-tests`: the irrigation module's
                             integration tests (harness crate).
      irrigation/tools/      `irrigation-tools`: the `benchdb` scaling
                             benchmark (harness crate).
      trees/{domain,server,tests}/ `trees-domain`, `trees-server`, `trees-tests`:
                             the trees inventory, laid out like irrigation.
      trees/import/          `trees-import`: the `import-kataster-fl`
                             binary (target database from `DATABASE_URL`).
      waste/{domain,server,tests}/ `waste-domain`, `waste-server`, `waste-tests`:
                             the waste module,
                             laid out like irrigation; its migrations in
                             `waste/migrations/`, seeds in `waste/seeds/`.
    devcli/                  `geco` developer console (TUI + CLI); not part of
                             any deployed artifact.
  migrations/                sqlx-managed core SQL migrations (workspace root)
  config/                    YAML config (base, local, staging, demo, production)
  .sqlx/                     committed offline query metadata
frontend/
  app/                       Main React application
  packages/
    ui/                      Shared UI components
    module-kit/              The core surface of a frontend module (read from source)
    backend-client/          Generated OpenAPI client
    plugin-interface/        Plugin system interface
  modules/
    irrigation/              Frontend module package of the irrigation module
    waste/                   Frontend module package of the waste module
```

Features that can be switched on per organization are called modules. The root
organization releases a module per tenant (a tenant is a direct child of the root) with
`PUT /api/v1/organizations/{id}/module-releases`, and `GET /api/v1/modules/releases`
lists the releases. A new tenant has no module released. The tenant switches a released
module on or off with `PUT /api/v1/organizations/{id}/modules` (read with the matching
`GET`); every organization below a tenant follows the tenant's switch and cannot change
it. The first release switches the module on, locking keeps the tenant's switch and
deletes no data. The root is no tenant: its modules are always released and its own
switch concerns only the root itself, it does not reach the tenants.

A module is either an inventory module, which describes objects, or a task module, which
describes what is done to objects. `Module::kind()` returns `ModuleKind::Inventory` or
`ModuleKind::Task { builds_on }`, where `builds_on` optionally names the inventory module
the task builds on. Startup refuses a task that builds on an unregistered module or on
another task. An inventory counts as released while a task on it is released, and as
switched on while a task on it is active. This is derived on every read; the stored
release and switch of the inventory stay as they were and apply again once no task needs
it. Locking or switching off an inventory that a released or active task still needs
answers 422 `module.required_by`; a request that turns off task and inventory together
passes. `GET /api/v1/modules` and the release and switch endpoints report each module's
kind and inventory, the module's own stored values (`own_released`, `own_enabled`) and
`required_by`. The irrigation and waste modules are task modules without an inventory.

Protected module routes sit behind a release guard that answers `module.disabled` (403)
when the module is released in no organization the caller reaches. Whether the module is
switched on is checked per organization by the handlers through `ObjectAccess`
(built on `ModuleAccess`), which answers `module.disabled` as well; the rule is
described below. Integration tests create tenants with every module released in its
default state through a test-only database trigger; `set_module(..)` sets another state
and `TestApp::without_release_fixture()` removes the trigger.

A module is a pair of crates under `backend/crates/modules/<name>/`: `<name>-domain`
for its aggregates and value objects (same portability rules as `domain`) and
`<name>-server` for services, Postgres adapters, routes and event handlers. The
server crate exports a type implementing `module_kit::module::Module`, and
`backend/crates/app/src/modules.rs` lists it in `registered()`. The workspace and the CI
find both crates by their path, so outside its own directory a new module needs only the
dependency in `backend/crates/app/Cargo.toml` and that line in `registered()`. The reference
implementation is the irrigation module (`irrigation-domain`, `irrigation-server`); a
minimal one for tests is `TestModule` in `backend/crates/testkit/src/test_module/`
(`ThingCatalog`, `ThingPlanning`, migrations in `backend/crates/testkit/test_module/`). Because the core does not depend on any module, the
compiler rejects a module that reaches into core internals; a module crate sees the core
only through `module-kit`, and the `crate_boundary` test fails when it depends on `server`
or `testkit` (only the harness crates such as `<name>-tests` and `irrigation-tools`, marked with
`[package.metadata.geco] role = "harness"`, may). Everything a module may use
is handed to `Module::build` in the `ModuleContext`: pool, event bus, `ModuleAccess`, core
readers and narrow ports for the core services (`Authorizer`, `UserDirectory`, `SensorPort`,
`PlanPort`, `TargetLifecycle` as `ctx.targets`). The routers a module returns
already carry their own state, so a module handler cannot extract the core's
`AppState`.

A module guards each kind of object with `ctx.object_access(resource)`, an
`ObjectAccess` with one method per access pattern: `list`, `read`, `create`, `update`,
`delete` and `transfer`. The rule is the same for every module object. Without the read
right in the object's organization, read and write answer 404, so existence cannot be
probed. With the read right but the module switched off there, a read answers 404 and a
write answers 403 `module.disabled`. With the module on but no write right the answer is 403. Create resolves the organization (payload, scope, the caller's own organization),
then needs the create right and an active module there. A transfer needs the update
right with the module active in the source and in the target organization. The shared
response sets in `module_kit::http::responses` (`ListResponses`, `ReadResponses`,
`CreateResponses`, `UpdateResponses`, `DeleteResponses`, `TransferResponses`) document
what these patterns answer; list one after the success response in
`#[utoipa::path(responses(...))]` and put a module's own 409 or 422 after it.

What the core keeps about a module's object (its sensor attachment and its comments)
is handled by `ctx.targets` (`TargetLifecycle`). The module writes first and calls the
core afterwards: `deleted(&target)` after it deleted the object frees the sensor and
deletes the comments, `transferred(&target, org)` after it moved the object moves the
sensor along. Deleting an object that can be a plan stop still calls
`PlanPort::remove_stop` before the module's own delete. If the call to the core fails
after the module's write, the request answers 500 and the sensor stays attached to the
gone or moved object, so keep the write and the call in one service method.

A task module that builds on an inventory works with the inventory's objects through
five contracts, all declared in `ModuleRuntime` and wired by the core at startup.

An inventory hands typed ports to its tasks with `ModuleRuntime::provide::<dyn Port>(arc)`,
one port shared by every task. A port that commands the inventory (moving or deleting its
objects) uses `ModuleRuntime::provide_for::<dyn Port>(|consumer| arc)` instead: the core calls
the factory once per task with the task's key, so the port knows which task started a change
and the task is not asked about it, without trusting a key the caller passes. A task fetches
a port in `Module::build` with `ctx.port::<dyn Port>()`, which fails the start with the
trait's name when the inventory provided none. Inventories are built before the tasks, so
the port exists by then. A task module that provides a port, or an inventory that provides
one port type twice, stops the start. A port that commands the inventory reaches the core
services through the inventory's object lifecycle, and those services own the event bus:
like `ctx.sensors` and `ctx.targets`, an event handler or participant holds such a port as
`Weak` or takes a separate read port, otherwise the handler keeps the whole service graph
alive. Route state may hold it strongly.

A task takes part in deleting and transferring the inventory's objects by implementing
`ObjectParticipant` for an object kind. `check` is asked only while the task is active in
the object's organization and did not start the change itself, and an error refuses the
change. `prepare` runs before the inventory's write and may read what the write removes,
but must not write. It returns a `PreparedChange`, whose `finish` runs after the write and
restores invariants or cleans up, also when the task is inactive (`Participation` says
which case applies). A failing `finish` is logged and does not undo the change; use
`NothingToFinish` when there is nothing to do. Each object runs through the lifecycle on
its own, so a batch command through a port (a task moving several objects) is left half
done when a participant refuses an object midway: ask `ObjectLifecycle::check_transfer`
for every object first to get all-or-none, or accept and document the partial outcome.
`check` therefore must have no side effects, as it may be asked without the change
following.

A task registers list filters on an inventory's objects by implementing `ObjectFilter`
(`name`, `subquery`). On the wire the parameter is `<task key>.<name>` on the inventory's
list endpoint. An unknown name answers 400 `filter.unknown`, a filter whose task is active
in no organization the caller may read in answers 400 `filter.inactive`, and bad values
400 `request.validation_failed`. A task registers at most one filter per name and kind.
These parameters depend on the registered tasks, so they are not in the OpenAPI spec and
the generated client does not type them; send them repeated without brackets
(`chore.status=a&chore.status=b`, not `chore.status[]=a`). An inventory must not name a
query parameter of its own with a dot, since the list endpoint would take it for a
contributed filter and answer 400 `filter.unknown`.

List sorts work the same way through `ObjectSort` (`name`, `subquery`). The subquery is an
`ObjectSortSubquery` that yields `id` and `sort_key` with at most one row per object;
the key may be any expression of an orderable type, such as a `CASE` for an enum's own
order or a timestamp. The kit joins it with `LEFT JOIN` and orders by the key with
`NULLS LAST` in both directions, so objects without a row still appear at the end. The
organization guard is the kit's: objects outside the organizations the task may judge
get no key. The subquery receives those `orgs` and may restrict itself to them to stay
small. On the wire a contributed sort is the value `<task key>.<name>` of the list's
`sort` parameter, beside the inventory's own sort names, which therefore must not
contain a dot. An unknown sort answers 400 `sort.unknown`, one whose task is active in no
organization the caller may read in answers 400 `sort.inactive`, and a value that is
neither an own name nor a valid dotted key 400 `request.malformed_query_parameter`. The
inventory declares the parameter as `sort: Option<ListSort<T>>` with
`#[param(nullable, schema_with = ListSort::<T>::schema)]` and `utoipa::PartialSchema` in
scope, because `inline` fails for a generic type. It resolves the value through
`ctx.object_sorts(kind)` and hands it to `ListSpec::contributed_sort`. The join adds the
columns `contributed_sort.id` and `contributed_sort.sort_key` to the page query, so the
inventory's list query projects its columns explicitly instead of `*`.

In the frontend a task declares these slots in its manifest's `objectContributions`:
`filters` with static options or with an own `Control` and `Chips` (the control receives
the translated label), `sorts`, a `MapLayer` that the inventory mounts through
`ContributedMapLayers` with the id of its lowest layer as `beforeId` (the task layers
mount once that layer is on the map) and `mapFilters` naming the filters its map UI
writes into the map search, and `invalidates` naming the key prefixes of its own data
that follow the objects (the inventory invalidates them through
`useContributedInvalidations` after it created, changed, moved or deleted one). A
statistic of the task shows its count under the
inventory's hero card through `companionOf`, worded by the task. An inventory sorts its
list by `effectiveSort` in the loader and `useEffectiveSort` in the component, which drop
a task sort from a link while the task is off, so the list keeps its default order
instead of failing with 400.

A task serves its own state for inventory objects as module routes. By ids it takes a
`module_kit::http::objects::ObjectIdsBody` (at most `ObjectIdsBody::MAX`, 1000, duplicates
dropped, `checked()` validates), for a map section a `BboxQuery`
(`bbox=swLat,swLng,neLat,neLng`, `parse()` validates).

The dependency and table rules follow the kinds, and the `crate_boundary` and `module_sql`
tests enforce them. A task's crates may reach the `<inventory>-domain` crate of the
inventory it builds on and nothing else of any module; the inventory's server crate,
other inventories and other tasks stay out of reach. An inventory reaches no module. A
module writes only tables it owns, and reads its own, the published core tables and,
for a task, the tables its inventory owns.

A module's error enum implements `module_kit::error::ModuleError`: `core` wraps an error
the core already knows and `classify` returns an `ErrorClass`, either `Core(..)` or
`Own { kind, code }` with 409 or 422 and the stable code. The blanket conversion into
`ServiceError` keeps the `Display` message, and `core_error_conversions!` adds the `From`
impls for `RepositoryError` and `ValidationError`. A module's own error and validation
codes are namespaced as `<key>.<object>.<reason>`, for example
`irrigation.tree.in_cluster`, and its validation keys as `<key>.<object>.<field>.<reason>`,
for example `waste.settings.full_threshold.outOfRange`; core codes that a module merely
rewords (`plan.*`, `routing.*`) stay core codes.

A module declares its HTTP routes relative to its own root; the core mounts the public
and the protected router under `/api/v1/<key>` and nests the module's OpenAPI document the
same way. A route path therefore never repeats the key (`/clusters`, not
`/irrigation/clusters`), and the root list of an inventory is `path = ""`, served and
documented as `/api/v1/trees` without a trailing slash. Public routes (such as a plugin
ingest) are nested too but stay outside the release guard and the auth layer. Because
every module lives under its own key, two modules cannot collide; startup only refuses a
module key that equals the first path segment of a core route
(`ModuleSetupError::KeyShadowsCore`).

Three helpers remove boilerplate. `module_kit::module::openapi_of(routes, tags)` builds
`Module::openapi` from the module's routes and tag descriptions.
`ModuleConfig::parse::<T>()` reads the module's config section (what
`ctx.module_config::<T>()` calls), and `module_kit::config::testing::check_contract`
(with `section` for env-style overrides) tests that the section rejects a misspelled
field, ignores `default_enabled` and matches `base.yaml`. Both live behind module-kit's
`fakes` feature, which a module enables in its dev-dependencies.
`module_kit::planning::resolve_in_order` implements the loop of
`PlanningProvider::resolve_stops`: it resolves the stops in the order given and reports
an unknown stop or one outside the plan's organization subtree.

A module plugs into the core through three extension points for permissions, targets
and planning, plus a few smaller hooks described after them.

`Module::resources()` returns the `ResourceKey`s the module adds to the permission
model; the core merges them into the `ResourceCatalog` it builds the permission set from
and rejects duplicate keys. A role permission for a resource that no registered module
declares is ignored and logged once, and a plugin permission for an unknown resource is
dropped silently, so removing a module does not break existing roles or plugins.

`TargetCatalog` (in `domain/src/target/`) lists the target kinds a module owns, as
`TargetKindSpec` entries that say whether a kind accepts sensors, whether it can be
commented on and which resource guards it. The core asks it to admit a target, locate it
and label it. The catalogs are collected in the `TargetRegistry`
(`backend/crates/server/src/service/`), which sensor attachments and target comments use
instead of knowing concrete kinds.

`PlanningProvider` (in `domain/src/planning.rs`) lets a module plan with the generic
operation plans: it names the capacity kind, the resource that guards its plans and
resolves stops to the objects behind them. The capacity kind must be one the module
declares itself in `Module::capacity_kinds()` (a `CapacityKindSpec` with the key, the
display unit and whether a tour of that kind must end replenished, i.e. unload before it
returns); startup rejects a kind declared twice and a planning provider whose kind its
module does not declare. The core declares no capacity kind and only ever compares
amounts within one kind. Vehicles and stations accept the declared kinds; a stored kind
no registered module declares is kept and returned unchanged, but cannot be added anew
(422 `capacity.unknown_kind`). The providers are collected in the
`PlanningRegistry` (`backend/crates/server/src/service/`). A module that deletes an
object which can be a stop must call `OperationPlanService::remove_stop`, so no plan
keeps a dangling stop.

Sensors work the same way. `Module::sensor_abilities()` declares the measured quantities
the module evaluates, each as an `AbilitySpec` with its key, unit, physical range, the
largest plausible change per hour and whether its uplinks count towards the defect
streak. The core declares only what a device reports about itself (battery, temperature,
humidity) and rejects a key declared twice. The plausibility check stays in the core and
reads these declarations. A module that brings its own sensor model also registers a
`SensorPayloadParser` for it in `ModuleRuntime::sensor_parsers`; the core has no parser
of its own. A parser returns one normalized value per model ability, and the
`SensorDataReceived` event carries the plausible ones as a generic list of ability,
depth, value and unit, from which a module builds its own reading types.

`ModuleStatistics` (in `domain/src/module/statistics.rs`) returns the module's object
counts as `kind`/`count` pairs; `GET /api/v1/info/statistics` adds the module key and
lists them under `modules` next to the core counts. The labels come from the frontend,
not from the backend.

`DashboardProvider` (in `domain/src/module/dashboard.rs`) is how a module contributes to the
start page: figures (a count with a severity), attention items (a target with a severity,
a weight and a reason code) and object totals for the setup checklist, all limited to the
organizations the caller may see. The core merges and ranks them for `GET /api/v1/dashboard`,
leaves out a module the caller may not read and logs a failing provider instead of failing
the request. The module's frontend manifest labels them through its `dashboard` field,
keyed by figure kind and reason code.

A module's own domain events travel the core event bus wrapped in
`DomainEvent::Module(ModuleEvent)`; its handlers recover them with `downcast_ref`
(irrigation wraps this in `IrrigationEvent::into_domain` / `from_domain`). Errors with a
module-specific code reach the HTTP layer as `ServiceError::Module { kind, code,
message }`, where `kind` selects 409 or 422 and `code` is the stable error code.
Long-running work such as a periodic sweep is returned as a `BackgroundTask`, which the
composition root spawns at startup.

A module reads its instance configuration from its own `modules.<key>` section of the
YAML config through `ctx.module_config::<T>()`; `modules.<key>.default_enabled` is
the root organization's switch where it stored none of its own; tenants do not inherit
it. The irrigation defaults live under `modules.irrigation` (`tree_demand_liters`, `just_watered_ttl_secs`,
`just_watered_sweep_interval_secs`), the limits of the nearest-tree search under
`modules.trees` (`nearest_max_radius`, `nearest_default_limit`, `nearest_max_limit`).

Values an organization sets for a module (the irrigation water demand, the waste fill
threshold) are declared, not stored by the module. `Module::settings(&ModuleConfig)`
returns a `SettingsDeclaration` (`module_kit::settings`): one `Setting<T, W>` per field,
usually a `const` with the wire key, the unit and two functions that turn the wire number
(`f64` or `i64`) into the module's value object and back, plus the instance default taken
from the module's config section. The core stores the values in its `module_settings`
table, lets them inherit down the organization tree like the core settings, records each
change with the module key and serves them at
`GET`/`PUT /api/v1/organizations/{org_id}/settings/{module_key}`. The module reads them
typed through `ctx.own_settings.resolve(org).await?.get(&SETTING)?`; unit tests use
`module_kit::fakes::FixedSettings`. A module needs no settings table, settings routes or
settings code of its own, and the frontend turns the generic answer into the module's own
shape in `src/api/settings.ts`.

A module owns exactly the tables named after its key, `<key>` or `<key>_…`, and alone
writes them; its enum types carry the same prefix. A core table must not start with a
registered key followed by `_`. Besides its own tables a module may read only the core
tables listed in `module_kit::published::PUBLISHED_CORE_TABLES` (sensor attachments,
regions, vehicles and the operation plan tables) and never writes one; anything else goes
through a port. `backend/crates/app/tests/module_sql.rs` scans the
SQL in every registered module's sources (harness crates excepted) and fails on a violation,
so a new core table a module needs has to be published there with a reason, or reached
through a port. Table names must appear literally in the SQL: the scan fails on a
`format!` placeholder or a name appended at runtime after `FROM`, `JOIN`, `INTO`,
`UPDATE`, `USING` or `TRUNCATE`.

A module's migrations live in `backend/crates/modules/<name>/migrations` and are merged
with the core's into one history and one `_sqlx_migrations` table. Each owner starts with
one base file (`core_base`, `bins_base`, `trees_base`, `irrigation_base`, `waste_base`),
and the bases run in the order core, inventories (bins, trees), tasks (irrigation, waste).
A new migration is created with `just migrate-new <name> [module]`. Its version has to be
above the last base (`20261218100400`; `just migrate-new` stamps the current time, so a
file with a lower version has to be renamed), and a migration that has been applied is
never edited: sqlx checks its checksum.

To take a module out of use, lock it for the tenants or switch it off. Removing a deployed
module from the code is possible, but its migration files have to stay in the history that
`backend/crates/server/src/migrations.rs` assembles: sqlx checks for applied versions
missing from the sources before it applies anything, so `migrate` would refuse to run.
The module's tables, and core rows that still point at it (plans with its `module_key`,
sensor attachments and comments on its targets, its rows in `organization_modules`),
are then removed by a new migration.

`backend/crates/app/legacy_migrations` holds the former history. It only serves to
switch databases that still carry it, is never edited, and goes away once every
installation has switched. `migrate up` on such a database first applies the old
migrations that are still pending from that directory. It then builds the bases in a
scratch schema and compares the schema of the database, including the master data the
migrations deliver, with the result. If both match, the rows of `_sqlx_migrations` are
replaced by those of the five bases and no data table changes. If the schema deviates,
`up` lists the differences and switches nothing (old migrations applied before
that stay applied). `just migrate-status` makes the same
comparison beforehand, but only when no old migration is pending. Rehearse the switch on
a restored backup before running it on a live database.

The module's server crate embeds its `migrations/` and `seeds/` at compile time, and
`include_dir!` and `migrate!` do not tell cargo about the embedded files. Its `build.rs`
therefore declares each directory with `cargo:rerun-if-changed=../migrations` and
`../seeds`, so `just migrate-up` and `just seed-up` rebuild the `migrate` binary after a
change; `backend/crates/app/tests/build_scripts.rs` fails while a line is missing.

### Frontend Module Packages

The frontend side of a module is a pnpm package under `frontend/modules/<name>/` (for
irrigation: `@green-ecolution/module-irrigation`). It holds the module's pages, components,
API wrappers, store, validation schemas and translation catalogs, and describes itself to
the app through a manifest. Whether a module is shown is decided at runtime by the
organization's module switches, so the app only renders the manifests of active modules.

A module package is a directory under `frontend/modules/` that holds `src/manifest.tsx`.
The app finds it by that file: `frontend/app/modules.config.ts` discovers the packages and
selects the ones a build ships (`MODULE_BUILDS`), and Vite, Vitest and the route generator
all take that selection; the kit's `modules/registry.ts` loads their manifests through the
virtual module `virtual:module-manifests`, which the app's build provides. The environment variable `GE_MODULES` picks the
modules: unset ships every module, empty ships none, otherwise it names the keys separated
by commas (`GE_MODULES=waste`); an unknown key stops the build. The directory name is the
module's key. Nothing outside the package has to be edited to add one; only the lockfile
and `routeTree.gen.ts` are regenerated (see below).

A module package consists of:

- `src/manifest.tsx`: the `ModuleManifest` (type in `@green-ecolution/module-kit/modules/types`)
  as the default export, with `key` (equal to the directory name), `order` (where the module
  sorts among the others), `kind` (`{ type: 'inventory' }` or `{ type: 'task', buildsOn? }`,
  the same as `Module::kind()` in the backend; a test fails when a selected task builds on a
  module the build does not ship or on another task), navigation, route permissions, resources, role templates,
  statistics, dashboard slots (including the optional `setupStep.town`), map, planning, capacity kinds, sensor target and settings slots, and the
  module's i18n namespaces. `capacities` gives each capacity kind the module declares in
  the backend its icon, wording (unit, vehicle field, station action, plan texts) and a
  range check for one amount; vehicle form, vehicle card and station dialog show the kinds
  of the modules active in the organization at hand, and a planning module's
  `capacityKind` must be one of its own `capacities`. `abilities` gives each sensor ability
  the module declares in the backend its label, icon and, optionally, a colour per depth for
  the measurement profile; a stored ability keeps its label even where the module is
  switched off, and the core labels only the device abilities (battery, temperature,
  humidity). `roleTemplates` gives the roles the module declares (the server
  creates them at startup) their translated name and icon (without an entry a role shows
  its stored name), and `map.navSection` says under which sidebar headline the map link appears while the module
  is the first one drawing on the map (`assets` by default).
  `dashboard.setupStep.town` gives the module a place in the living town of the start page's
  setup: `placeKey` and `placeTextKey` (name and explanation of the place), `announceKey` (the
  sentence announcing the module when it is switched on later), `doneKey` (the success message
  once the step is done), `place` (the kind of place it asks for, see below) and `load`, a
  dynamic import that returns `TownModuleParts`: `Objects` (the module's objects at its
  places, required), `Truck` (the body on the kit's `VehicleBase`; the app places and turns
  the vehicle) and `Work` (what happens at a stop), both optional. A module without `Truck`
  has no vehicle, no turn on the tour and no berth.

  `place` is `kerb` (the default), `plot` or `line`, and every part receives `sites`, `plot`
  and `line` with only the one of its kind filled. A `kerb` module gets sites at the roadside,
  each with `at`, `gutter` (on the carriageway at the kerb) and `stop` (where the vehicle
  stands). A `plot` module gets one plot with `at`, `width`, `depth` and `stop`; the app draws
  the flat ground and the module the rest, and without a module the plot keeps the town's own
  scenery. A `line` module gets the tour's `path` and its share of `posts`, fixed spots beside
  the road. The ground is dealt in the order of the modules. There are sixteen kerb sites: a
  `kerb` module gets at most four, evenly spread, fewer the more such modules there are but
  one while sites last, and a lone `kerb` module gets eight. There are four plots, one per
  `plot` module. The posts are shared round robin among the `line` modules. A module beyond
  the places of its kind, such as a seventeenth `kerb` module or a fifth `plot` module, gets
  no ground: its step stays in the list, but it has no marker and draws nothing.

  Every frame the app writes a `state` the parts read in `useFrame`: `grown` and `sensor`
  (0 to 1, how far the objects and the sensor have come up), `site` (the index into the
  module's `sites` the vehicle works at, 0 while a `plot` module's vehicle works at its plot,
  whose `sites` is empty, null otherwise), `work` (0 to 1 over the stop), `along` (the
  vehicle's fraction along the tour while it is on the tour, null during the manoeuvres at
  the depot and while it is home), `due` (one entry per `kerb` site, one for a `plot`
  module's plot and none for a `line` module; 0 right after it was served, rising to 1 until
  the next visit) and `time`. A vehicle without stops, which is that of a `line` module,
  never sets `site`, and `work` runs from 0 to 1 over its whole lap. Two rules apply to frame
  code: it must not throw, since `useFrame` runs outside every error boundary and a throw
  freezes the whole town, and it must not trust an index it has not checked, so test `due[i]`
  before reading it. Up to three vehicles are
  out at once, all the same way round; with one or two vehicles one is out at a time. Up to
  three vehicles each have a bay. From four vehicles on, the bay beside the gate stays free as
  room to manoeuvre, two vehicles park in the other two bays and every further vehicle waits
  in the hall, where it is not drawn, and drives out and in through its gate. The module
  decides the tone of its sensor's `Pin` itself and derives it from the object's state, so
  the light follows what the town shows. `due` at the moment the vehicle sets off is not a
  guaranteed value, it depends on how many vehicles share the tour, so a threshold on `due`
  is a choice the module has to make with a margin.
  The parts are built from the kit's blocks under
  `@green-ecolution/module-kit/components/town/` (`geometry`, `palette`, `VehicleBase`, `Pin`,
  `SignalRings`, `damp`, `growth`, `measures`, `path`, `pinSize` and the types) and stay behind
  `load`, so three and `@react-three/fiber` are not part of the start bundle. A module without
  `town` keeps its step in the list but has no place in the town.

- `src/locales/catalog.ts`: adds the module's German catalog to the `Catalogs` interface of
  `@green-ecolution/module-kit/lib/i18n/catalogs`, which makes its translation keys
  type-checked.
- `src/routes/`: the module's route files, laid out like the app's, for example
  `src/routes/_protected/trees/...` with `createFileRoute('/_protected/trees')`. The
  TanStack Router plugin picks them up through a `virtualRouteConfig`. The module key is
  the namespace of its pages: they live under `_protected/<key>` and, for map pages, under
  `_protected/map/<key>`. Each of the two branches has a `route.tsx` that calls
  `moduleRoute('<key>', …)` once (`moduleRoute` from
  `@green-ecolution/module-kit/modules/moduleRoute`), either with `{}` or, when the branch
  is also the list layout as in `trees` and `bins`, around that layout's options, so an inactive
  module renders a "module not active" page without sending any module request. No route
  below calls `moduleRoute` again, and `entityRoutes` takes no `module` option.
  `packages/module-kit/src/modules/branchLayouts.test.ts` enforces both rules. A
  module with a single main page may redirect its bare `/<key>` path to it, as irrigation
  sends `/irrigation` to `/irrigation/clusters`.

A module reaches the core only through `@green-ecolution/module-kit`
(`frontend/packages/module-kit`): the map base, list, detail and form components,
permission hooks, router and i18n helpers, the API access with the core queries, the plan
draft, the manifest types and a testkit (`testing/`: `render`, `renderHookWithClient`, the
MSW `server`, plan fixtures, probe manifests). The kit is read from its sources, there is
no build step; every file the outside uses is its own subpath in the kit's `exports`
(`@green-ecolution/module-kit/lib/router`), so `vi.mock` on such a path replaces the same
file the kit uses internally. A module never imports from the app (`@/…`) or from another
module package, ESLint (`packages/module-kit/eslint.rules.js`) refuses both. The kit never
imports from the app or a module: `pnpm --filter @green-ecolution/module-kit lint`
type-checks it alone (`tsconfig.standalone.json`) and fails if that program loads an app or
module file. Its `tsconfig.json`, like a module's, also includes the app sources, so the
editor and ESLint check kit and module code against the app's catalogs and typed route
tree; a module's route files cannot be type-checked without that tree. The app hosts the
kit: it creates the i18n instance with the core catalogs and hands it over
(`installI18n`), and it provides `virtual:module-manifests`. Kit tests run in the app's
Vitest with the app's setup. A new kit file that a module or the app imports needs an entry
in the kit's `exports`; `frontend/app/src/modules/kitExports.test.ts` checks that.

The app must never import a module. The only place in `frontend/app/src` that references a
module package is the generated `routeTree.gen.ts`. Core tests stand in for modules with
the neutral probe manifests and the `probe` catalog of the kit's testkit
(`probeManifest.ts`, `planningManifest.tsx`, `targetManifest.tsx`) and never load a module
package or spread the real registry into a mock. Core tests and test support name no module key, module
route, module permission, capacity kind or ability either, not even as plain data: use a
core resource or a probe key. A test about a module's own texts, permissions or routes
belongs into that module's package. `GE_MODULES= pnpm --filter frontend exec vitest run`
runs the core tests alone, and `pnpm --filter frontend build:core` builds the frontend
without any module (into the git-ignored `frontend/app/dist-core`, so a full build in
`dist` stays untouched), type-checks `frontend/app/src` on its own (`tsconfig.core.json`) and
fails if that program loads a file of a module package. The committed `routeTree.gen.ts`
always holds every module: with `GE_MODULES` set, Vite and Vitest generate the git-ignored
`routeTree.selection.gen.ts` instead and resolve `@/routeTree.gen` to it
(`frontend/app/routeTree.config.ts`), so import the route tree only through
`@/routeTree.gen`. `tsconfig.core.json` reads whatever selection tree was generated last,
so run it through `build:core`, not on its own.
`frontend/app/src/modules/boundary.test.ts` enforces this for the app, the kit (no app
file, no module package, no module term) and every module package (no app file, no other
module package) and fails with the offending files. It derives what it forbids (package
names, module keys, routes, API names, permissions) from the module packages, so a new module is covered without touching the test; do not add
exceptions, hand the data over through a manifest slot instead. Core text must stay neutral and module-specific
wording belongs in the module's catalogs.

A module package keeps the same devDependencies as the app, including the peer variants
(`typescript` as alias for `@typescript/typescript6`, `@types/node`, `jsdom`,
`@vitest/*`). If they drift, pnpm installs a second copy of `react-i18next` or `vitest`
and translations come back empty in tests. `frontend/app/src/modules/modulePackages.test.ts`
checks for every selected module and for the kit that its package resolves them to the
app's instances.
Tailwind only finds a module's classes through the
`@source "../../../modules/*/src/**/*.{ts,tsx}"` line in `frontend/app/src/css/site.css`
(the kit has its own line), which the same test guards; a module outside `frontend/modules/` needs its own `@source`
line. After adding or moving route files,
regenerate `routeTree.gen.ts` by starting the dev server briefly
(`timeout 30 pnpm exec vite --port 5199` in `frontend/app`) and check the diff.

Handbook chapters that only make sense with a module carry `module: <key>` in their
frontmatter; they are hidden from logged-in users for organizations where the module is
off.

Validation of a module's drafts comes from the Rust crate `domain-wasm`, whose exports
carry the module key as prefix (`treesValidateTreeDraft`). The frontend package
`@green-ecolution/domain-wasm` passes every export of the WASM build through and names
none of them, so a new module needs no change there. The module builds its form resolver
itself with `draftResolver(validate, translate)` (see `src/lib/drafts.ts` of the existing
modules) and keeps its form types in its own package. The texts for its validation keys
live in its catalog under `<namespace>:validation.<key>`, not in the app's
`validation.json`; call `useIssueTranslator(<module key>)` so the module's catalog is
searched first. A module may word a core key for itself the same way.

## Writing a Plugin

Green Ecolution can be extended by an external plugin: a separate system that writes
data into a Green Ecolution instance (for example importing trees from a municipal
register), optionally contributes its own view embedded inside the application, or
both. A plugin is not part of this repository and does not need to be written in Rust
or TypeScript; it only needs to speak the HTTP contract described below.

A plugin is not self-registering. An administrator of the target Green Ecolution
instance installs it from **Settings → Plugins**, choosing the permissions it receives
and, if it has a view, where that view is hosted. Installing issues a one-time
plaintext API key; that key, not a login, is what authenticates every request the
plugin's own backend makes afterwards.

Two pieces cover the whole surface:

- **The ingest contract** — a plain HTTP API under `/api/v1/plugins/`, authenticated
  with the plugin's API key as a bearer token, for writing data (currently trees) into
  Green Ecolution. No SDK is required to use it, only an HTTP client.
- **The view SDK**, `@green-ecolution/plugin-interface` — if the plugin also
  contributes a view, this package provides the `postMessage` handshake between that
  view (rendered in a sandboxed iframe) and the host application, plus a small React
  helper around it.

Both, including full request and response examples, are documented in
[`frontend/packages/plugin-interface/README.md`](frontend/packages/plugin-interface/README.md).
The full OpenAPI schema for every endpoint, including the plugin ones, is also part of
the live API documentation linked under [Getting Help](#getting-help).

### Testing the plugin integration

The repository ships a demo plugin that exercises both halves of the contract.
`just plugin-demo-up` builds and starts it on <http://localhost:5175>, and
[`frontend/demo-plugin/README.md`](frontend/demo-plugin/README.md) walks through
installing it under **Settings → Plugins**, pasting its one-time API key and importing
demo trees. It runs behind the compose profile `plugins`, so a plain `just infra-up`
neither builds nor starts it.

Proxied plugin views are served under `http://<slug>.plugins.localhost:3000`
(`plugins.proxy.public_url`, overridable via `APP_PLUGINS__PROXY__PUBLIC_URL`).
`backend/config/local.yaml` allows the demo plugin as a proxied target:
`demo-plugin:80` when the backend runs in compose, `localhost:5175` when it
runs via `just run-dev`.

## Getting Help

- Open an issue for bugs or feature requests
- Check existing documentation in `CLAUDE.md`
- Review API docs at [app.green-ecolution.de/api/v1/swagger](https://app.green-ecolution.de/api/v1/swagger/index.html)

## License

By contributing to Green Ecolution, you agree that your contributions will be licensed under the [AGPL-3.0 License](LICENSE).

---

Thank you for contributing to Green Ecolution!
