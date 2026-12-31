// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Companions and integrations (L2-10, FR-48, ADR-52 to ADR-54): the rail lists the companions of
//! a field, integrations decide which sprouts one opens beside, and a project remembers it.

#![allow(clippy::unwrap_used)]

use std::fs;

use croft_core::companions::{
    CompanionState, Mode, beside, integrations, list, rail, set_integration, set_width, shown,
    toggle,
};
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::StateStore;
use croft_core::sprouts::Sprouts;

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    field: String,
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        Self { root, paths, field }
    }

    fn sprouts(&self) -> Sprouts {
        Sprouts::new(self.paths.clone())
    }

    /// `top` goes before the first table, `tail` after the parts.
    fn sprout(&self, name: &str, top: &str, tail: &str) -> String {
        let folder = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n{top}\n[[parts]]\nid = \"main\"\nrequired = true\n{tail}\n"
            ),
        )
        .unwrap();
        self.sprouts().add_dev(&folder).unwrap();
        self.sprouts().enable(&self.field, &id).unwrap();
        id
    }

    /// A device mirror that provides `devices`, with a companion view.
    fn greenhouse(&self) -> String {
        self.sprout(
            "greenhouse",
            "\n[interfaces]\nprovides = [\"devices@1\"]\n",
            "\n[[contributes.views]]\nid = \"mirror\"\npart = \"main\"\nentry = \"mirror.html\"\n\
             \n[[contributes.companions]]\nid = \"mirror\"\npart = \"main\"\ntitle = \"Devices\"\nview = \"mirror\"\n",
        )
    }

    /// A source-control-like sprout: it provides `devices`, and its companion doesn't open beside
    /// the sprout itself (`besideSelf = false`).
    fn scm(&self) -> String {
        self.sprout(
            "scm",
            "\n[interfaces]\nprovides = [\"devices@1\"]\n",
            "\n[[contributes.views]]\nid = \"changes\"\npart = \"main\"\nentry = \"changes.html\"\n\
             \n[[contributes.companions]]\nid = \"changes\"\npart = \"main\"\ntitle = \"Changes\"\nview = \"changes\"\nbesideSelf = false\n",
        )
    }

    fn wanting(&self, name: &str, key: &str) -> String {
        self.sprout(
            name,
            &format!("\n[interfaces]\n{key} = [\"devices\"]\n"),
            "",
        )
    }
}

#[test]
fn fr_48_the_rail_lists_the_companions_of_the_sprouts_that_are_on_in_the_field() {
    let world = World::new();
    let greenhouse = world.greenhouse();
    world.wanting("tend", "recommends");
    let companions = list(&world.sprouts(), &world.field).unwrap();
    assert_eq!(companions.len(), 1);
    assert_eq!(companions[0].key(), format!("{greenhouse}/mirror"));
    assert_eq!(companions[0].title, "Devices");
    assert_eq!(companions[0].entry, "mirror.html");
    // Off in the field, it's gone from the rail.
    world.sprouts().disable(&world.field, &greenhouse).unwrap();
    assert!(list(&world.sprouts(), &world.field).unwrap().is_empty());
}

#[test]
fn fr_48_an_integration_exists_only_when_both_sprouts_are_on() {
    let world = World::new();
    let greenhouse = world.greenhouse();
    let tend = world.wanting("tend", "recommends");
    let farmhand = world.wanting("farmhand", "requires");
    world.sprout("pollen", "", "");
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let mut pairs: Vec<_> = found
        .iter()
        .map(|i| (i.provider.as_str(), i.partner.as_str(), i.on))
        .collect();
    pairs.sort_unstable();
    assert_eq!(
        pairs,
        [
            (greenhouse.as_str(), farmhand.as_str(), true),
            (greenhouse.as_str(), tend.as_str(), true)
        ]
    );
    // The partner turned off in the field hides its row.
    world.sprouts().disable(&world.field, &tend).unwrap();
    assert_eq!(
        integrations(&world.sprouts(), &world.field).unwrap().len(),
        1
    );
}

#[test]
fn fr_48_an_integration_can_be_turned_off_and_keeps_the_pair() {
    let world = World::new();
    let greenhouse = world.greenhouse();
    let tend = world.wanting("tend", "recommends");
    set_integration(&world.sprouts(), &world.field, &greenhouse, &tend, false).unwrap();
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    assert_eq!(found.len(), 1);
    assert!(!found[0].on);
    assert!(!beside(&found, &greenhouse, &tend));
    set_integration(&world.sprouts(), &world.field, &greenhouse, &tend, true).unwrap();
    assert!(integrations(&world.sprouts(), &world.field).unwrap()[0].on);
}

#[test]
fn fr_48_a_companion_opens_beside_its_partners_and_its_own_sprout_and_not_beside_others() {
    let world = World::new();
    let greenhouse = world.greenhouse();
    let tend = world.wanting("tend", "recommends");
    let pollen = world.sprout("pollen", "", "");
    let companions = list(&world.sprouts(), &world.field).unwrap();
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let state = CompanionState::default();
    let key = format!("{greenhouse}/mirror");
    let showing = |focused: &str| {
        shown(&companions, &found, &state, Some(focused))
            .map(croft_core::companions::Companion::key)
    };
    assert_eq!(showing(&tend).as_deref(), Some(key.as_str()));
    assert_eq!(showing(&greenhouse).as_deref(), Some(key.as_str()));
    assert_eq!(showing(&pollen), None);
}

#[test]
fn fr_48_a_companion_stays_beside_the_work_while_the_focused_sprout_changes() {
    let world = World::new();
    let greenhouse = world.greenhouse();
    let tend = world.wanting("tend", "recommends");
    let farmhand = world.wanting("farmhand", "requires");
    let companions = list(&world.sprouts(), &world.field).unwrap();
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let key = format!("{greenhouse}/mirror");
    let state = CompanionState::default();
    for focused in [&tend, &farmhand, &tend] {
        let now = shown(&companions, &found, &state, Some(focused)).unwrap();
        assert_eq!(now.key(), key, "beside {focused}");
    }
}

#[test]
fn fr_48_the_rail_opens_it_beside_any_sprout_and_keep_open_leaves_it_everywhere() {
    let world = World::new();
    let greenhouse = world.greenhouse();
    let pollen = world.sprout("pollen", "", "");
    let bloom = world.sprout("bloom", "", "");
    let companions = list(&world.sprouts(), &world.field).unwrap();
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let key = format!("{greenhouse}/mirror");
    let mut state = CompanionState::default();

    toggle(&mut state, &companions, &found, Some(&pollen), &key);
    assert!(shown(&companions, &found, &state, Some(&pollen)).is_some());
    // Beside another sprout it closes again, unless it's kept open.
    assert!(shown(&companions, &found, &state, Some(&bloom)).is_none());
    state.keep_open = true;
    assert!(shown(&companions, &found, &state, Some(&bloom)).is_some());

    // Tapping again closes it, and it doesn't open by itself afterwards.
    toggle(&mut state, &companions, &found, Some(&pollen), &key);
    assert!(shown(&companions, &found, &state, Some(&pollen)).is_none());
    assert!(state.dismissed.contains(&key));
    assert!(shown(&companions, &found, &state, Some(&greenhouse)).is_none());
}

#[test]
fn fr_48_a_project_remembers_its_companion() {
    let world = World::new();
    let store = StateStore::new(world.paths.clone());
    let mut project = store.load(&world.field, "p1").unwrap();
    project.companion.open = Some("a/b".into());
    project.companion.keep_open = true;
    project.companion.mode = Mode::Collapsed;
    set_width(&mut project.companion, 5000);
    store.save(&world.field, "p1", &project).unwrap();
    let back = store.load(&world.field, "p1").unwrap().companion;
    assert_eq!(back.open.as_deref(), Some("a/b"));
    assert!(back.keep_open);
    assert_eq!(back.mode, Mode::Collapsed);
    assert_eq!(back.width, Some(800));
    // Another project of the field starts with none.
    assert_eq!(
        store.load(&world.field, "p2").unwrap().companion,
        CompanionState::default()
    );
}

#[test]
fn fr_48_the_rail_gets_the_sprouts_icon_and_none_when_it_has_no_icon() {
    let world = World::new();
    // A sprout with an icon file beside its manifest.
    let with = world.sprout(
        "inked",
        "icon = \"icon.svg\"\n",
        "\n[[contributes.views]]\nid = \"v\"\npart = \"main\"\nentry = \"v.html\"\n\
         \n[[contributes.companions]]\nid = \"c\"\npart = \"main\"\ntitle = \"Inked\"\nview = \"v\"\n",
    );
    fs::write(
        world.root.path().join("inked").join("icon.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
    )
    .unwrap();
    let plain = world.sprout(
        "plain",
        "",
        "\n[[contributes.views]]\nid = \"v\"\npart = \"main\"\nentry = \"v.html\"\n\
         \n[[contributes.companions]]\nid = \"c\"\npart = \"main\"\ntitle = \"Plain\"\nview = \"v\"\n",
    );
    let rail = list(&world.sprouts(), &world.field).unwrap();
    let of = |id: &str| rail.iter().find(|c| c.sprout == id).unwrap();
    assert!(
        of(&with)
            .icon
            .as_deref()
            .is_some_and(|s| s.contains("<svg"))
    );
    assert_eq!(of(&plain).icon, None);
    assert_eq!(of(&plain).icon_art, None);
}

#[test]
fn fr_67_a_companion_can_have_its_own_glyph_for_the_rail() {
    let world = World::new();
    let id = world.sprout(
        "glyphed",
        "icon = \"icon.svg\"\n",
        "\n[[contributes.views]]\nid = \"v\"\npart = \"main\"\nentry = \"v.html\"\n\
         \n[[contributes.companions]]\nid = \"c\"\npart = \"main\"\ntitle = \"G\"\nview = \"v\"\nicon = \"panel.svg\"\n\
         \n[[contributes.companions]]\nid = \"d\"\npart = \"main\"\ntitle = \"D\"\nview = \"v\"\nicon = \"../outside.svg\"\n",
    );
    let dir = world.root.path().join("glyphed");
    fs::write(dir.join("icon.svg"), "<svg id=\"sprout\"/>").unwrap();
    fs::write(dir.join("panel.svg"), "<svg id=\"own\"/>").unwrap();
    fs::write(
        world.root.path().join("outside.svg"),
        "<svg id=\"escape\"/>",
    )
    .unwrap();
    let rail = list(&world.sprouts(), &world.field).unwrap();
    let of = |companion: &str| {
        rail.iter()
            .find(|c| c.sprout == id && c.id == companion)
            .unwrap()
    };
    assert!(of("c").glyph.as_deref().is_some_and(|s| s.contains("own")));
    // Its own glyph can't reach outside the sprout's folder; the sprout's icon is still there.
    assert_eq!(of("d").glyph, None);
    assert!(
        of("d")
            .icon
            .as_deref()
            .is_some_and(|s| s.contains("sprout"))
    );
}

#[test]
fn fr_48_a_companion_can_opt_out_of_opening_beside_its_own_sprout() {
    let world = World::new();
    let scm = world.scm();
    let tend = world.wanting("tend", "recommends");
    let companions = list(&world.sprouts(), &world.field).unwrap();
    assert!(!companions[0].beside_self);
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let state = CompanionState::default();
    // Beside its own sprout nothing opens; beside a partner it still does.
    assert!(shown(&companions, &found, &state, Some(&scm)).is_none());
    assert_eq!(
        shown(&companions, &found, &state, Some(&tend)).map(croft_core::companions::Companion::key),
        Some(format!("{scm}/changes"))
    );
}

#[test]
fn fr_48_the_rail_lists_only_the_companions_that_may_show_beside_the_focused_sprout() {
    let world = World::new();
    let scm = world.scm();
    let tend = world.wanting("tend", "recommends");
    let pollen = world.sprout("pollen", "", "");
    let companions = list(&world.sprouts(), &world.field).unwrap();
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let state = CompanionState::default();
    let keys = |focused: Option<&str>| -> Vec<String> {
        rail(&companions, &found, &state, focused)
            .into_iter()
            .map(croft_core::companions::Companion::key)
            .collect()
    };
    // Beside the sprout the companion belongs to (opted out), and beside one it has no
    // integration with: no rail at all.
    assert!(keys(Some(&scm)).is_empty());
    assert!(keys(Some(&pollen)).is_empty());
    // Beside its partner it is listed.
    assert_eq!(keys(Some(&tend)), [format!("{scm}/changes")]);
    // With nothing focused the rail lists them all.
    assert_eq!(keys(None), [format!("{scm}/changes")]);
}

#[test]
fn fr_48_a_companion_that_is_open_stays_in_the_rail_so_it_can_be_closed() {
    let world = World::new();
    let scm = world.scm();
    let pollen = world.sprout("pollen", "", "");
    let companions = list(&world.sprouts(), &world.field).unwrap();
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let key = format!("{scm}/changes");
    let mut state = CompanionState::default();
    // The sprout asked for it (`companions.show`) beside Pollen, which it has no integration with.
    croft_core::companions::show(&mut state, &key, &pollen);
    let listed = rail(&companions, &found, &state, Some(&pollen));
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].key(), key);
}

#[test]
fn fr_48_a_companion_without_the_opt_out_still_opens_beside_its_own_sprout() {
    let world = World::new();
    let greenhouse = world.greenhouse();
    let companions = list(&world.sprouts(), &world.field).unwrap();
    assert!(companions[0].beside_self);
    let found = integrations(&world.sprouts(), &world.field).unwrap();
    let state = CompanionState::default();
    assert_eq!(
        rail(&companions, &found, &state, Some(&greenhouse)).len(),
        1
    );
}
