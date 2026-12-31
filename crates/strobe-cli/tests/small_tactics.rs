//! The small tactics example: it opens, its files are there, and `strobe check` says nothing.
//! Plans 595 and 596 build the rules, the battles and the screen on top of it, and extend this file.
use strobe_code::tests::{Part, What, run};
use strobe_core::Project;

/// The example, beside the crates.
const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/small-tactics");

fn open() -> Project { Project::open(EXAMPLE).expect("the example opens") }

/// The project loads, and its check runs clean the way the command runs it.
#[test]
fn the_example_opens_and_checks_clean() {
    let project = open();

    // Everything this part makes is in the project.
    let files: Vec<String> = project.list(usize::MAX).into_iter().map(|f| f.path).collect();
    for want in [
        "levels/battle.map.yaml",
        "levels/battle.tiles.csv",
        "data/guns.csv",
        "library/Soldier.clip.yaml",
        "library/Flash.clip.yaml",
        "library/Smoke.clip.yaml",
    ] {
        assert!(files.iter().any(|f| f == want), "{want} is not in the project");
    }

    // The check says nothing.
    let mut what = What::default();
    what.only = Some(Part::Check);
    let tested = run(&project, &what, &mut |_| {});
    let found = tested.check.unwrap_or_default();
    assert!(found.is_empty(), "strobe check found:\n{}", found.iter().map(|f| f.to_string()).collect::<Vec<_>>().join("\n"));
    assert!(tested.ok, "the example has something to mend");
}

/// The map is 11 by 11 and isometric, with two of ours and two enemies on it.
#[test]
fn the_map_is_an_iso_battlefield() {
    let project = open();
    let (map, _) = project.map("levels/battle.map.yaml").expect("the map reads");
    assert_eq!(map.size, [11, 11], "the map is 11 by 11");
    assert_eq!(format!("{:?}", map.view.kind), "Iso", "the map is isometric");
    let soldiers = map.objects.iter().filter(|o| o.clip.as_deref() == Some("library/Soldier.clip.yaml")).count();
    assert_eq!(soldiers, 4, "two of ours and two enemies stand on it");
}

/// The rules, the enemy and the battles pass the way `strobe test` runs them: the check says nothing, the rule tests
/// in logic/ pass, and the play scripts in tests/ play.
#[test]
fn the_rules_and_battles_pass() {
    let project = open();
    let what = What::default();
    let tested = run(&project, &what, &mut |_| {});
    let mut says: Vec<String> = vec![];
    if let Some(found) = &tested.check {
        says.extend(found.iter().map(|f| format!("check: {f}")));
    }
    if let Some(rules) = &tested.rules {
        says.extend(rules.failed.iter().map(|f| format!("{}:{} {}: {}", f.path, f.line, f.name, f.says)));
    }
    if let Some(play) = &tested.play {
        for p in &play.failed {
            says.extend(p.wrong.iter().map(|w| format!("{}:{} {}", w.path, w.line, w.says)));
        }
    }
    assert!(tested.ok, "the tests did not pass:\n{}", says.join("\n"));
}

/// The guns table is there, with a row for each gun the soldier can hold.
#[test]
fn the_guns_table_is_there() {
    let project = open();
    let (text, _) = project.read("data/guns.csv").expect("guns.csv reads");
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    assert_eq!(lines.next(), Some("name,range,damage,chance,shots,sound"));
    let rows: Vec<Vec<&str>> = lines.map(|l| l.split(',').collect()).collect();
    assert_eq!(rows.len(), 4, "four guns, one of them nothing");
    let rifle = rows.iter().find(|r| r[0] == "rifle").expect("a rifle");
    assert_eq!(rifle.as_slice(), ["rifle", "5", "4", "70", "1", ""]);
}
