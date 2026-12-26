# Contributing

Keep query parameters separate from SQL text, expose transaction behavior explicitly, and add boundary tests. Do not claim unsupported database capabilities. Preserve the CPython-independent Hertz runtime invariant.

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
