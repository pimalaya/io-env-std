//! # Env
//!
//! `io_env_std` as the env module of a catalogue: the process's variables,
//! an unset one answered `None`, one that is not valid Unicode failing
//! while the run goes on, a catalogue built from any configuration, and
//! lines following their `#[cfg]`.

use std::env;

use io_env::EnvAsk;
use io_free::{app, run::Run};

app! {
    env: io_env_std;
}

/// One catalogue whose lines follow their `#[cfg]`: the environment always
/// on, the notifications always off, their path naming no module, as a
/// feature's crate left out of a build.
mod gated {
    use io_env::EnvGetError;
    use io_free::app;

    app! {
        #[cfg(all())]
        env: io_env_std;
        #[cfg(any())]
        notify: crate::unbuilt;
    }

    /// Takes apart what the catalogue generated with exhaustive patterns: a
    /// field or a variant of the line gated out breaks them.
    pub fn left(
        modules: AppModules<'_>,
        ask: AppYield,
        output: AppOutput<'_>,
    ) -> Result<usize, EnvGetError> {
        let AppModules {
            env: _,
            lifetime: _,
        } = modules;

        let ask = match ask {
            AppYield::env(name) => name.len(),
        };

        let output = match output {
            AppOutput::env(value) => value?.map_or(0, |value| value.len()),
        };

        Ok(ask + output)
    }
}

#[test]
fn a_variable_reads_as_the_process_has_it() {
    let mut app = App::new(&());

    let path = app.run(|io| io.env_get("PATH".into()));
    let unset = app.run(|io| io.env_get("IO_ENV_STD_SURELY_UNSET".into()));

    assert_eq!(path, Ok(env::var("PATH").ok()));
    assert_eq!(unset, Ok(None));
}

/// A catalogue whose modules all build from nothing builds from any
/// configuration, its own type unknown to them.
#[test]
fn a_catalogue_borrowing_nothing_builds_from_any_configuration() {
    struct Settings {
        name: &'static str,
    }

    let settings = Settings {
        name: "IO_ENV_STD_SURELY_UNSET",
    };

    let mut from_settings = App::new(&settings);
    let mut from_text = App::new("any configuration");

    let unset = from_settings.run(|io| io.env_get(settings.name.into()));
    let path = from_text.run(|io| io.env_get("PATH".into()));

    assert_eq!(unset, Ok(None));
    assert_eq!(path, Ok(env::var("PATH").ok()));
}

/// The line on is a module like any other; the line off adds no field and
/// no variant, and the `App` builds without its view.
#[test]
fn a_catalogue_line_follows_its_cfg() {
    let mut app = gated::App::new(&());

    let path = app.run(|io| io.env_get("PATH".into()));
    assert_eq!(path, Ok(env::var("PATH").ok()));

    let ask = gated::AppYield::env(String::from("HOME"));
    let output = gated::AppOutput::env(Ok(Some(String::from("/root"))));
    assert_eq!(gated::left(app.modules, ask, output), Ok(9));
}

/// Set, to a value that is not UTF-8, in the child process the test runs
/// in.
#[cfg(unix)]
const ENV_NOT_UNICODE: &str = "IO_ENV_STD_ENV_NOT_UNICODE";

/// Runs `test` again in a child process holding [`ENV_NOT_UNICODE`], and
/// asserts it passed there. False in the child, which goes on with the
/// test.
#[cfg(unix)]
fn passed_in_a_child(test: &str) -> bool {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, process::Command};

    if env::var_os(ENV_NOT_UNICODE).is_some() {
        return false;
    }

    let output = Command::new(env::current_exe().unwrap())
        .args([test, "--exact", "--test-threads=1"])
        .env(
            ENV_NOT_UNICODE,
            OsStr::from_bytes(b"socks5://al\xffice@host"),
        )
        .output()
        .unwrap();

    let shown = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{test} failed in its child:\n{shown}"
    );

    true
}

/// A value that is not valid Unicode fails, told from an unset variable.
/// The test runs again in a child process holding such a variable.
#[cfg(unix)]
#[test]
fn a_variable_not_unicode_fails() {
    use io_env::EnvGetError;

    if passed_in_a_child("a_variable_not_unicode_fails") {
        return;
    }

    let mut app = App::new(&());
    let value = app.run(|io| io.env_get(ENV_NOT_UNICODE.into()));

    assert_eq!(value, Err(EnvGetError::NotUnicode));
}

/// A request failing in a run leaves the coroutine going: its next request
/// is answered by the module in the same run.
#[cfg(unix)]
#[test]
fn a_failed_request_and_the_coroutine_goes_on() {
    use io_env::EnvGetError;

    if passed_in_a_child("a_failed_request_and_the_coroutine_goes_on") {
        return;
    }

    let mut app = App::new(&());

    let (failed, after) = app.run(|io| async move {
        let failed = io.env_get(ENV_NOT_UNICODE.into()).await;
        let after = io.env_get("PATH".into()).await;
        (failed, after)
    });

    assert_eq!(failed, Err(EnvGetError::NotUnicode));
    assert_eq!(after, Ok(env::var("PATH").ok()));
}
