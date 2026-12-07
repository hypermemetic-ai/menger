//! menger's binary. DIST-26: the program is the library's (`menger::cli`);
//! which menger it is — with login or without — is this build's
//! (`--features login`), said once here.

// glibc keeps what a program frees: at a start 250 MB of the API's
// descriptions, built and let go, stayed menger's, and 590 MB of 840 on prod
// after 40 minutes. jemalloc with a background thread gives freed space back
// within about a second, busy or idle.
#[cfg(all(feature = "jemalloc", target_os = "linux", target_env = "gnu"))]
#[global_allocator]
static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

/// How jemalloc runs, read as the program starts (`_RJEM_MALLOC_CONF` overrides it).
#[cfg(all(feature = "jemalloc", target_os = "linux", target_env = "gnu"))]
#[repr(transparent)]
pub struct Conf(*const u8);
// SAFETY: it points at a static string, never written.
#[cfg(all(feature = "jemalloc", target_os = "linux", target_env = "gnu"))]
unsafe impl Sync for Conf {}
#[cfg(all(feature = "jemalloc", target_os = "linux", target_env = "gnu"))]
#[allow(non_upper_case_globals)]
#[export_name = "_rjem_malloc_conf"]
pub static malloc_conf: Conf = Conf(b"background_thread:true,dirty_decay_ms:1000,muzzy_decay_ms:0,narenas:4\0".as_ptr());

#[tokio::main]
async fn main() {
    menger::cli::main(menger::cli::Build::this()).await
}
