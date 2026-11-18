//! menger's binary. DIST-26: the program is the library's (`menger::cli`);
//! which menger it is — with login or without — is this build's
//! (`--features login`), said once here.

#[tokio::main]
async fn main() {
    menger::cli::main(menger::cli::Build::this()).await
}
