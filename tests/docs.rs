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
    assert_readme_copy(&readme);
    assert_skill_copy();
    assert_readme_families_match_catalog(&readme);
    assert_readme_jobs_match_skill_titles(&readme);
    assert_docs_avoid_unshipped_hardware(&readme);
}

fn assert_readme_copy(readme: &str) {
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
}

fn assert_skill_copy() {
    let skill_docs: &[(&str, &str, &[&str])] = &[
        (
            "setup",
            "skills/set-up-a-raspberry-pi/SKILL.md",
            &[
                "Pi computers",
                "Pi Zero",
                "Keyboard computers",
                "Compute Modules",
                "26-pin",
                "500+",
                "USB",
                "carrier",
            ],
        ),
        (
            "pin",
            "skills/show-pi-pins/SKILL.md",
            &["Compute Modules", "500+", "26-pin", "carrier"],
        ),
        (
            "hardware",
            "skills/test-my-pi-hardware/SKILL.md",
            &["40-pin", "26-pin", "Compute Module", "revision 1", "Pico"],
        ),
        (
            "build",
            "skills/build-for-my-pi/SKILL.md",
            &["Compute Module", "network", "USB", "Pico"],
        ),
        (
            "pico",
            "skills/set-up-a-pico/SKILL.md",
            &["fitted headers", "USB", "Pico 2 W with headers"],
        ),
        (
            "health",
            "skills/check-on-my-pi/SKILL.md",
            &["Compute Module", "USB"],
        ),
        (
            "project",
            "skills/test-a-pi-project/SKILL.md",
            &["Compute Module", "USB"],
        ),
        (
            "disconnect",
            "skills/uninstall-plugin/SKILL.md",
            &["Compute Module", "Pico"],
        ),
        (
            "install",
            "skills/set-up-a-raspberry-pi/install-sovra-pi.md",
            &["500+", "Compute Module"],
        ),
    ];
    for (label, path, phrases) in skill_docs {
        assert_contains_all(label, &read(path), phrases);
    }

    let changelog = read("CHANGELOG.md");
    assert_contains_all(
        "changelog",
        &changelog,
        &["## [Unreleased]", "Pi computers", "disconnect"],
    );
}

fn assert_contains_all(label: &str, text: &str, phrases: &[&str]) {
    for phrase in phrases {
        assert!(text.contains(phrase), "{label} missing {phrase}");
    }
}

fn assert_readme_families_match_catalog(readme: &str) {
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
}

fn assert_readme_jobs_match_skill_titles(readme: &str) {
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
}

fn assert_docs_avoid_unshipped_hardware(readme: &str) {
    let docs = [
        readme.to_owned(),
        read("skills/set-up-a-raspberry-pi/SKILL.md"),
        read("skills/show-pi-pins/SKILL.md"),
        read("skills/test-my-pi-hardware/SKILL.md"),
        read("skills/build-for-my-pi/SKILL.md"),
        read("skills/set-up-a-pico/SKILL.md"),
        read("skills/check-on-my-pi/SKILL.md"),
        read("skills/test-a-pi-project/SKILL.md"),
        read("skills/uninstall-plugin/SKILL.md"),
        read("skills/set-up-a-raspberry-pi/install-sovra-pi.md"),
        read("CHANGELOG.md"),
    ];
    for document in &docs {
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
