//! The readme and the skill guides must name the families and jobs that ship.

use std::path::Path;

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("read {}: {error}", full.display()))
}

#[test]
fn readme_and_skills_name_the_shipped_families_and_jobs() {
    let readme = read("README.md");
    for phrase in [
        "Pi computers",
        "Pi Zero",
        "Keyboard computers",
        "Compute Modules",
        "Lite",
        "Pico boards",
        "26-pin",
        "40-pin",
        "USB",
        "Set up my Raspberry Pi",
        "Set up my Pico",
        "Build something for my Raspberry Pi",
        "Test a project on my Raspberry Pi",
        "Test my Raspberry Pi's pins and parts",
        "Show my Raspberry Pi's pins",
        "Check on my Raspberry Pi",
        "Disconnect my Raspberry Pi",
    ] {
        assert!(readme.contains(phrase), "README missing {phrase}");
    }

    let setup = read("skills/set-up-a-raspberry-pi/SKILL.md");
    for phrase in [
        "Pi computers",
        "Pi Zero",
        "Keyboard computers",
        "Compute Modules",
        "26-pin",
        "500+",
        "USB",
        "carrier",
    ] {
        assert!(setup.contains(phrase), "setup skill missing {phrase}");
    }

    let pins = read("skills/show-pi-pins/SKILL.md");
    for phrase in ["Compute Modules", "500+", "26-pin", "carrier"] {
        assert!(pins.contains(phrase), "pin skill missing {phrase}");
    }

    let hardware = read("skills/test-my-pi-hardware/SKILL.md");
    for phrase in ["40-pin", "26-pin", "Compute Module", "revision 1", "Pico"] {
        assert!(hardware.contains(phrase), "hardware skill missing {phrase}");
    }

    let build = read("skills/build-for-my-pi/SKILL.md");
    for phrase in ["Compute Module", "network", "USB", "Pico"] {
        assert!(build.contains(phrase), "build skill missing {phrase}");
    }

    let pico = read("skills/set-up-a-pico/SKILL.md");
    for phrase in ["fitted headers", "USB", "Pico 2 W with headers"] {
        assert!(pico.contains(phrase), "pico skill missing {phrase}");
    }

    let health = read("skills/check-on-my-pi/SKILL.md");
    assert!(health.contains("Compute Module") && health.contains("USB"));

    let project = read("skills/test-a-pi-project/SKILL.md");
    assert!(project.contains("Compute Module") && project.contains("USB"));

    let disconnect = read("skills/uninstall-plugin/SKILL.md");
    assert!(disconnect.contains("Compute Module") && disconnect.contains("Pico"));

    let install = read("skills/set-up-a-raspberry-pi/install-sovra-pi.md");
    assert!(install.contains("500+"));
    assert!(install.contains("Compute Module"));

    let changelog = read("CHANGELOG.md");
    assert!(changelog.contains("## [Unreleased]"));
    assert!(changelog.contains("Pi computers"));
    assert!(changelog.contains("disconnect"));

    let family_labels: std::collections::BTreeSet<_> = sovra_pi::boards::Family::ALL
        .iter()
        .map(|family| family.label())
        .collect();
    for label in &family_labels {
        assert!(readme.contains(label), "README missing family {label}");
    }
    let boards = readme
        .split("## Boards")
        .nth(1)
        .and_then(|rest| rest.split("## What it does").next())
        .expect("boards section");
    for heading in bold_labels(boards) {
        let name = heading.trim_end_matches('.');
        assert!(
            family_labels.contains(name),
            "README names an unshipped family {name}"
        );
    }

    let mut shipped_jobs = std::collections::BTreeSet::new();
    let skills = Path::new(env!("CARGO_MANIFEST_DIR")).join("skills");
    for entry in std::fs::read_dir(&skills).expect("skills") {
        let entry = entry.expect("skill");
        let skill = entry.path().join("SKILL.md");
        if !skill.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&skill).expect("skill text");
        let title = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("sovra-title:"))
            .expect("sovra-title")
            .trim();
        assert!(
            shipped_jobs.insert(title.to_owned()),
            "duplicate job {title}"
        );
    }
    let jobs = readme
        .split("## What it does")
        .nth(1)
        .and_then(|rest| rest.split("## Use it").next())
        .expect("jobs section");
    let mut named = 0;
    for title in bold_labels(jobs) {
        let title = title.trim_end_matches(':').trim();
        assert!(
            shipped_jobs.contains(title),
            "README names an unshipped job {title}"
        );
        named += 1;
    }
    assert_eq!(
        named,
        shipped_jobs.len(),
        "a shipped job is missing from the README"
    );

    for document in [
        &readme,
        &setup,
        &pins,
        &hardware,
        &build,
        &pico,
        &health,
        &project,
        &disconnect,
        &changelog,
    ] {
        for absent in ["BeagleBone", "Arduino", "ESP32", "Raspberry Pi 6"] {
            assert!(!document.contains(absent), "docs name {absent}");
        }
    }
}

fn bold_labels(section: &str) -> impl Iterator<Item = &str> {
    section.lines().filter_map(|line| {
        let rest = line.trim().strip_prefix("- **")?;
        Some(rest.split("**").next().unwrap_or(""))
    })
}
