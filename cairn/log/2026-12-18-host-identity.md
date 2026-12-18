---
cairn: log
change: host-identity
landed: 2026-12-18
---

# The host's identity is answered

io-env's new `EnvHostnameGet` and `EnvPidGet` requests and its `Env` group (io-env cairn/log/2026-12-18-host-identity.md, after the owner's ruling of 2026-12-18 in io-free cairn/changes/family-migration/proposal.md) are answered here. No change folder: the ruling is the owner's, recorded in io-free.

- `EnvHostStd::hostname` reads `gethostname().into_string().unwrap_or_default()`, io-maildir's exact expression (io-maildir src/entry.rs), so Maildir file names do not change once io-maildir asks the request; `EnvHostStd::pid` reads `std::process::id()`.
- The module's vocabulary goes from `EnvGet` to io-env's `Env` group, served under `EnvIo`. A catalogue's `AppYield::env` now holds an `EnvYield`: tests/env.rs's gated catalogue matches `EnvYield::Get` and `EnvOutput::Get`.
- New dependency: gethostname 1 (`default-features = false`, as io-maildir), bringing rustix on unix and windows-sys on Windows; cargo-deny's licenses, bans and sources pass.
- Cargo.toml patches io-env by path (`../io-env`) until io-env's commit is pushed; the relock then goes back to the git pin.
- Tests: tests/env.rs gains the_name_and_the_pid_read_as_the_system_has_them (non-empty, equal to `gethostname`'s and on Linux to /proc/sys/kernel/hostname, the pid equal to `std::process::id()`) and a_coroutine_reads_the_name_and_the_pid_through_the_module (an `app!` run).

Counts per binary, before and after: lib 0 to 0, env 5 to 7, readme 1 to 1.
