//! DIST-26: the default build's server for the tests — `menger` as it runs
//! built without `login`, whatever this build's features. Built only with
//! `open-bin`, which the tests alone turn on (Cargo.toml); never installed.

#[tokio::main]
async fn main() {
    menger::cli::main(menger::cli::Build::Open).await
}
