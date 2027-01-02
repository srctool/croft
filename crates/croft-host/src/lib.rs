// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The Croft app: windows, menus and the typed commands that wire `croft-core` to the shell.
//!
//! The shell talks to the core only through the commands and events collected here (ADR-58), and
//! `tauri-specta` generates their TypeScript types so the two sides cannot drift.

mod api_cmd;
mod app_icon;
mod assets_cmd;
pub mod automation;
pub mod broker_cmd;
mod calls_cmd;
mod commands_cmd;
mod companions_cmd;
mod devwatch_cmd;
mod dock_cmd;
mod fields_cmd;
mod install_cmd;
mod keymap_cmd;
mod layout_cmd;
mod lifecycle_cmd;
mod login_cmd;
mod look_cmd;
mod manage_cmd;
mod mcp_cmd;
mod menu_cmd;
mod no_shell;
mod notifications_cmd;
pub mod openers_cmd;
mod projects_cmd;
pub mod protocol;
mod providers_cmd;
mod settings_buttons_cmd;
mod sidecar_cmd;
pub mod smoke;
mod tools_cmd;
pub mod ui_cmd;
mod usage_cmd;

use std::sync::Mutex;
use std::time::Duration;

use croft_core::fields::Workspace;
use croft_core::paths::Paths;

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, WindowEvent};
use tauri_specta::{Builder, collect_commands, collect_events};

/// How long a `--smoke` run waits for the shell before failing.
const SMOKE_TIMEOUT: Duration = Duration::from_secs(60);

/// What the shell may ask about the app itself.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

#[tauri::command]
#[specta::specta]
fn app_info(app: AppHandle) -> AppInfo {
    let info = app.package_info();
    AppInfo {
        name: info.name.clone(),
        version: info.version.to_string(),
    }
}

/// The shell calls this once it has rendered and can reach the core. A `--smoke` run exits here,
/// which is what the three-OS CI job waits for (NFR-9).
#[tauri::command]
#[specta::specta]
fn shell_ready(app: AppHandle) {
    tracing::info!("shell ready");
    println!("croft: shell-ready");
    // A view check goes on until the sprout's view calls the host (`smoke`).
    if smoke_requested() && smoke::requested().is_none() {
        // An automation run goes on to drive the shell through the bridge, then exits.
        if automation::enabled() {
            automation::self_test(&app);
        } else {
            app.exit(0);
        }
    }
}

/// Whether this start shows the first-setup wizard: no field exists yet. A smoke run seeds its
/// own field, and an automation run drives the main window, so neither shows it.
pub(crate) fn first_setup() -> bool {
    if smoke_requested() || automation::enabled() {
        return false;
    }
    data_paths()
        .ok()
        .and_then(|paths| croft_core::fields::Fields::new(paths).list().ok())
        .is_some_and(|fields| fields.is_empty())
}

fn smoke_requested() -> bool {
    std::env::args().any(|a| a == "--smoke") || std::env::var_os("CROFT_SMOKE").is_some()
}

/// Where Croft keeps its files: `CROFT_HOME` puts everything under one folder (for tests and a
/// portable setup), otherwise the OS's own folders.
pub(crate) fn data_paths() -> Result<Paths, Box<dyn std::error::Error>> {
    Ok(Paths::from_env()?)
}

/// The typed commands and events, shared by the app and the bindings check.
#[must_use]
pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            app_info,
            shell_ready,
            automation::automation_result,
            fields_cmd::fields_list,
            fields_cmd::fields_create,
            fields_cmd::fields_edit,
            fields_cmd::fields_duplicate,
            fields_cmd::fields_delete,
            fields_cmd::window_field,
            fields_cmd::window_switch_field,
            fields_cmd::window_new_with_field,
            projects_cmd::projects_state,
            projects_cmd::projects_open,
            projects_cmd::projects_pick_folder,
            projects_cmd::projects_activate,
            projects_cmd::projects_close,
            projects_cmd::projects_reorder,
            projects_cmd::projects_move_to_new_window,
            projects_cmd::projects_reveal,
            projects_cmd::projects_list,
            projects_cmd::projects_tree_state,
            projects_cmd::projects_save_tree_state,
            mcp_cmd::agents_page,
            mcp_cmd::agents_set,
            mcp_cmd::agents_set_act,
            mcp_cmd::agents_set_tool,
            mcp_cmd::agents_stop,
            companions_cmd::companions_view,
            companions_cmd::companions_change,
            companions_cmd::integrations_list,
            companions_cmd::integrations_set,
            layout_cmd::layout_status_bar,
            layout_cmd::layout_set_status_bar,
            layout_cmd::layout_switcher,
            layout_cmd::layout_companion_names,
            layout_cmd::layout_set_companion_names,
            layout_cmd::layout_set_switcher,
            layout_cmd::layout_stage_sizes,
            layout_cmd::layout_set_stage_size,
            look_cmd::icon_look,
            look_cmd::icon_look_set,
            login_cmd::login_state,
            login_cmd::login_set_start_at_login,
            notifications_cmd::notifications_list,
            notifications_cmd::notifications_post,
            notifications_cmd::notifications_dismiss,
            notifications_cmd::notifications_clear,
            notifications_cmd::notifications_mark_read,
            projects_cmd::projects_files,
            commands_cmd::commands_list,
            menu_cmd::menu_sync,
            menu_cmd::menu_run,
            settings_buttons_cmd::settings_buttons,
            settings_buttons_cmd::settings_items,
            settings_buttons_cmd::settings_set,
            keymap_cmd::keymap_page,
            keymap_cmd::keymap_check,
            keymap_cmd::keymap_bind,
            keymap_cmd::keymap_unbind,
            keymap_cmd::keymap_reset,
            keymap_cmd::keymap_set_preset,
            usage_cmd::storage_report,
            usage_cmd::storage_clear_cache,
            usage_cmd::storage_clear_tools,
            usage_cmd::storage_remove_previous,
            usage_cmd::memory_report,
            usage_cmd::memory_set_budget,
            install_cmd::install_classify,
            install_cmd::install_inspect,
            install_cmd::install_commit,
            install_cmd::install_pick,
            install_cmd::install_pick_folder,
            install_cmd::sprouts_in_field,
            install_cmd::field_file_read,
            dock_cmd::dock_state,
            dock_cmd::dock_save,
            dock_cmd::sprouts_disable,
            dock_cmd::sprouts_uninstall,
            lifecycle_cmd::lifecycle_focus,
            lifecycle_cmd::lifecycle_blur,
            lifecycle_cmd::lifecycle_companion_show,
            lifecycle_cmd::lifecycle_companion_hide,
            lifecycle_cmd::lifecycle_remembered,
            lifecycle_cmd::lifecycle_next_freeze,
            lifecycle_cmd::lifecycle_save,
            lifecycle_cmd::lifecycle_frozen,
            lifecycle_cmd::lifecycle_kept,
            lifecycle_cmd::lifecycle_close,
            lifecycle_cmd::lifecycle_running,
            manage_cmd::sprouts_page,
            manage_cmd::sprouts_parts,
            manage_cmd::sprouts_set_parts,
            calls_cmd::sprout_call,
            api_cmd::jobs_running,
            api_cmd::jobs_cancel,
            sidecar_cmd::sidecars_state,
            sidecar_cmd::sidecar_restart,
            sidecar_cmd::sidecar_turn_off,
            sidecar_cmd::sidecar_show_log,
            sidecar_cmd::sidecar_status_items,
            sidecar_cmd::sidecar_start,
            sidecar_cmd::sidecar_stop,
            broker_cmd::permissions_answer,
            openers_cmd::openers_handled,
            ui_cmd::ui_answer,
            ui_cmd::ui_exit_full_screen,
            ui_cmd::ui_tab_event,
            ui_cmd::ui_double_shift,
            fields_cmd::setup_finish,
            fields_cmd::settings_open,
            fields_cmd::shell_relay,
            tools_cmd::tool_window_info,
            tools_cmd::tool_window_ready,
            tools_cmd::tool_window_close,
            broker_cmd::permissions_page,
            broker_cmd::permissions_trust,
            broker_cmd::permissions_revoke,
        ])
        .events(collect_events![
            notifications_cmd::NotificationsChanged,
            look_cmd::IconLookChanged,
            dock_cmd::SproutsChanged,
            projects_cmd::ProjectsChanged,
            companions_cmd::CompanionsChanged,
            broker_cmd::PermissionAsked,
            sidecar_cmd::SidecarChanged,
            sidecar_cmd::SidecarEvent,
            api_cmd::ApiNotice,
            devwatch_cmd::SproutDevChanged,
            api_cmd::JobsChanged,
            keymap_cmd::KeymapChanged,
            menu_cmd::MenuAction,
            openers_cmd::HandoffAsked,
            ui_cmd::UiAsked,
            ui_cmd::UiShown,
            ui_cmd::FullScreenChanged,
            fields_cmd::ShellRelay
        ])
}

/// The app's context. An automation run (`CROFT_AUTOMATION=1`, [`automation`]) leaves the main
/// window to `setup`, which makes it hidden and with the agent script in every frame.
fn context() -> tauri::Context<tauri::Wry> {
    #[allow(unused_mut)]
    let mut context = tauri::generate_context!();
    if automation::enabled() {
        for window in &mut context.config_mut().app.windows {
            window.create = false;
        }
    } else if first_setup() {
        // The wizard window is the only one until setup is done (FR-64).
        for window in &mut context.config_mut().app.windows {
            window.visible = false;
        }
    }
    context
}

/// Makes the main window for an automation run: hidden, with the agent in every frame.
fn automation_window(app: &tauri::App) -> tauri::Result<()> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .cloned();
    if let Some(mut config) = config {
        config.visible = false;
        tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?
            .initialization_script_for_all_frames(automation::AGENT)
            .build()?;
    }
    Ok(())
}

/// Starts the app. Returns when the last window closes.
///
/// # Panics
///
/// Panics if Tauri cannot start, which has nothing to recover into.
pub fn run() {
    let builder = specta_builder();
    // The sprout protocol answers from the installed sprouts, so it needs the data folder up front.
    let sprout_paths = data_paths().expect("Croft's data folder");
    login_cmd::with_plugin(tauri::Builder::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .register_uri_scheme_protocol("sprout", move |ctx, request| {
            // The API state is managed during setup, which is before any view asks for a page.
            let api = ctx.app_handle().try_state::<api_cmd::ApiState>();
            protocol::handle(
                &sprout_paths,
                api.as_ref().map(|state| state.api.as_ref()),
                &request,
            )
        })
        .invoke_handler(builder.invoke_handler())
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::CloseRequested { .. }) {
                fields_cmd::settings_closing(window.app_handle(), window);
            }
            if matches!(event, WindowEvent::Destroyed) {
                tools_cmd::window_closed(window.app_handle(), window.label());
                fields_cmd::setup_closed(window.app_handle(), window.label());
                fields_cmd::window_closed(window.app_handle(), window.label());
                projects_cmd::window_closed(window.app_handle(), window.label());
                lifecycle_cmd::window_closed(window.app_handle(), window.label());
                broker_cmd::window_closed(window.app_handle(), window.label());
                openers_cmd::window_closed(window.app_handle(), window.label());
                ui_cmd::window_closed(window.app_handle(), window.label());
            }
        })
        .setup(move |app| {
            builder.mount_events(app);
            no_shell::watch(app.handle());
            let mut workspace = Workspace::new(data_paths()?);
            // A later start shows the field the main window had (Container › Startup).
            if let Some(folder) = smoke::requested() {
                smoke::seed(&data_paths()?, &folder)?;
            }
            fields_cmd::restore_main(&mut workspace, &data_paths()?);
            app.manage(fields_cmd::AppState {
                workspace: Mutex::new(workspace),
                paths: data_paths()?,
            });
            app.manage(tools_cmd::ToolState::default());
            app.manage(install_cmd::InstallState(data_paths()?));
            let broker = broker_cmd::BrokerState::new(data_paths()?);
            let api = api_cmd::ApiState::new(data_paths()?, std::sync::Arc::clone(&broker.broker));
            app.manage(sidecar_cmd::SidecarState::new(
                data_paths()?,
                std::sync::Arc::clone(&api.api),
            ));
            // The thread that makes the cached image versions (`fs.imageUrl`).
            api.api.start_images();
            api.api.set_asker(std::sync::Arc::new(broker_cmd::HostAsker(
                app.handle().clone(),
            )));
            api.api
                .set_project_opener(std::sync::Arc::new(projects_cmd::HostProjectOpener(
                    app.handle().clone(),
                )));
            api.api
                .set_folder_picker(std::sync::Arc::new(projects_cmd::HostFolderPicker(
                    app.handle().clone(),
                )));
            app.manage(openers_cmd::HandoffState::default());
            api.api
                .set_handoff(std::sync::Arc::new(openers_cmd::HostHandoff(
                    app.handle().clone(),
                )));
            app.manage(automation::Bridge::default());
            app.manage(ui_cmd::UiState::default());
            ui_cmd::install(app.handle(), &api);
            menu_cmd::install(app.handle());
            api.api
                .set_provider(std::sync::Arc::new(providers_cmd::HostProvider(
                    app.handle().clone(),
                )));
            app.manage(api);
            app.manage(broker);
            api_cmd::forward(app.handle());
            sidecar_cmd::forward(app.handle());
            sidecar_cmd::start_at_launch(app.handle());
            app.manage(projects_cmd::ProjectsState::new(data_paths()?));
            mcp_cmd::start(app.handle(), &data_paths()?);
            devwatch_cmd::start(app.handle(), data_paths()?);
            app.manage(layout_cmd::LayoutState::new(data_paths()?));
            app.manage(look_cmd::LookState::new(data_paths()?));
            // Only reads the setting here: nothing is registered until the user turns it on.
            app.manage(login_cmd::LoginState::new(data_paths()?, app.handle()));
            app.manage(usage_cmd::UsageState::new(data_paths()?));
            app.manage(lifecycle_cmd::LifecycleState::new(
                data_paths()?,
                app.state::<sidecar_cmd::SidecarState>().sidecars.clone(),
            ));
            app.manage(notifications_cmd::NotificationsState::default());
            notifications_cmd::forward(app.handle());
            app.manage(commands_cmd::CommandsState(Mutex::new(
                croft_core::commands::Registry::with_host_commands()?,
            )));
            if smoke_requested() {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(SMOKE_TIMEOUT);
                    eprintln!("croft: smoke run timed out before the shell was ready");
                    handle.exit(1);
                });
            }
            // Last, so every state the shell's first commands need is managed before it loads.
            if automation::enabled() {
                automation_window(app)?;
            }
            if first_setup() {
                fields_cmd::build_setup_window(app.handle()).map_err(|e| e.message)?;
            }
            // Windows and Linux: the shell draws the title bar and the window buttons (FR-2).
            // macOS keeps its traffic lights over the overlay title bar (tauri.conf.json).
            #[cfg(not(target_os = "macos"))]
            if let Some(main) = app.get_webview_window("main") {
                main.set_decorations(false)?;
            }
            Ok(())
        })
        .build(context())
        .expect("error while building Croft")
        .run(|app, event| {
            // No sidecar outlives the app (FR-26).
            if matches!(event, tauri::RunEvent::Exit) {
                sidecar_cmd::stop_all(app);
            }
            // Not in `setup`: a dev build sets its own icon when it gets here.
            if matches!(event, tauri::RunEvent::Ready) {
                app_icon::refresh(app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use specta_typescript::Typescript;
    use std::path::PathBuf;

    fn committed() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packages/shell/src/bindings.ts")
    }

    /// NFR-9 (CI): the generated shell bindings match the commands in this crate.
    /// Set `CROFT_UPDATE_BINDINGS=1` to rewrite the committed file.
    #[test]
    fn nfr_9_generated_bindings_are_up_to_date() {
        let dir = tempfile_dir();
        let fresh = dir.join("bindings.ts");
        specta_builder()
            .export(Typescript::default(), &fresh)
            .expect("export bindings");
        let fresh_text = std::fs::read_to_string(&fresh).expect("read fresh bindings");
        if std::env::var_os("CROFT_UPDATE_BINDINGS").is_some() {
            std::fs::write(committed(), &fresh_text).expect("write bindings");
        }
        let current = std::fs::read_to_string(committed()).unwrap_or_default();
        assert_eq!(
            current, fresh_text,
            "packages/shell/src/bindings.ts is stale: run `CROFT_UPDATE_BINDINGS=1 cargo test -p croft-host`"
        );
    }

    fn sources(dir: &std::path::Path, found: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read a source folder") {
            let path = entry.expect("read a source entry").path();
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|e| e == "ts") {
                found.push(path);
            }
        }
    }

    /// FR-80 (ADR-58): the shell reaches the core only through the generated, typed commands
    /// and events, so a shell could talk to a core on another device.
    #[test]
    fn fr_80_the_shell_reaches_the_core_only_through_the_bindings() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut files = Vec::new();
        sources(&root.join("packages/shell/src"), &mut files);
        assert!(files.len() > 10, "the shell's sources moved: {files:?}");
        for file in files {
            if file.file_name().is_some_and(|n| n == "bindings.ts") {
                continue;
            }
            let text = std::fs::read_to_string(&file).expect("read a shell source");
            for raw in [
                "@tauri-apps/api/core",
                "@tauri-apps/api/event",
                "__TAURI_INTERNALS__.invoke",
            ] {
                assert!(!text.contains(raw), "{}: uses `{raw}`", file.display());
            }
        }
        let core = std::fs::read_to_string(root.join("crates/croft-core/Cargo.toml"))
            .expect("read croft-core's manifest");
        assert!(
            !core.contains("tauri"),
            "croft-core must not depend on Tauri"
        );
    }

    fn tempfile_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("croft-bindings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }
}
