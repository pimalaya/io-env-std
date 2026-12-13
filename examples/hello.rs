//! # Hello
//!
//! A coroutine greeting the user the environment names, run on an
//! application whose env module is io-env-std's. README.md shows this file
//! as is.

use io_env::{EnvAsk, EnvGet};
use io_free::{app, io::Io, run::Run, vocab::Yields};

/// The protocol: no environment of its own, only requests.
async fn greet<V: Yields<EnvGet>>(io: Io<V>) -> String {
    let user = io.env_get("USER".into()).await.ok().flatten();
    format!("hello {}", user.as_deref().unwrap_or("stranger"))
}

app! {
    env: io_env_std;
}

fn main() {
    let mut app = App::new(&());
    println!("{}", app.run(greet));
}
