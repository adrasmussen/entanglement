# entanglement: guidance for Claude

A media organization app.

| Crate | What it is |
|---|---|
| `api` | Shared serde types, compiled for both wasm and native |
| `common` | DB backends: Postgres and MariaDB, behind the `DbBackend` trait |
| `server` | axum HTTP plus message-passing services (`DbMsg`, `AuthMsg`) |
| `webapp` | Dioxus 0.6 SPA |
| `tools` | CLI tooling (rocksdb) |

Setup for humans is in `docker/QUICKSTART.md`. For testing help (what to run, writing tests, seed data, interpreting results), use the **`devtest` skill** (`.claude/skills/devtest/SKILL.md`).

## Build and check
- **Native on macOS:** `api` and `webapp` only. Use `cargo test -p api -p webapp`, `cargo clippy -p webapp` and `cargo fmt --all --check`.
  - The only accepted clippy warning is the existing `enum_variant_names` in `webapp/src/components/modal/mod.rs`.
- **`server` and `common` don't build on macOS** (libgssapi). Check them in Docker, reusing the named cache volumes. The `touch` step matters: the shared target volume otherwise serves stale artifacts when switching between branches or worktrees.

  ```sh
  docker run --rm -v "$PWD":/src:ro -v entg-cargo-registry:/usr/local/cargo/registry -v entg-check-target:/target rust:bookworm bash -c 'apt-get update -qq && apt-get install -y -qq libkrb5-dev clang pkg-config >/dev/null && mkdir /build && cd /src && tar --exclude=./target --exclude=./.claude -cf - . | tar -xf - -C /build && cd /build && find . -name "*.rs" -exec touch {} + && CARGO_TARGET_DIR=/target cargo check -p server -p common && CARGO_TARGET_DIR=/target cargo test -p common'
  ```

- **Never build `-p tools`** unless asked; rocksdb is very slow.
- **Deploy to the dev stack:** `docker compose build server && docker compose up -d server`. The image also compiles the wasm webapp. The `Dockerfile` keeps the cargo registry and each stage's `target/` in BuildKit cache mounts (`entg-*`), so dependencies compile once: a cold build takes about 27 minutes, and a rebuild after code changes about 2 minutes.
- **Watch the Docker VM disk** with `docker system df`. To free space while keeping the cargo caches, run `docker builder prune -f --filter 'type!=exec.cachemount'`. `docker builder prune -a -f` frees everything, including those caches, so the next build is cold. Never prune volumes.
- **Never delete Docker volumes:** the project's `entanglement_*` and `entg-*` volumes, and another project's `ysera-dev_*` volumes on the same machine.

## Dev stack
- **App:** https://127.0.0.1:8444/entanglement/app. **API:** `POST /entanglement/api/<Endpoint>`.
- **Postgres:** 127.0.0.1:55433. Shell: `docker exec -i entanglement-postgres-1 psql -U entanglement -d entanglement`.
- **Auth is mTLS.** `docker/dev-certs/client.crt` and `client.key` identify user `dev`, who is in `devgroup` (from `users.toml`). With zsh, pass curl's cert flags as an array:

  ```sh
  C=(--cacert docker/dev-certs/ca.crt --cert docker/dev-certs/client.crt --key docker/dev-certs/client.key); curl -s "${C[@]}" ...
  ```

- **Dev certs** come from `docker/certgen/generate.sh` (design: `docker/NOTES.md` "Dev certificates"; files: README table). The CA is name-constrained to `localhost`, `127.0.0.1`, `::1`, `server` and `postgres`, so users trust it once and browsers stop warning. `client.p12` is AES-256 encrypted, because current Firefox rejects the old RC2-40 encoding as a "wrong password". Never touch the user's keychain or Firefox profile: give them commands, with absolute paths or a `cd` to the repo root. `docker/devtest/cert_check.sh` verifies the certs.

- **The server speaks HTTP/2 only.** Python `urllib` fails against it; use curl or Playwright (`clientCertificates`). A fresh connection occasionally drops a stream (curl exit 16), so scripts retry.
- **Secrets:** they live in the gitignored `.env`. Never print, copy or commit `.env` values or dev passwords.
- **Ports:** Docker host ports bind to `127.0.0.1` only, never `0.0.0.0`.

## Rules that apply to all work
- **Every PR carries its own tests:** unit tests for pure logic, and `docker/devtest` seeds plus scripted checks for anything touching SQL, access control or the UI. Seeds must work on that PR's base. See the `devtest` skill.
- **DB access:**
  - Every user value goes in a **bound parameter**; column names and operators come only from static tables (e.g. `FieldSpec`).
  - Push LIMIT and COUNT into SQL, and back paged or counted queries with indexes. Check them with `EXPLAIN (ANALYZE)` on a realistic row count.
  - New indexes go in `db/migrations/<date>_<name>.sql`, mirrored into `db/schema.sql`, with the MariaDB equivalent in comments.
- **Access control (RBAC):**
  - **Visibility rule:** a media item is visible to a user when it isn't hidden and its library's `gid`, or the `gid` of a collection containing it, is one of the user's groups.
  - Every search, count, lookup and stream must apply it, and every new endpoint gets out-of-group leak cases in `docker/devtest/rbac_check.py`.
  - A forbidden id is answered exactly like an unknown one: 404 with an empty body, so callers can't probe which ids exist.
  - Search text is at most 100 characters with no NUL, in every filter form (`check_filter_text` in `api/src/query.rs`).
  - Group memberships are cached and re-read from the providers every 30s (`USER_REFRESH`); a change takes effect within that, with no restart.
  - An RBAC bug is fixed on the branch that introduced it, then merged forward.
- **Git:**
  - Never force-push; merge the base into a stacked branch instead.
  - A standalone `cargo fmt` or lint commit at the end of a chain is fine.
  - Commit or push only when asked; open PRs only when asked.
- **PR descriptions:** concise, one bullet per major change, with a Testing section that links `docker/QUICKSTART.md` rather than restating it.

## Platform quirks learned the hard way
- **dioxus-web 0.6 inverts `prevent_default()` on form submit.** Forms never submit natively unless `onsubmit` calls `prevent_default()`, which *re-enables* a full-page native submission. Take the event as `|_|` and don't call it there. For other events it behaves normally.
- **Don't override the router's scroll restoration.** The project treats that as an antipattern. Back-navigation works because grid pages render their cached items on the first frame (`webapp/src/common/grid_cache.rs`, `use_paged`), so the page is full height when the router restores `scrollY`. Anything that changes card height after that first frame shifts the position. That's why the card's image frame carries the aspect ratio and a failed thumbnail becomes a fixed-size "No preview" tile.
- **Plain words** in a structured query match as prefixes through `media.ts_vec` (`'word':*`, `'english'` config), and from 3 characters also anywhere inside a word through `pg_trgm`: `media_search_text(date, note, tags)` (an IMMUTABLE function with a trigram index; the resolver must call it with exactly those arguments for the index to apply). Shorter words stay prefix-only, since a trigram index can't serve them. The free-text columns are declared on the class (`FreeText::Fulltext { columns, pg_infix }`), so MariaDB's regex covers the same fields. Contains fields (`description:`, `name:`, collection and library text) are `ILIKE '%x%'` backed by trigram indexes. `name:` on media is the file name only (`ColumnExpr::Basename`, spelled exactly as its expression index).
- **Functions used in index expressions** run with a restricted `search_path` during `CREATE INDEX CONCURRENTLY`, so schema-qualify extension functions in their bodies (`public.akeys`).
- **OmniSearch** (`api/src/omni.rs`) runs each class's ordinary local search concurrently with a timeout; a query using a field a class lacks makes that group `NotApplicable`. Its totals and hits must always equal the local page's for the same text.
- **The ⌘K palette** (`components/palette.rs`, mounted once in the `NavBar` layout; row logic in `common/palette.rs`) is opened by the header's search box (`HeaderSearch`, a button styled as a box) or by a single `document::eval` keydown listener for ⌘K/Ctrl+K, ignored while `MODAL_STACK` is non-empty. A hit opens the item; "See all" pushes the class's list route with `q_param(text)`, so the page's own `?q=` handling does the rest.
- **Exactly one `ModalBox` per route.** Every `ModalBox` renders the top of the global `MODAL_STACK`, so a page with two of them draws every modal twice. The collection and library detail pages had that. Keep it in the outer component, outside the `ErrorBoundary`.
- **The webapp's search state is the canonical query text.** Pages read it from `?q=` (local storage is the fallback), and chips are a view of the parsed text. Tags are typed with any separator; `webapp/src/common/tags.rs` turns them into a set, and the backend's `|` folding stays internal to MariaDB.
- **Field metadata declares its widget.** Each `FieldSpec` (`api/src/query.rs`) has a `data_type`, which drives SQL and validation, and an explicit `filter_type`, which the UI renders as declared, never inferring it from the type. Fields with a finite set of values (tags) are `MultiSelect(Values::Distinct)`: their values come from `GetSlugs`, counted over the user's visible records only, and choosing several writes one any-of clause, `tag:a,b` (`Op::HasAny`).
