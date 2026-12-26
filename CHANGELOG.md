# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the blocking std host of the io-env request, carved out of io-free-hosts' `env` module: `EnvHostStd` (`get`), serving `EnvGet` with the process's environment, a value that is not valid Unicode answered `EnvGetError::NotUnicode`.

  Paths `io_free_hosts::env::std` become `io_env_std`: the crate root exports `Module<'a>` and `Slot` (`io_env::EnvSlot`), so a catalogue reads `env: io_env_std;`. The crate has no cargo feature.

- Added the host's identity: `EnvHostStd::hostname` answers io-env's `EnvHostnameGet` with `gethostname`, empty when not valid Unicode, and `EnvHostStd::pid` answers `EnvPidGet` with `std::process::id`. The module now serves io-env's `Env` group instead of `EnvGet` alone, so its catalogue's `AppYield::env` holds an `EnvYield`.

- Added `EnvHostStd::home`, answering io-env's `EnvHomeGet` with `std::env::home_dir`: `HOME` (`USERPROFILE` on Windows), else, that one unset, the directory the system holds for the user, never an empty one.
