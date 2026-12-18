#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-env-std
//!
//! The blocking std host of the [io-env] requests: [`EnvHostStd`], the env
//! module of an [io-free] application's catalogue, answering io-env's
//! [`Env`] group: [`EnvGet`] with the process's environment,
//! [`EnvHostnameGet`] with the host's name and [`EnvPidGet`] with the
//! process's id.
//!
//! The crate root is the module an application names in its catalogue: it
//! exports [`Module`] and [`Slot`], so a line reads
//!
//! ```rust,ignore
//! use io_free::app;
//!
//! app! {
//!     env: io_env_std;
//! }
//! ```
//!
//! ## Values
//!
//! A variable unset is answered `Ok(None)`, one set to a value that is not
//! valid Unicode [`EnvGetError::NotUnicode`], so a coroutine tells the two
//! apart.
//!
//! The host's name is the system's (`gethostname`), an empty one when it
//! is not valid Unicode; the process's id is [`std::process::id`]. Both
//! are read at each request.
//!
//! ## Other hosts
//!
//! Reading the environment needs no runtime: a host of another runtime
//! reads it through [`EnvHostStd::get`], [`EnvHostStd::hostname`] and
//! [`EnvHostStd::pid`]. An application, or a test, answering from its
//! configuration names its own module instead.
//!
//! [io-env]: https://docs.rs/io-env
//! [io-free]: https://docs.rs/io-free

use std::{
    env::{self, VarError},
    process,
};

use gethostname::gethostname;
use io_env::{Env, EnvGet, EnvGetError, EnvHostnameGet, EnvIo, EnvPidGet, EnvSlot, EnvYield};
use io_free::{
    app::{self, Serve},
    buffer::HostBuffers,
    pump::Answer,
    vocab::Yields,
};
use log::trace;

/// Reads the environment variables, the host's name and the id of the
/// process.
#[derive(Clone, Copy, Debug, Default)]
pub struct EnvHostStd;

impl EnvHostStd {
    /// The value of `name`, `None` when unset, failing when it is not valid
    /// Unicode.
    pub fn get(&self, name: &str) -> Result<Option<String>, EnvGetError> {
        trace!("read environment variable {name}");

        match env::var(name) {
            Ok(value) => Ok(Some(value)),
            Err(VarError::NotPresent) => Ok(None),
            Err(VarError::NotUnicode(_)) => Err(EnvGetError::NotUnicode),
        }
    }

    /// The host's name, empty when it is not valid Unicode.
    pub fn hostname(&self) -> String {
        trace!("read host name");
        gethostname().into_string().unwrap_or_default()
    }

    /// The id of the current process.
    pub fn pid(&self) -> u32 {
        process::id()
    }
}

/// Built from nothing.
impl app::Module<'_> for EnvHostStd {
    type Vocab = Env;
    type View = ();

    fn new((): ()) -> Self {
        Self
    }
}

/// Serves io-env's [`Env`] group with [`EnvHostStd::get`],
/// [`EnvHostStd::hostname`] and [`EnvHostStd::pid`].
impl<V: EnvIo> Serve<Env, V> for EnvHostStd {
    fn serve<B: HostBuffers>(&mut self, ask: EnvYield, answer: Answer<'_, V, B>) {
        match ask {
            EnvYield::Get(name) => answer.reply(<V as Yields<EnvGet>>::reply(self.get(&name))),
            EnvYield::HostnameGet(()) => {
                answer.reply(<V as Yields<EnvHostnameGet>>::reply(self.hostname()));
            }
            EnvYield::PidGet(()) => answer.reply(<V as Yields<EnvPidGet>>::reply(self.pid())),
        }
    }
}

/// The module `app!` reads.
pub type Module<'a> = EnvHostStd;

/// Its slot.
pub type Slot = EnvSlot;
