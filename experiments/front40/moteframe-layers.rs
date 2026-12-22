// SPDX-License-Identifier: MIT
// Append to crates/moteframe-ui/tests/damage.rs in the isolated source tree.
#[test]
fn os007_repaint_erased_pixels_reaches_display_bus() {
    use moteframe_core::{DelayMs, DisplayBus};
    use moteframe_display::DcsDisplay;
    use moteframe_ui::{DirtyRegion, repaint};

    #[derive(Default)]
    struct RecordingBus {
        commands: Vec<(u8, Vec<u8>)>,
        payloads: Vec<Vec<u8>>,
    }

    impl DisplayBus for RecordingBus {
        type Error = ();

        fn command(&mut self, command: u8, data: &[u8]) -> Result<(), ()> {
            self.commands.push((command, data.to_vec()));
            Ok(())
        }

        fn pixels(&mut self, data: &[u8]) -> Result<(), ()> {
            self.payloads.push(data.to_vec());
            Ok(())
        }
    }

    struct FakeDelay;
    impl DelayMs for FakeDelay {
        fn delay_ms(&mut self, _: u16) {}
    }

    let dimensions = Dimensions::new(8, 6);
    let background = Rgb565::new(0, 0, 0);
    let mut scratch = [background; 16];
    let old = |tile: &mut moteframe_ui::Tile<'_, Rgb565>| {
        tile.fill_solid(
            &Rectangle::new(Point::new(1, 2), Size::new(6, 2)),
            Rgb565::new(31, 0, 0),
        )
    };
    let new = |tile: &mut moteframe_ui::Tile<'_, Rgb565>| {
        tile.fill_solid(
            &Rectangle::new(Point::new(1, 2), Size::new(2, 2)),
            Rgb565::new(31, 0, 0),
        )
    };

    let damage = damage_cooperative(dimensions, &mut scratch, background, old, new, || {
        Ok::<(), ()>(())
    })
    .unwrap()
    .expect("scene changed");
    assert_eq!(damage, Rect::new(3, 2, 4, 2));

    let mut dirty = DirtyRegion::new(dimensions);
    dirty.invalidate(Rectangle::new(
        Point::new(i32::from(damage.x), i32::from(damage.y)),
        Size::new(u32::from(damage.width), u32::from(damage.height)),
    ));
    let mut display = DcsDisplay::new(RecordingBus::default(), dimensions, (0, 0));
    display.initialize(&[], &mut FakeDelay).unwrap();
    repaint(&mut display, &mut dirty, &mut scratch, background, new).unwrap();

    let bus = display.into_bus();
    println!("damage: {damage:?}");
    println!("panel commands: {:?}", bus.commands);
    println!("pixel payloads: {:?}", bus.payloads);

    assert!(dirty.pending().is_none());
    assert_eq!(
        bus.commands,
        [
            (0x2a, vec![0, 3, 0, 6]),
            (0x2b, vec![0, 2, 0, 2]),
            (0x2c, vec![]),
            (0x2b, vec![0, 3, 0, 3]),
            (0x2c, vec![]),
        ]
    );
    assert_eq!(bus.payloads, [vec![0; 8], vec![0; 8]]);
}
