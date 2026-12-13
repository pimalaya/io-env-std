---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free-hosts' env module (io-free-hosts 94a82b2, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`, `io-<id>-std` being the blocking one and the base of the others. This is the env domain's std host, answering io-env.

The host came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free_hosts::env::std` became the crate root, `io_env_std`, exporting `Module<'a>` and `Slot`; the request is io-env's (`io_env::*` for `io_free::env::*`);
- `Slot` names io-env's `EnvSlot`, where it named `io_free::slot::Env`;
- no cargo feature: the `env` and `std` features of io-free-hosts are the crate itself.

io-free-hosts' tests/env.rs came over (2 tests), its variable names prefixed `IO_ENV_STD_`.

Capabilities recorded: env.
