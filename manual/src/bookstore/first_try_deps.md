# First Try - Rust Dependencies

Supply chain attacks are becoming a common problem, as are CVEs (Common Vulnerabilities and Exposures). LLMs also have a habit of picking
old versions of dependencies - dependencies that were common at the time of training, rather than new releases.

You also want to mitigate against bloat; picking dependencies that match other dependencies, avoiding unncessary feature flags, and keeping
your surface area as small as possible.

Finally, you probably also have some requirements from your legal department. For example, a lot of companies avoid code licensed under the
AGPLv3 or GPL licenses because of their viral nature.

## Dependencies

The LLM has included quite a few dependencies in `Cargo.toml`:

```toml
[dependencies]
argon2 = "0.5.3"
askama = "0.14.0"
axum = { version = "0.8.8", features = ["form", "macros"] }
axum-extra = { version = "0.10.3", features = ["cookie"] }
chrono = { version = "0.4.41", default-features = false, features = ["clock", "serde"] }
dotenvy = "0.15.7"
jsonwebtoken = "9.3.1"
rand_core = { version = "0.6.4", features = ["getrandom"] }
serde = { version = "1.0.228", features = ["derive"] }
serde_json = "1.0.145"
sqlx = { version = "0.8.6", features = ["runtime-tokio-rustls", "sqlite", "migrate", "macros"] }
thiserror = "2.0.17"
time = "0.3.47"
tokio = { version = "1.48.0", features = ["full"] }
tower = { version = "0.5.2", features = ["util"] }
tower-http = { version = "0.6.6", features = ["trace"] }
tracing = "0.1.41"
tracing-subscriber = { version = "0.3.20", features = ["env-filter"] }
uuid = { version = "1.18.1", features = ["serde", "v4"] }
```

These generally look reasonable. Notice that the LLM has specified *exact* versions, down to the point release. Most of these
are current (as of the class release). You can check with:

```bash
cargo update -n --verbose
```

This reveals a few older crates:
```
   Unchanged askama v0.14.0 (available: v0.15.6)
   Unchanged axum-extra v0.10.3 (available: v0.12.5)
   Unchanged generic-array v0.14.7 (available: v0.14.9)
   Unchanged jsonwebtoken v9.3.1 (available: v10.3.0)
   Unchanged matchit v0.8.4 (available: v0.8.6)
   Unchanged rand_core v0.6.4 (available: v0.10.0)
```

So how secure are we? Let's try `cargo audit` (run `cargo install cargo-audit` if you don't have it):

```
    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
      Loaded 1023 security advisories (from /home/herbert/.cargo/advisory-db)
    Updating crates.io index
    Scanning Cargo.lock for vulnerabilities (277 crate dependencies)
Crate:     rsa
Version:   0.9.10
Title:     Marvin Attack: potential key recovery through timing sidechannels
Date:      2023-11-22
ID:        RUSTSEC-2023-0071
URL:       https://rustsec.org/advisories/RUSTSEC-2023-0071
Severity:  5.9 (medium)
Solution:  No fixed upgrade is available!
Dependency tree:
rsa 0.9.10
└── sqlx-mysql 0.8.6
    ├── sqlx-macros-core 0.8.6
    │   └── sqlx-macros 0.8.6
    │       └── sqlx 0.8.6
    │           └── bookstore1 0.1.0
    └── sqlx 0.8.6

error: 1 vulnerability found!
```

There's one vulnerability in SQLX - but it only applies to MySQL --- and has no available mitigation. It would be good to codify this check, moving forwards.

Are we *using* all of these dependencies? We can check with `cargo machete` (again, `cargo install machete` to check). No unused dependencies! Yay - but we should definitely be checking for that, too.

Lastly, let's take a look at `cargo tree`. The output is *huge* (lots of dependencies with dependencies). This is one area that an LLM can outperform a human: it takes a *really long time* to dive through looking for duplicate versions.

## Lessons Learned

- Dependencies:
  - Prefer common dependencies listed on `blessed.rs`
  - Use `cargo update -n --verbose` to discover any outdated dependencies.
  - Use `cargo machete` to find any unused dependencies and remove them.
  - Use `cargo bloat` to identify features that are causing executable size bloat, and try to minimize feature flags.
  - Use `cargo audit` to look for CVEs. Unmaintained crates are acceptable, as are CVEs with no mitigation or in paths that the program does not use.
  - Use `cargo tree` to evaluate crate versions and try to normalize crate versions to minimize repeated crate inclusion.
  
