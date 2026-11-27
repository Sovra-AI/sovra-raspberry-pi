//! Writes the pre-drawn pinout pictures that ship with the `show-pi-pins` skill:
//! `cargo run --example gen_pinouts`. `tests/pinouts.rs` fails when they are stale.

use std::path::Path;

use anyhow::Context as _;

fn main() -> anyhow::Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(sovra_pi::pinout::SKILL_PINOUTS);
    std::fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let files = sovra_pi::pinout::skill_files();
    let wanted: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    for entry in std::fs::read_dir(&folder)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if path.extension().is_some_and(|extension| extension == "svg") && !wanted.contains(&name) {
            std::fs::remove_file(&path).with_context(|| format!("removing {}", path.display()))?;
        }
    }
    for (name, svg) in &files {
        let path = folder.join(name);
        std::fs::write(&path, svg).with_context(|| format!("writing {}", path.display()))?;
    }
    tracing::info!(count = files.len(), folder = %folder.display(), "wrote pinouts");
    Ok(())
}
