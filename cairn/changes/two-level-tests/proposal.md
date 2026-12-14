---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations, the OS included. This proposal is the inventory; it changes no code.

io-env-std is a host over `std::env`. Both tests of tests/env.rs run the crate's module in an `app!` catalogue against the process's real environment, the non-Unicode one in a child process given such a variable: integration on the OS, kept as is. Only the README check moves.

## Summary

Pure unit tests in src/: 0.

Classified: 3 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 1 | readme.rs 1 |
| H, F, C, O, P, G | 0 | |
| I, integration (the process environment) | 2 | env.rs 2 |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, env 2 (one Unix only), readme 1. After: lib 1, env 2, readme gone.

## Tables

### tests/env.rs (the OS)

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| a_variable_reads_as_the_process_has_it | I | `PATH` as `std::env` has it, an unset name `Ok(None)`, through the catalogue. | keep |
| a_variable_not_unicode_fails | I | Unix: the test binary re-run in a child holding a non-UTF-8 variable, answered `NotUnicode`. | keep |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; question Q1 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. The `app!` catalogue of tests/env.rs (lines 11-13) names the crate's own module.

## Integration gaps

None: the three answers of `EnvHostStd::get` (set, unset, not Unicode) are each crossed on the real environment.

## Questions for the owner

- Q1 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
