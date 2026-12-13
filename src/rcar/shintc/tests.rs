use super::pack as pack_request;
use super::*;

fn props() -> Props {
    let mut p = Props::new();
    p.insert(
        "processor",
        rsemu_core::props::Value::Link(rsemu_core::props::Link::new("sh").unwrap()),
    );
    p
}

fn intc(p: &Props) -> (ShIntc, Arc<AtomicU64>) {
    let i = ShIntc::new(p).unwrap();
    let cell = Arc::new(AtomicU64::new(0));
    i.attach_cell(Arc::clone(&cell));
    (i, cell)
}

fn window(i: &ShIntc, at: u64) -> (Window, u64) {
    let base = if at < MASKS_LEN { 0 } else { ENABLES_BASE };
    let w = Window {
        shared: Arc::clone(&i.shared),
        base,
    };
    (w, at - base)
}

fn w(i: &ShIntc, at: u64, v: u32) {
    let (win, off) = window(i, at);
    win.write(off, &v.to_le_bytes(), MemAttrs::DEFAULT).unwrap();
}

fn input(i: &ShIntc, port: &str, high: bool) {
    let pin = i.sink(port, &[]).unwrap();
    pin.sink
        .set_level(WireId(0), pin.line, Level::from_bool(high));
}

#[test]
fn the_mailbox_interrupts_once_unmasked() {
    let (i, cell) = intc(&props());
    input(&i, "iccom", true);
    assert_eq!(cell.load(Ordering::Acquire), 0, "masked out of reset");
    w(&i, MASK_CLEAR, 1 << 23);
    assert_eq!(cell.load(Ordering::Acquire), pack_request(8, 0x6c0));
    input(&i, "iccom", false);
    assert_eq!(cell.load(Ordering::Acquire), 0, "the handler cleared it");
}

#[test]
fn the_mailbox_level_participates_in_arbitration() {
    let mut p = props();
    for invalid in [0u32, 16] {
        p.insert("iccom-level", invalid);
        assert!(ShIntc::new(&p).is_err());
    }
    p.insert("iccom-level", 15u32);
    let (i, cell) = intc(&p);
    w(&i, MASK_CLEAR, (1 << 2) | (1 << 23));
    w(&i, ENABLE_SET, 1 << 14);
    input(&i, "tmu1", true);
    input(&i, "iccom", true);
    assert_eq!(cell.load(Ordering::Acquire), pack_request(15, 0x6c0));
    input(&i, "iccom", false);
    assert_eq!(cell.load(Ordering::Acquire), pack_request(14, 0x520));
}

#[cfg(feature = "machine-alphard-navi")]
#[test]
fn the_navi_passes_the_iccom_override_to_the_sh_controller() {
    use crate::rcar::machines::ALPHARD_NAVI;
    use rsemu_core::machine::{ResolveOptions, resolve_file};

    let options = ResolveOptions::new().with_param("iccom-level", "1");
    let board = resolve_file(ALPHARD_NAVI.name, ALPHARD_NAVI.source, &options).unwrap();
    let obj = board
        .objects
        .iter()
        .find(|o| o.class == CLASS_NAME)
        .unwrap();
    let (i, cell) = intc(&obj.props);
    input(&i, "iccom", true);
    i.reset(ResetKind::Warm);
    assert_eq!(cell.load(Ordering::Acquire), 0);
    w(&i, MASK_CLEAR, 1 << 23);
    assert_eq!(cell.load(Ordering::Acquire), pack_request(1, 0x6c0));
}

#[test]
fn a_timer_channel_needs_its_enable_too() {
    let (i, cell) = intc(&props());
    input(&i, "tmu1", true);
    w(&i, MASK_CLEAR, 1 << 2);
    assert_eq!(cell.load(Ordering::Acquire), 0, "not enabled");
    w(&i, ENABLE_SET, 0x4000);
    assert_eq!(cell.load(Ordering::Acquire), pack_request(14, 0x520));
    // The tick outranks the mailbox.
    w(&i, MASK_CLEAR, 1 << 23);
    input(&i, "iccom", true);
    assert_eq!(cell.load(Ordering::Acquire), pack_request(14, 0x520));
    w(&i, MASK_SET, 1 << 2);
    assert_eq!(cell.load(Ordering::Acquire), pack_request(8, 0x6c0));
}

#[cfg(feature = "cpu-sh4a")]
#[test]
fn requests_pack_as_the_core_unpacks_them() {
    assert_eq!(pack(14, 0x520), rsemu_cpu_sh4a::pack_request(14, 0x520));
}

#[test]
fn the_rest_is_storage() {
    let (i, _) = intc(&props());
    w(&i, 0x34, 0x1414);
    let mut b = [0u8; 4];
    let (win, off) = window(&i, 0x34);
    win.read(off, &mut b, MemAttrs::DEFAULT).unwrap();
    assert_eq!(u32::from_le_bytes(b), 0x1414);
}
