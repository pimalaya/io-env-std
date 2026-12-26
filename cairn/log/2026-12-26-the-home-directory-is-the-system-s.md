---
cairn: log
change: the-home-directory-is-the-system-s
landed: 2026-12-26
---

# The home directory is the system's

io-env's change the-home-directory-is-asked, on std: `HOME` first, then the user's entry in the password database, as the releases of the applications read it through the dirs crate.

Capabilities touched: env.
