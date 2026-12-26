# Signal Garden

A tiny Rust and Macroquad game you can use as a starting point for a pixel game. Steer the mint creature with the arrow keys, collect gold sparks and press R to reset.

![Signal Garden: the mint creature next to a gold spark](screenshots/play.png)

## Run it

Install stable Rust with [rustup](https://rustup.rs/). Windows builds need the MSVC C++ build tools and Windows SDK.

```sh
cargo run --locked --release
```

## Change it

The board has 30 columns and 14 rows. Edit Game::goal to change the pickup pattern or Game::step to add walls and scoring rules. The simulation advances every 80 ms. The 320 × 180 render target uses nearest-neighbor filtering and integer scaling when the window is large enough.

## Check your changes

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

GitHub Actions runs these checks on Windows and uploads a release executable as a workflow artifact.
