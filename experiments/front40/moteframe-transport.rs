// SPDX-License-Identifier: MIT
// Append to crates/moteframe-display/tests/shared.rs in the isolated source tree.
#[test]
fn os006_dedicated_and_shared_command() {
    struct DedicatedBus(Log);
    impl moteframe_core::SpiWrite for DedicatedBus {
        type Error = ();

        fn write(&mut self, bytes: &[u8]) -> Result<(), ()> {
            self.0.borrow_mut().push(format!("bytes{bytes:?}"));
            Ok(())
        }
    }

    let log = Rc::default();
    let pending = Rc::new(Cell::new(false));
    let mut dedicated = moteframe_display::SpiPanelBus::new(
        DedicatedBus(Rc::clone(&log)),
        Pin(log.clone(), "cs", pending.clone()),
        Pin(log.clone(), "dc", pending.clone()),
    );
    dedicated
        .command(0x3a, &[5])
        .unwrap_or_else(|error| panic!("{error:?}"));
    let dedicated_events = std::mem::take(&mut *log.borrow_mut());

    let shared = SharedBus::new(Bus(Rc::clone(&log), pending.clone()), Delay);
    let device = shared
        .device(Pin(log.clone(), "cs", pending.clone()))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let mut display = SharedPanelBus::new(device, Pin(log.clone(), "dc", pending));
    log.borrow_mut().clear();
    display
        .command(0x3a, &[5])
        .unwrap_or_else(|error| panic!("{error:?}"));
    let shared_events = log.borrow();

    println!("dedicated: {dedicated_events:?}");
    println!("shared: {shared_events:?}");
    assert_eq!(
        dedicated_events,
        [
            "dc=false",
            "cs=false",
            "bytes[58]",
            "dc=true",
            "bytes[5]",
            "cs=true"
        ]
    );
    assert_eq!(
        shared_events.as_slice(),
        [
            "cs=false",
            "dc=false",
            "bytes[58]",
            "flush",
            "dc=true",
            "bytes[5]",
            "flush",
            "cs=true"
        ]
    );
}
