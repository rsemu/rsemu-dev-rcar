//! Renesas R-Car SoC, PowerVR SGX and the Alphard navigation board for the rsemu emulator.
//!
//! Part of [rsemu](https://github.com/rsemu/rsemu); see its README for the
//! crate map.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Path-preserving imports (rsemu docs/split/design.md §1.1). The code here
// moved out of the rsemu monolith and still names `crate::core::…`,
// `crate::dev::…` and so on; these resolve those paths to the crates that
// hold them now. Transitional: the paths can be rewritten to the direct form
// at leisure.
#[allow(unused_imports)]
use rsemu_bus as bus;
#[allow(unused_imports)]
use rsemu_core as core;
#[allow(unused_imports)]
use rsemu_core::host;
#[allow(unused_imports)]
use rsemu_core::machine;
#[allow(unused_imports)]
pub(crate) mod cpu {
    #[cfg(feature = "rsemu-cpu-arm")]
    pub(crate) use rsemu_cpu_arm as arm;
    #[cfg(feature = "rsemu-cpu-sh4a")]
    pub(crate) use rsemu_cpu_sh4a as sh4a;
}
#[allow(unused_imports)]
pub(crate) mod dev {
    #[cfg(feature = "dev-navi")]
    pub(crate) use crate::navi;
    #[cfg(feature = "dev-rcar")]
    pub(crate) use crate::rcar;
    #[cfg(feature = "dev-sgx")]
    pub(crate) use crate::sgx;
    pub(crate) use rsemu_core::dev::*;
    pub(crate) use rsemu_core::dt::fdt;
    #[cfg(feature = "rsemu-dev-periph")]
    pub(crate) use rsemu_dev_periph as periph;
    #[cfg(feature = "rsemu-dev-periph")]
    pub(crate) use rsemu_dev_periph::*;
    #[cfg(feature = "rsemu-dev-platform")]
    pub(crate) use rsemu_dev_platform as platform;
    #[cfg(feature = "rsemu-dev-platform")]
    pub(crate) use rsemu_dev_platform::*;
    pub(crate) use rsemu_dev_storage as storage;
    pub(crate) use rsemu_dev_storage::*;
}

#[cfg(feature = "dev-rcar")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-rcar")))]
pub mod rcar;

#[cfg(feature = "dev-sgx")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-sgx")))]
pub mod sgx;

#[cfg(feature = "dev-navi")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-navi")))]
pub mod navi;

/// Register every family this crate holds with a
/// [`Catalog`](rsemu_core::machine::Catalog): each module's own `register`,
/// under the feature that compiles it. A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
#[allow(unused_variables)]
pub fn register(c: &mut rsemu_core::machine::Catalog) -> rsemu_core::Result<()> {
    #[cfg(feature = "dev-rcar")]
    rcar::register(c)?;
    #[cfg(feature = "dev-sgx")]
    sgx::register(c)?;
    #[cfg(feature = "dev-navi")]
    navi::register(c)?;
    Ok(())
}
