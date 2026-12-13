---
cairn: spec
capability: env
status: current
---

# Env

The blocking env module of an application's catalogue, answering io-env's `EnvGet` on std. A coroutine reads no environment of its own: one needing a variable (the system's proxy, an XDG path) asks it, and the env module answers. An application, or a test, overrides the module to answer from its configuration.

### Requirement: The environment read for coroutines

`EnvHostStd` SHALL answer `EnvGet` with the process's variable, `Ok(None)` when unset, and `EnvGetError::NotUnicode` when set to a value that is not valid Unicode, so a coroutine tells the two apart. `EnvHostStd::get` SHALL stay public, so a host of another runtime reads the environment through it.

#### Scenario: An unset variable
- GIVEN a variable the process does not have
- WHEN a coroutine run on a catalogue holding `io_env_std` asks it
- THEN it gets `Ok(None)`

#### Scenario: A value that is not valid Unicode
- GIVEN a variable the process has set to bytes that are not UTF-8
- WHEN a coroutine run on a catalogue holding `io_env_std` asks it
- THEN it gets `EnvGetError::NotUnicode`, told from an unset variable

### Requirement: A catalogue module

The crate root SHALL export `Module<'a>`, naming `EnvHostStd`, and `Slot`, naming io-env's `EnvSlot`, so a catalogue reads `env: io_env_std;`, the module built from nothing. The crate SHALL have no cargo feature.

#### Scenario: A catalogue line
- GIVEN an `app!` naming `env: io_env_std;`
- WHEN a coroutine run on its `App` asks `PATH`
- THEN it gets the process's `PATH`
