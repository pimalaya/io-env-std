---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) carried out here, the change left active on one owner question.

- The 2 tests of tests/env.rs run the module against the process's real environment: integration, kept. The re-run of the test binary in a child holding a variable that is not Unicode became a helper, `passed_in_a_child`, shared by both tests needing it.
- Family ruling 11 moves io-free's catalogue tests to the host crates with their real modules. This crate takes three, in tests/env.rs: a_failed_request_and_the_coroutine_goes_on, a_catalogue_borrowing_nothing_builds_from_any_configuration and a_catalogue_line_follows_its_cfg.
- The crate doc's catalogue example imports `app!` instead of naming `io_free::app!` inline (GUIDELINES crate-004).
- Left for the owner: tests/readme.rs (family-wide question Q1).

Counts per binary, before and after: lib 0 to 0, env 2 to 5, readme 1 to 1. No test disappeared.
