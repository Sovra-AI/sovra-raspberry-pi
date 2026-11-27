//! The pictures in the `show-pi-pins` skill must be exactly what the generator draws now,
//! and small enough for Sovra to keep them (each under 128 KB).

use std::path::Path;

#[test]
fn skill_pinouts_are_fresh_and_small() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(sovra_pi::pinout::SKILL_PINOUTS);
    let files = sovra_pi::pinout::skill_files();
    let mut total = 0;
    for (name, svg) in &files {
        let saved = std::fs::read_to_string(folder.join(name))
            .unwrap_or_else(|_| panic!("{name} is missing: run cargo run --example gen_pinouts"));
        assert!(
            saved == *svg,
            "{name} is stale: run cargo run --example gen_pinouts"
        );
        assert!(svg.len() < 128 * 1024, "{name}");
        total += svg.len();
    }
    let on_disk = std::fs::read_dir(&folder)
        .expect("folder")
        .filter(|entry| {
            entry
                .as_ref()
                .is_ok_and(|entry| entry.path().extension().is_some_and(|ext| ext == "svg"))
        })
        .count();
    assert_eq!(
        on_disk,
        files.len(),
        "extra pictures: run cargo run --example gen_pinouts"
    );
    // A skill keeps at most 64 files and a plugin 1.5 MB of them.
    assert!(files.len() < 60);
    assert!(total < 1024 * 1024);
    assert!(files.iter().any(|(name, _)| name == "pi-5.svg"));
    assert!(files.iter().any(|(name, _)| name == "pico-w.svg"));
    assert!(files.iter().any(|(name, _)| name == "pi-1-b-p1-rev1.svg"));
}
