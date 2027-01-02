// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The app menu (FR-47, ADR-51): what the menu bar shows for the field and the focused sprout.
//! The host owns it. The focused sprout adds one menu named after it, placed after Go, and a
//! section in File, Edit, View and Help; it can't touch the host's items or add to Croft, Go or
//! Window. Items are commands, so each shows the key the user set in the keymap. This module
//! builds the model; the host draws it natively on macOS and the shell draws it elsewhere.

use std::collections::BTreeMap;

use serde_json::Value;

/// One line of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Command(Command),
    Separator,
    Submenu { title: String, items: Vec<Item> },
}

/// A menu item that runs a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub id: String,
    pub title: String,
    /// The key it has now, in the keymap's own form (`mod+alt+p`).
    pub key: Option<String>,
    pub enabled: bool,
    /// `Some` for a toggle, a radio or the current switcher item.
    pub checked: Option<bool>,
}

/// One menu of the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// `croft`, `file`, `edit`, `view`, `go`, `sprout`, `window` or `help`.
    pub id: &'static str,
    pub title: String,
    pub items: Vec<Item>,
}

/// One `[[contributes.menus]]` of the focused sprout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contribution {
    /// `sprout`, `file`, `edit`, `view` or `help`.
    pub menu: String,
    pub command: Option<String>,
    pub switcher: Option<String>,
    pub group: Option<String>,
    pub order: i64,
    pub toggle: bool,
}

/// A switcher the focused sprout declares: `(id, title, items as (id, label), current item)`.
pub type SwitcherInfo = (String, String, Vec<(String, String)>, Option<String>);

/// What the focused sprout brings to the menu.
#[derive(Debug, Clone, Default)]
pub struct Focused {
    pub id: String,
    pub name: String,
    pub menus: Vec<Contribution>,
    /// `(id, title)` of its commands.
    pub commands: Vec<(String, String)>,
    /// `(id, title)` of its switchers, and what it reported: `(items, current)`.
    pub switchers: Vec<SwitcherInfo>,
    /// A part has crashed: Restart appears in its menu.
    pub crashed: bool,
    /// Commands whose toggle the sprout says is on (`commands.setChecked`).
    pub checked: Vec<String>,
}

/// Everything the menu depends on.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// macOS has the Croft menu; the others fold its items into File.
    pub mac: bool,
    pub focus: Option<Focused>,
    pub has_project: bool,
    /// `(id, name)` of the sprouts in the dock, in order.
    pub dock: Vec<(String, String)>,
    /// Command id to its first key, from the keymap.
    pub keys: BTreeMap<String, String>,
    /// Command ids the sprout's state makes unavailable (`when`), and toggles that are on.
    pub disabled: Vec<String>,
    pub on: Vec<String>,
}

impl Context {
    fn command(&self, id: &str, title: &str) -> Item {
        Item::Command(Command {
            id: id.to_owned(),
            title: title.to_owned(),
            key: self.keys.get(id).cloned(),
            enabled: !self.disabled.iter().any(|d| d == id),
            checked: None,
        })
    }

    /// An item that needs a project open.
    fn project_command(&self, id: &str, title: &str) -> Item {
        match self.command(id, title) {
            Item::Command(c) => Item::Command(Command {
                enabled: c.enabled && self.has_project,
                ..c
            }),
            other => other,
        }
    }
}

/// The items one sprout section puts into a host menu, or its whole menu (`sprout`).
fn section(ctx: &Context, focus: &Focused, menu: &str) -> Vec<Item> {
    let mut mine: Vec<&Contribution> = focus.menus.iter().filter(|c| c.menu == menu).collect();
    mine.sort_by(|a, b| (&a.group, a.order).cmp(&(&b.group, b.order)));
    let mut out: Vec<Item> = Vec::new();
    let mut group: Option<&Option<String>> = None;
    for c in mine {
        // Groups are kept together and split by a line.
        if group.is_some_and(|g| *g != c.group) {
            out.push(Item::Separator);
        }
        group = Some(&c.group);
        if let Some(command) = &c.command {
            let title = focus
                .commands
                .iter()
                .find(|(id, _)| id == command)
                .map_or(command.as_str(), |(_, title)| title.as_str());
            if let Item::Command(mut item) = ctx.command(command, title) {
                if c.toggle {
                    item.checked = Some(
                        ctx.on.iter().any(|on| on == command)
                            || focus.checked.iter().any(|on| on == command),
                    );
                }
                out.push(Item::Command(item));
            }
        } else if let Some(switcher) = &c.switcher
            && let Some((id, title, items, current)) =
                focus.switchers.iter().find(|(id, ..)| id == switcher)
        {
            let base = crate::keymap::switcher_prefix(&focus.id, id);
            out.push(Item::Submenu {
                title: title.clone(),
                items: items
                    .iter()
                    .map(|(item, label)| {
                        let command = format!("{base}:{item}");
                        Item::Command(Command {
                            key: ctx.keys.get(&command).cloned(),
                            id: command,
                            title: label.clone(),
                            enabled: true,
                            checked: Some(current.as_deref() == Some(item.as_str())),
                        })
                    })
                    .collect(),
            });
        }
    }
    out
}

fn with_section(mut host: Vec<Item>, extra: Vec<Item>) -> Vec<Item> {
    if !extra.is_empty() {
        host.push(Item::Separator);
        host.extend(extra);
    }
    host
}

fn extra(ctx: &Context, menu: &str) -> Vec<Item> {
    ctx.focus
        .as_ref()
        .map(|focus| section(ctx, focus, menu))
        .unwrap_or_default()
}

/// The bar for a field and the focused sprout. Only what Croft can do today is listed: an item
/// whose action isn't built yet stays out rather than doing nothing.
#[must_use]
pub fn build(ctx: &Context) -> Vec<Menu> {
    use Item::Separator as Sep;
    let mut bar = Vec::new();

    let settings = [
        ctx.command("croft.settings.open", "Settings…"),
        ctx.command("croft.sprout.manage", "Sprouts in This Field…"),
        ctx.command("croft.settings.keymap", "Keymap…"),
    ];
    if ctx.mac {
        let mut items = settings.to_vec();
        items.extend([
            Sep,
            ctx.command("croft.sprout.add", "Install a Sprout…"),
            Sep,
        ]);
        items.push(ctx.command("croft.app.quit", "Quit Croft"));
        bar.push(Menu {
            id: "croft",
            title: "Croft".into(),
            items,
        });
    }

    let mut file = vec![
        ctx.command("croft.field.newWindow", "New Window with Field…"),
        ctx.command("croft.field.new", "New Field…"),
        Sep,
        ctx.command("croft.project.open", "Open Folder…"),
    ];
    file = with_section(file, extra(ctx, "file"));
    file.extend([
        Sep,
        ctx.project_command("croft.project.close", "Close Project"),
    ]);
    if !ctx.mac {
        file.push(Sep);
        file.extend(settings);
        file.push(ctx.command("croft.sprout.add", "Install a Sprout…"));
        file.extend([Sep, ctx.command("croft.app.quit", "Exit")]);
    }
    bar.push(Menu {
        id: "file",
        title: "File".into(),
        items: file,
    });

    // The undo, copy and paste items are the system's own (predefined items on macOS): they go
    // to the focused view. Elsewhere there is nothing of Croft's to put there yet.
    bar.push(Menu {
        id: "edit",
        title: "Edit".into(),
        items: with_section(Vec::new(), extra(ctx, "edit")),
    });

    bar.push(Menu {
        id: "view",
        title: "View".into(),
        items: with_section(
            vec![ctx.command("croft.palette.open", "Command Palette…")],
            extra(ctx, "view"),
        ),
    });

    let focused = ctx.focus.as_ref().map(|f| f.id.as_str());
    let mut sprouts = Vec::new();
    for (id, name) in &ctx.dock {
        let command = format!("croft.sprout.focus:{id}");
        if let Item::Command(mut item) = ctx.command(&command, name) {
            item.checked = Some(focused == Some(id.as_str()));
            sprouts.push(Item::Command(item));
        }
    }
    let mut go = Vec::new();
    if !sprouts.is_empty() {
        go.push(Item::Submenu {
            title: "Sprouts".into(),
            items: sprouts,
        });
        go.extend([
            ctx.command("croft.sprout.next", "Next Sprout"),
            ctx.command("croft.sprout.previous", "Previous Sprout"),
            ctx.command("croft.sprout.last", "Last Sprout"),
            Sep,
        ]);
    }
    go.extend([
        ctx.command("croft.project.quickSwitch", "Projects…"),
        ctx.command("croft.project.next", "Next Project"),
        Sep,
        ctx.command("croft.field.switch", "Fields…"),
    ]);
    bar.push(Menu {
        id: "go",
        title: "Go".into(),
        items: go,
    });

    if let Some(focus) = &ctx.focus {
        let mut items = section(ctx, focus, "sprout");
        if !items.is_empty() {
            items.push(Sep);
        }
        items.push(ctx.command(
            &format!("croft.sprout.settings:{}", focus.id),
            &format!("{} Settings…", focus.name),
        ));
        items.push(ctx.command(
            &format!("croft.sprout.configure:{}", focus.id),
            "Configure Parts…",
        ));
        if focus.crashed {
            items.push(ctx.command(
                &format!("croft.sprout.restart:{}", focus.id),
                &format!("Restart {}", focus.name),
            ));
        }
        bar.push(Menu {
            id: "sprout",
            title: focus.name.clone(),
            items,
        });
    }

    bar.push(Menu {
        id: "window",
        title: "Window".into(),
        items: vec![
            ctx.project_command("croft.project.move", "Move Project to New Window"),
            Sep,
            ctx.command("croft.window.close", "Close Window"),
        ],
    });

    bar.push(Menu {
        id: "help",
        title: "Help".into(),
        items: with_section(
            vec![ctx.command("croft.settings.keymap", "Keyboard Shortcuts")],
            extra(ctx, "help"),
        ),
    });
    bar
}

/// A sprout's `[[contributes.menus]]` as the model reads them.
#[must_use]
pub fn contributions(contributes: &Value) -> Vec<Contribution> {
    contributes
        .get("menus")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let text = |key: &str| m.get(key).and_then(Value::as_str).map(str::to_owned);
            Some(Contribution {
                menu: text("menu")?,
                command: text("command"),
                switcher: text("switcher"),
                group: text("group"),
                order: m.get("order").and_then(Value::as_i64).unwrap_or(0),
                toggle: m.get("toggle").and_then(Value::as_bool).unwrap_or(false),
            })
        })
        .collect()
}
