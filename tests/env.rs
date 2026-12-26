//! # Env
//!
//! `io_env_std` as the env module of a catalogue: the process's variables,
//! an unset one answered `None`, one that is not valid Unicode failing
//! while the run goes on, the user's home directory, the host's name and
//! the process's id, a catalogue built from any configuration, and lines
//! following their `#[cfg]`.

use std::{env, process};

use io_env::{EnvAsk, EnvOutput, EnvYield};
use io_env_std::EnvHostStd;
use io_free::{app, run::Run};

app! {
    env: io_env_std;
}

/// One catalogue whose lines follow their `#[cfg]`: the environment always
/// on, the notifications always off, their path naming no module, as a
/// feature's crate left out of a build.
mod gated {
    use io_env::{EnvGetError, EnvOutput, EnvYield};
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
            events: _,
            lifetime: _,
        } = modules;

        let ask = match ask {
            AppYield::env(EnvYield::Get(name)) => name.len(),
            AppYield::env(_) => 0,
        };

        let output = match output {
            AppOutput::env(EnvOutput::Get(value)) => value?.map_or(0, |value| value.len()),
            AppOutput::env(_) => 0,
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

/// The host's name is the system's, as io-maildir read it before the
/// request (`gethostname`, empty when not Unicode), and on Linux the
/// kernel's; the process's id is this test's.
#[test]
fn the_name_and_the_pid_read_as_the_system_has_them() {
    let host = EnvHostStd;
    let hostname = host.hostname();

    assert!(!hostname.is_empty());
    assert_eq!(
        hostname,
        gethostname::gethostname().into_string().unwrap_or_default()
    );
    assert_eq!(host.pid(), process::id());

    #[cfg(target_os = "linux")]
    {
        let kernel = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap();
        assert_eq!(hostname, kernel.trim_end());
    }
}

/// A coroutine asks the name and the id through the catalogue, as it asks
/// a variable.
#[test]
fn a_coroutine_reads_the_name_and_the_pid_through_the_module() {
    let mut app = App::new(&());

    let (hostname, pid, path) = app.run(|io| async move {
        let hostname = io.env_hostname_get().await;
        let pid = io.env_pid_get().await;
        let path = io.env_get("PATH".into()).await;
        (hostname, pid, path)
    });

    assert_eq!(hostname, EnvHostStd.hostname());
    assert_eq!(pid, process::id());
    assert_eq!(path, Ok(env::var("PATH").ok()));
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

    let ask = gated::AppYield::env(EnvYield::Get(String::from("HOME")));
    let output = gated::AppOutput::env(EnvOutput::Get(Ok(Some(String::from("/root")))));
    assert_eq!(gated::left(app.modules, ask, output), Ok(9));
}

/// The home directory is the variable's, else, that one unset, the one the
/// system holds for the user, and never an empty one. The test runs again
/// in a child process for each.
#[cfg(unix)]
#[test]
fn the_home_is_the_variable_s_else_the_system_s() {
    use std::process::Command;

    const TEST: &str = "the_home_is_the_variable_s_else_the_system_s";
    const CHILD: &str = "IO_ENV_STD_HOME_CHILD";

    if env::var_os(CHILD).is_none() {
        for home in [Some("/home/alice"), Some(""), None] {
            let mut child = Command::new(env::current_exe().unwrap());
            child.args([TEST, "--exact"]).env(CHILD, "");
            child
                .env_remove("HOME")
                .envs(home.map(|home| ("HOME", home)));

            let output = child.output().unwrap();
            let shown = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success(), "HOME {home:?}:\n{shown}");
        }

        return;
    }

    let mut app = App::new(&());
    let home = app.run(|io| io.env_home_get()).unwrap();

    match env::var("HOME").as_deref() {
        Ok("") => assert_ne!(home.as_deref(), Some("")),
        Ok(named) => assert_eq!(home.as_deref(), Some(named)),
        Err(_) => assert!(home.unwrap().starts_with('/')),
    }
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
