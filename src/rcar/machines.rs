//! The boards the `dev-rcar` family ships (`docs/split/design.md` §5, A5):
//! their descriptions, compiled in, and what registering them adds to a
//! [`Catalog`] — each board under its own
//! `machine-*` feature, with the families its description names.

// Every board is optional; a build with none still compiles this module.
#[allow(unused_imports)]
use rsemu_core::machine::{BuiltinImage, Catalog, CatalogEntry};

/// The Aisin navigation computer in a Toyota Alphard: a Renesas R-Car Gen1
/// (Cortex-A9 MPCore) board whose 8 MiB NOR boots U-Boot, a Linux 2.6.35
/// kernel and a CramFS recovery root. The `flash` slot takes a dump of that
/// NOR; `docs/platforms/alphard-navi.md` records what runs and what does not.
#[cfg(feature = "machine-alphard-navi")]
#[cfg_attr(docsrs, doc(cfg(feature = "machine-alphard-navi")))]
pub static ALPHARD_NAVI: CatalogEntry = CatalogEntry {
    name: "alphard-navi",
    summary: "Toyota Alphard nav computer: R-Car Gen1 Cortex-A9, U-Boot + Linux 2.6.35 from NOR",
    media: &["flash", "kwi"],
    source: include_str!("../../machines/alphard-navi.machine"),
};

/// Add this family's boards, chip templates and built-in images to `c`, and
/// register the families the boards' descriptions name.
///
/// # Errors
///
/// If a board or template of the same name and different text is already in
/// the catalog, or registering a family fails.
#[allow(unused_variables)]
pub(crate) fn register(c: &mut Catalog) -> rsemu_core::Result<()> {
    #[cfg(feature = "machine-alphard-navi")]
    {
        rsemu_cpu_arm::register(c)?;
        rsemu_cpu_sh4a::register(c)?;
        rsemu_dev_periph::register(c)?;
        rsemu_dev_platform::register(c)?;
        rsemu_dev_storage::register(c)?;
        c.add_machine(&ALPHARD_NAVI)?;
    }
    Ok(())
}
