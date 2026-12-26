---
cairn: spec
capability: env
status: current
---

# Env

The blocking env module of an application's catalogue, answering io-env's `Env` group (`EnvGet`, `EnvHomeGet`, `EnvHostnameGet`, `EnvPidGet`) on std. A coroutine reads no environment of its own: one needing a variable (the system's proxy, an XDG path), the host's name or the process's id (a Maildir file name) asks it, and the env module answers. An application, or a test, overrides the module to answer from its configuration.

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

### Requirement: The home directory read for coroutines

`EnvHostStd` SHALL answer `EnvHomeGet` with `std::env::home_dir()`: the variable naming it (`HOME`, `USERPROFILE` on Windows), else, that one unset, the directory the system holds for the user. It SHALL never answer an empty one: `Ok(None)` when there is none, and `EnvGetError::NotUnicode` when it is not valid Unicode. `EnvHostStd::home` SHALL stay public, as `get`.

#### Scenario: No HOME
- GIVEN a process whose environment holds no `HOME`
- WHEN a coroutine run on a catalogue holding `io_env_std` asks `EnvHomeGet`
- THEN it gets the home directory of the user's entry in the password database

### Requirement: The host's identity read for coroutines

`EnvHostStd` SHALL answer `EnvHostnameGet` with `gethostname().into_string().unwrap_or_default()`, the system's host name or an empty one when it is not valid Unicode, so Maildir file names stay what io-maildir wrote before the request, and `EnvPidGet` with `std::process::id()`, both read at each request. `EnvHostStd::hostname` and `EnvHostStd::pid` SHALL stay public, as `get`.

#### Scenario: The name and the id through the catalogue
- GIVEN a coroutine run on a catalogue holding `io_env_std`
- WHEN it asks `EnvHostnameGet` and `EnvPidGet`
- THEN it gets the system's host name, non-empty on a machine having one, and `std::process::id()`

### Requirement: A catalogue module

The crate root SHALL export `Module<'a>`, naming `EnvHostStd`, and `Slot`, naming io-env's `EnvSlot`, so a catalogue reads `env: io_env_std;`, the module built from nothing and serving io-env's `Env` group. The crate SHALL have no cargo feature.

#### Scenario: A catalogue line
- GIVEN an `app!` naming `env: io_env_std;`
- WHEN a coroutine run on its `App` asks `PATH`
- THEN it gets the process's `PATH`
