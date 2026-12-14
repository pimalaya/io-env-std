---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner ruling on Q1 of the proposal (tests/readme.rs, family-wide): open, the test is left as it is.
- [ ] Move readme_shows_the_hello_example as ruled in Q1; delete tests/readme.rs.
- [x] Keep the 2 I tests of tests/env.rs.
- [x] Take over io-free's catalogue tests the env module can carry (family ruling 11), in the moves below.
- [x] Replace the inline-qualified `io_free::app!` of the crate doc by a `use` (GUIDELINES crate-004).
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` default and all features, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, env 2, readme 1) and after (lib 0, env 5, readme 1).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q1 is ruled and carried out.

## Moves (family ruling 11, io-free to this crate)

| From | To |
| --- | --- |
| io-free tests/app.rs a_failed_request_and_the_coroutine_goes_on | tests/env.rs a_failed_request_and_the_coroutine_goes_on (Unix): a variable not Unicode fails, the next request of the same run answered by the module |
| io-free tests/app.rs a_catalogue_borrowing_nothing_builds_from_any_configuration | tests/env.rs a_catalogue_borrowing_nothing_builds_from_any_configuration |
| io-free tests/app.rs a_catalogue_line_follows_its_cfg | tests/env.rs a_catalogue_line_follows_its_cfg: a `#[cfg(all())]` env line and a `#[cfg(any())]` line naming an unbuilt path, the generated types matched exhaustively. io-free's slot probe (the gated vocabulary missing the notify slot, a full one holding it) is not carried: it needs a second real module of another slot here. |
