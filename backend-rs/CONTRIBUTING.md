# Working on the backend

Crates are layers, and dependencies only point left:
`domain` <- `application` <- `adapters`, `http` <- `server`. `testkit` runs the service in tests.

| Where | What |
|---|---|
| `domain/src/<context>.rs` | Entities, rules, errors, and ports (traits) |
| `application/src/<context>.rs` | Use cases: functions taking `&dyn Port`. Skip ones that only forward |
| `adapters/src/persistence/<context>.rs` | `Pg…Repository(pub UnitOfWork)` |
| `adapters/src/<service>.rs` | Clients of outside services |
| `http/src/api/<context>.rs` | Routes, wire types, error mapping |
| `http/contract/openapi.json` | The API contract. Request validation is driven by it |

`concepts` is the smallest complete example, tests included: copy its shape. Split a file into a
directory of modules when it passes about 500 lines.

## Rules

- **Requests**: handlers take guards first (`Editor`, `Authenticated`, `OptionalUser`), then
  `Input<Path, Query, Body>` last. `Input` validates against the contract and answers with
  FastAPI's exact 422, so wire types need no checks of their own. Absent fields stay absent:
  give them the Python default with `#[serde(default)]` or `Option`. For PATCH, an absent field
  and an explicit null differ when Python used `model_fields_set` or `exclude_unset`.
- **Responses**: fields in the contract's order, camelCase, nulls included unless Python excluded
  them. Timestamps use `wire::timestamp`. A Python `float` is `f64`, so `1.0` stays `1.0`.
- **Errors**: each context has one error enum whose `Display` is the exact message clients get.
  `text::quoted` reproduces Python's `!r`. Unexpected failures are `StorageError` or `Internal`,
  never a panic: `unwrap` is linted outside tests.
- **Transactions**: one `UnitOfWork` per request, cloned into each repository. Handlers that write
  call `work.commit()` after the last write; anything else rolls back. Work that outlives the
  request opens its own.
- **Never hold a unit of work open across a slow outside call** such as an LLM.
- **SQL**: bind every value. Prefer one query over one per row. Never change the schema except by
  adding a migration.
- **Settings**: `Some("")` means "set but empty" and must fail closed. Do not treat it as unset
  unless the setting's documentation says so.
- **Concurrency**: one process serves everything. Move CPU work over about 1 ms (PDFs, document
  parsing) to `spawn_blocking`, and never hold a `std` lock across an await.
- **Complexity**: at most 15 per function (clippy enforces it), 25-35 for parsers.
- **Comments** say why, never what, and only when it is not evident.

## Academy content

`content/` is the source of the built-in courses. `cyberdyne-server seed` applies it: courses are
matched by slug and lessons by title, so renaming a lesson creates a new one, while ids, learners'
progress, translations and hand-authored lessons stay. Containers run `seed --on-boot`, which
`SEED_ACADEMY_ON_BOOT=false` turns off.

Courses are written here, not in `backend/`. `tools/export_seed.py` and `tools/export_tracks.py`
made these files from the Python seed: running them again would undo later edits.

## Checks

```sh
export TEST_DATABASE_URL=postgresql://user:password@localhost:5432/postgres
cargo fmt --all --check
cargo clippy --workspace --all-targets   # no warnings
cargo test --workspace -- --include-ignored --skip live_
```

Tests that need PostgreSQL are marked `#[ignore = "needs TEST_DATABASE_URL"]`; each gets a
database of its own. `live_…` tests ask real outside services and are run by hand. Every bug fix comes with a regression test.

### Against the Python service, while `backend/` exists

```sh
PARITY_DATABASE_URL=postgresql://…/seeded ../backend/.venv/bin/python tools/differential.py
```

sends the requests in `tools/scenarios/*.json` to both services and compares the answers. Cover
every operation: success, each error, and each kind of caller. A step may carry
`"accepted": "<reason>"` only for a difference no client can depend on. `"replies"` script the
outside services for a step (`tools/stubs.py`, also for shorthands of a chat model's answers); the
calls made to them are compared too, unless `"accepted_calls"` says why they may differ.

`tools/academy_parity.py`, run the same way, compares the translation workers, `translate-academy`
and `academy-backup`, which the scenarios cannot reach.

`tools/parity/<slice>.tsv` maps each Python test (`tests/unit/test_x.py::test_y`) to the Rust test
that covers it (`crate::file::test`), or to `n/a: <reason>` when it tested Python itself.
