#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-env-std
//!
//! The blocking std host of the [io-env] request: [`EnvHostStd`], the env
//! module of an [io-free] application's catalogue, answering [`EnvGet`]
//! with the process's environment.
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
//! ## Other hosts
//!
//! Reading the environment needs no runtime: a host of another runtime
//! reads it through [`EnvHostStd::get`]. An application, or a test,
//! answering from its configuration names its own module instead.
//!
//! [io-env]: https://docs.rs/io-env
//! [io-free]: https://docs.rs/io-free

use std::env::{self, VarError};

use io_env::{EnvGet, EnvGetError, EnvSlot};
use io_free::{
    app::{self, Serve},
    buffer::HostBuffers,
    pump::Answer,
    vocab::Yields,
};
use log::trace;

/// Reads the environment variables of the process.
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
}

/// Built from nothing.
impl app::Module<'_> for EnvHostStd {
    type Vocab = EnvGet;
    type View = ();

    fn new((): ()) -> Self {
        Self
    }
}

/// Serves [`EnvGet`] with [`EnvHostStd::get`].
impl<V: Yields<EnvGet>> Serve<EnvGet, V> for EnvHostStd {
    fn serve<B: HostBuffers>(&mut self, name: String, answer: Answer<'_, V, B>) {
        answer.reply(V::reply(self.get(&name)));
    }
}

/// The module `app!` reads.
pub type Module<'a> = EnvHostStd;

/// Its slot.
pub type Slot = EnvSlot;
