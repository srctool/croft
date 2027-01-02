// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The app menu in the app (L2-9, FR-47, ADR-51). The core builds the model for the field and
//! the focused sprout; here it becomes the native menu bar on macOS, and the shell draws the same
//! model elsewhere (a ≡ button in the title bar). Items are commands: the host's own go back to the
//! shell, a sprout's are delivered to the sprout.

use std::sync::Mutex;

use croft_core::dock::Dock;
use croft_core::keymap::{self, Keymap};
use croft_core::menu::{self, Context, Focused, Item};
use croft_core::sprouts::Sprouts;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use tauri::{Manager, State};
use tauri_specta::Event as _;

use crate::api_cmd::ApiState;
use crate::fields_cmd::CommandError;
use crate::install_cmd::InstallState;
use crate::sidecar_cmd::SidecarState;

/// The field the menu was last built for: a native menu click doesn't say which window it came
/// from, and the menu is the same in every window of the field it shows.
#[derive(Default)]
pub struct MenuField(pub Mutex<String>);

/// Sends the native menu's clicks to the same place as the shell's own menu.
pub fn install(app: &tauri::AppHandle) {
    app.manage(MenuField::default());
    app.on_menu_event(|app, event| {
        let field = app
            .state::<MenuField>()
            .0
            .lock()
            .map(|f| f.clone())
            .unwrap_or_default();
        let api = app.state::<ApiState>();
        let id = event.id().0.clone();
        if !run(app, &api, &field, &id)
            && let Err(e) = (MenuAction { id }).emit(app)
        {
            tracing::warn!("couldn't tell the shell about a menu click: {e}");
        }
    });
}

/// The user chose a menu item that is Croft's own: the shell runs the command.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct MenuAction {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MenuItemDto {
    /// `command`, `separator` or `submenu`.
    pub kind: String,
    pub id: Option<String>,
    pub title: String,
    /// The key as the keymap writes it (`mod+alt+p`).
    pub key: Option<String>,
    pub enabled: bool,
    pub checked: Option<bool>,
    pub items: Vec<MenuItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MenuDto {
    pub id: String,
    pub title: String,
    pub items: Vec<MenuItemDto>,
}

fn dto(item: Item) -> MenuItemDto {
    match item {
        Item::Separator => MenuItemDto {
            kind: "separator".into(),
            id: None,
            title: String::new(),
            key: None,
            enabled: true,
            checked: None,
            items: Vec::new(),
        },
        Item::Command(c) => MenuItemDto {
            kind: "command".into(),
            id: Some(c.id),
            title: c.title,
            key: c.key,
            enabled: c.enabled,
            checked: c.checked,
            items: Vec::new(),
        },
        Item::Submenu { title, items } => MenuItemDto {
            kind: "submenu".into(),
            id: None,
            title,
            key: None,
            enabled: true,
            checked: None,
            items: items.into_iter().map(dto).collect(),
        },
    }
}

fn focused(
    app: &tauri::AppHandle,
    state: &InstallState,
    api: &ApiState,
    field: &str,
    sprout: &str,
) -> Option<Focused> {
    let sprouts = Sprouts::new(state.0.clone());
    let installed = sprouts.get(sprout).ok()?;
    let contributes = sprouts.contributions(field, sprout).ok()?;
    let list = |point: &str| -> Vec<Value> {
        contributes
            .get(point)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let reported = api.api.switchers(field);
    let crashed = tauri::Manager::try_state::<SidecarState>(app).is_some_and(|sidecars| {
        sidecars.sidecars.statuses().iter().any(|(key, status)| {
            key.field == field
                && key.sprout == sprout
                && matches!(status, croft_core::sidecars::Status::Crashed)
        })
    });
    let checked = api.api.checked_commands(field, sprout);
    Some(Focused {
        id: sprout.to_owned(),
        checked,
        name: installed.name,
        menus: menu::contributions(&contributes),
        commands: list("commands")
            .iter()
            .filter_map(|c| Some((text(c, "id")?, text(c, "title")?)))
            .collect(),
        switchers: list("switchers")
            .iter()
            .filter_map(|s| {
                let id = text(s, "id")?;
                let (items, current) = reported
                    .iter()
                    .find(|(owner, switcher, _)| owner == sprout && *switcher == id)
                    .map(|(_, _, r)| (r.items.clone(), r.current.clone()))
                    .unwrap_or_default();
                Some((id, text(s, "title")?, items, current))
            })
            .collect(),
        crashed,
    })
}

fn model(
    app: &tauri::AppHandle,
    state: &InstallState,
    api: &ApiState,
    field: &str,
    sprout: Option<&str>,
    has_project: bool,
) -> Vec<menu::Menu> {
    let paths = &state.0;
    let keymap = paths
        .field_dir(field)
        .ok()
        .and_then(|dir| Keymap::load(&dir.join("keymap.toml")).ok())
        .unwrap_or_default();
    let dock: Vec<(String, String)> = Dock::new(paths.clone())
        .items(field)
        .map(|items| items.into_iter().map(|i| (i.id, i.name)).collect())
        .unwrap_or_default();
    let focus = sprout.and_then(|s| focused(app, state, api, field, s));
    // The keymap knows every command's key; the menu shows the first.
    let mut sprouts = Vec::new();
    if let Some(focus) = &focus {
        sprouts.push(keymap::SproutCommands {
            id: focus.id.clone(),
            name: focus.name.clone(),
            commands: focus
                .commands
                .iter()
                .map(|(id, title)| (id.clone(), title.clone(), None, None))
                .collect(),
            ..keymap::SproutCommands::default()
        });
    }
    let order: Vec<String> = dock.iter().map(|(id, _)| id.clone()).collect();
    let catalog = keymap::catalog(&keymap.preset, &sprouts, &order);
    let keys = keymap
        .rows(&catalog)
        .into_iter()
        .filter_map(|row| row.keys.first().map(|k| (row.entry.id, k.key.clone())))
        .collect();
    menu::build(&Context {
        mac: cfg!(target_os = "macos"),
        focus,
        has_project,
        dock,
        keys,
        disabled: Vec::new(),
        on: Vec::new(),
    })
}

/// The menu for the field and the focused sprout. On macOS it also becomes the menu bar.
#[tauri::command]
#[specta::specta]
pub fn menu_sync(
    app: tauri::AppHandle,
    install: State<'_, InstallState>,
    api: State<'_, ApiState>,
    field: String,
    sprout: Option<String>,
    has_project: bool,
) -> Result<Vec<MenuDto>, CommandError> {
    if let Ok(mut last) = app.state::<MenuField>().0.lock() {
        last.clone_from(&field);
    }
    let bar = model(&app, &install, &api, &field, sprout.as_deref(), has_project);
    #[cfg(target_os = "macos")]
    native::apply(&app, &bar).map_err(|e| CommandError {
        code: "croft-menu-sync-native".into(),
        message: e.to_string(),
    })?;
    Ok(bar
        .into_iter()
        .map(|m| MenuDto {
            id: m.id.to_owned(),
            title: m.title,
            items: m.items.into_iter().map(dto).collect(),
        })
        .collect())
}

/// An item was chosen. A sprout's switcher item or command is delivered to the sprout; anything
/// else is Croft's own, and the shell runs it.
#[tauri::command]
#[specta::specta]
pub fn menu_run(
    app: tauri::AppHandle,
    api: State<'_, ApiState>,
    field: String,
    id: String,
) -> Result<(), CommandError> {
    if run(&app, &api, &field, &id) {
        return Ok(());
    }
    MenuAction { id }.emit(&app).map_err(|e| CommandError {
        code: "croft-menu-run-emit".into(),
        message: e.to_string(),
    })
}

/// `farmhand.switcher.profile:work` is the item `work` of the sprout's `profile` switcher.
fn run(_app: &tauri::AppHandle, api: &ApiState, field: &str, id: &str) -> bool {
    if let Some((base, item)) = id.split_once(':')
        && let Some((short, switcher)) = base.split_once(".switcher.")
        && let Some((sprout, ..)) = api
            .api
            .switchers(field)
            .into_iter()
            .find(|(sprout, s, _)| sprout.rsplit('.').next() == Some(short) && s == switcher)
    {
        api.api.select_item(field, &sprout, switcher, item);
        return true;
    }
    api.api.run_for_menu(field, id)
}

#[cfg(target_os = "macos")]
mod native {
    use croft_core::menu::{Item, Menu as Model};
    use tauri::menu::{CheckMenuItemBuilder, Menu, MenuItemBuilder, PredefinedMenuItem, Submenu};
    use tauri::{AppHandle, Wry};

    /// `mod+alt+p` as Tauri writes it: `CmdOrCtrl+Alt+P`.
    fn accelerator(key: &str) -> String {
        key.split('+')
            .map(|part| match part {
                "mod" => "CmdOrCtrl".to_owned(),
                "ctrl" => "Ctrl".to_owned(),
                "alt" => "Alt".to_owned(),
                "shift" => "Shift".to_owned(),
                single if single.chars().count() == 1 => single.to_uppercase(),
                other => other[..1].to_uppercase() + &other[1..],
            })
            .collect::<Vec<_>>()
            .join("+")
    }

    fn fill(app: &AppHandle, into: &Submenu<Wry>, items: &[Item]) -> tauri::Result<()> {
        for item in items {
            match item {
                Item::Separator => into.append(&PredefinedMenuItem::separator(app)?)?,
                Item::Command(c) => {
                    let key = c.key.as_deref().map(accelerator);
                    if let Some(checked) = c.checked {
                        let mut b = CheckMenuItemBuilder::with_id(&c.id, &c.title)
                            .checked(checked)
                            .enabled(c.enabled);
                        if let Some(key) = &key {
                            b = b.accelerator(key);
                        }
                        into.append(&b.build(app)?)?;
                    } else {
                        let mut b = MenuItemBuilder::with_id(&c.id, &c.title).enabled(c.enabled);
                        if let Some(key) = &key {
                            b = b.accelerator(key);
                        }
                        into.append(&b.build(app)?)?;
                    }
                }
                Item::Submenu { title, items } => {
                    let sub = Submenu::new(app, title, true)?;
                    fill(app, &sub, items)?;
                    into.append(&sub)?;
                }
            }
        }
        Ok(())
    }

    fn submenu(app: &AppHandle, model: &Model) -> tauri::Result<Submenu<Wry>> {
        let sub = Submenu::new(app, &model.title, true)?;
        match model.id {
            // The system's own items go to the focused view.
            "edit" => {
                sub.append(&PredefinedMenuItem::undo(app, None)?)?;
                sub.append(&PredefinedMenuItem::redo(app, None)?)?;
                sub.append(&PredefinedMenuItem::separator(app)?)?;
                sub.append(&PredefinedMenuItem::cut(app, None)?)?;
                sub.append(&PredefinedMenuItem::copy(app, None)?)?;
                sub.append(&PredefinedMenuItem::paste(app, None)?)?;
                sub.append(&PredefinedMenuItem::select_all(app, None)?)?;
                if !model.items.is_empty() {
                    sub.append(&PredefinedMenuItem::separator(app)?)?;
                }
            }
            "window" => {
                sub.append(&PredefinedMenuItem::minimize(app, None)?)?;
                sub.append(&PredefinedMenuItem::maximize(app, None)?)?;
                sub.append(&PredefinedMenuItem::separator(app)?)?;
            }
            _ => {}
        }
        fill(app, &sub, &model.items)?;
        Ok(sub)
    }

    pub fn apply(app: &AppHandle, bar: &[Model]) -> tauri::Result<()> {
        let menu = Menu::new(app)?;
        for model in bar {
            if model.id == "croft" {
                // The application menu holds the system's items beside Croft's; Quit is the
                // system's, so the model's own Quit (the last item) is left out.
                let sub = Submenu::new(app, &model.title, true)?;
                sub.append(&PredefinedMenuItem::about(app, None, None)?)?;
                sub.append(&PredefinedMenuItem::separator(app)?)?;
                fill(
                    app,
                    &sub,
                    &model.items[..model.items.len().saturating_sub(1)],
                )?;
                sub.append(&PredefinedMenuItem::separator(app)?)?;
                sub.append(&PredefinedMenuItem::services(app, None)?)?;
                sub.append(&PredefinedMenuItem::hide(app, None)?)?;
                sub.append(&PredefinedMenuItem::hide_others(app, None)?)?;
                sub.append(&PredefinedMenuItem::show_all(app, None)?)?;
                sub.append(&PredefinedMenuItem::separator(app)?)?;
                sub.append(&PredefinedMenuItem::quit(app, None)?)?;
                menu.append(&sub)?;
            } else {
                menu.append(&submenu(app, model)?)?;
            }
        }
        app.set_menu(menu)?;
        Ok(())
    }
}
