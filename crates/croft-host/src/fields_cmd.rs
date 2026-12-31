// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The typed commands for fields and the windows that show them (FR-7). The logic is
//! `croft_core::fields`; this file only converts types and creates windows.

use std::sync::Mutex;

use croft_core::fields::{Field, FieldInfo, FieldPatch, FieldSpec, FieldsError, Look, Workspace};
use croft_core::paths::Paths;
use croft_core::settings::{Scope, SettingValue, Settings};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// What the app keeps between commands.
pub struct AppState {
    pub workspace: Mutex<Workspace>,
    pub paths: Paths,
}

const MAIN_FIELD: &str = "windows.main_field";

/// Shows the field the main window last had, if it still exists.
pub fn restore_main(workspace: &mut Workspace, paths: &Paths) {
    let saved = Settings::new(paths.clone()).get(&Scope::Croft, MAIN_FIELD);
    if let Ok(Some(SettingValue::String(field))) = saved {
        // A field deleted since is simply not shown.
        let _ = workspace.switch("main", &field);
    }
}

fn remember_main(paths: &Paths, window: &str, field: &str) {
    if window != "main" {
        return;
    }
    let value = SettingValue::String(field.to_string());
    if let Err(e) = Settings::new(paths.clone()).set(&Scope::Croft, MAIN_FIELD, value) {
        tracing::warn!("couldn't remember the window's field: {e}");
    }
}

/// Every command's error: a stable code for logic and a sentence for people.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CommandError {
    pub code: String,
    pub message: String,
}

impl From<FieldsError> for CommandError {
    fn from(e: FieldsError) -> Self {
        Self {
            code: e.code().to_string(),
            message: e.to_string(),
        }
    }
}

impl CommandError {
    pub(crate) fn state() -> Self {
        Self {
            code: "croft-host-state-poisoned".into(),
            message: "Croft's state is damaged; restart the app".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LookDto {
    pub skin: String,
    pub density: String,
    pub theme: String,
    pub keymap: String,
    /// A field color to use instead of the theme's accent; empty for the theme's.
    pub accent: String,
    /// The interface font; empty for the platform's.
    pub font: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FieldSpecDto {
    pub name: String,
    pub icon: String,
    pub color: String,
    pub purpose: String,
    pub look: LookDto,
}

/// A field, and the windows it is open in (a field open in another window is marked).
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FieldDto {
    pub id: String,
    pub spec: FieldSpecDto,
    pub open_in: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
pub struct FieldPatchDto {
    pub name: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub purpose: Option<String>,
    pub look: Option<LookDto>,
}

impl From<Look> for LookDto {
    fn from(l: Look) -> Self {
        Self {
            skin: l.skin,
            density: l.density,
            theme: l.theme,
            keymap: l.keymap,
            accent: l.accent,
            font: l.font,
        }
    }
}

impl From<LookDto> for Look {
    fn from(l: LookDto) -> Self {
        Self {
            skin: l.skin,
            density: l.density,
            theme: l.theme,
            keymap: l.keymap,
            accent: l.accent,
            font: l.font,
        }
    }
}

impl From<FieldSpec> for FieldSpecDto {
    fn from(s: FieldSpec) -> Self {
        Self {
            name: s.name,
            icon: s.icon,
            color: s.color,
            purpose: s.purpose,
            look: s.look.into(),
        }
    }
}

impl From<FieldSpecDto> for FieldSpec {
    fn from(s: FieldSpecDto) -> Self {
        Self {
            name: s.name,
            icon: s.icon,
            color: s.color,
            purpose: s.purpose,
            look: s.look.into(),
        }
    }
}

fn dto(field: Field, open_in: Vec<String>) -> FieldDto {
    FieldDto {
        id: field.id,
        spec: field.spec.into(),
        open_in,
    }
}

impl From<FieldInfo> for FieldDto {
    fn from(i: FieldInfo) -> Self {
        dto(i.field, i.open_in)
    }
}

pub(crate) fn lock(state: &AppState) -> Result<std::sync::MutexGuard<'_, Workspace>, CommandError> {
    state.workspace.lock().map_err(|_| CommandError::state())
}

#[tauri::command]
#[specta::specta]
pub fn fields_list(state: State<'_, AppState>) -> Result<Vec<FieldDto>, CommandError> {
    let w = lock(&state)?;
    Ok(w.list()?.into_iter().map(Into::into).collect())
}

#[tauri::command]
#[specta::specta]
pub fn fields_create(
    state: State<'_, AppState>,
    spec: FieldSpecDto,
) -> Result<FieldDto, CommandError> {
    let w = lock(&state)?;
    Ok(dto(w.fields.create(spec.into())?, Vec::new()))
}

#[tauri::command]
#[specta::specta]
pub fn fields_edit(
    state: State<'_, AppState>,
    id: String,
    patch: FieldPatchDto,
) -> Result<FieldDto, CommandError> {
    let w = lock(&state)?;
    let patch = FieldPatch {
        name: patch.name,
        icon: patch.icon,
        color: patch.color,
        purpose: patch.purpose,
        look: patch.look.map(Into::into),
    };
    let field = w.fields.edit(&id, patch)?;
    let open_in = w.windows.windows_of(&id);
    Ok(dto(field, open_in))
}

#[tauri::command]
#[specta::specta]
pub fn fields_duplicate(
    state: State<'_, AppState>,
    id: String,
    new_name: String,
) -> Result<FieldDto, CommandError> {
    let w = lock(&state)?;
    Ok(dto(w.fields.duplicate(&id, &new_name)?, Vec::new()))
}

#[tauri::command]
#[specta::specta]
pub fn fields_delete(
    state: State<'_, AppState>,
    sidecars: State<'_, crate::sidecar_cmd::SidecarState>,
    id: String,
) -> Result<(), CommandError> {
    let w = lock(&state)?;
    w.delete(&id)?;
    sidecars.stop_field(&id);
    Ok(())
}

/// The field this window shows, or `None` before onboarding has made one.
#[tauri::command]
#[specta::specta]
pub fn window_field(
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<Option<FieldDto>, CommandError> {
    let w = lock(&state)?;
    let Some(id) = w.windows.field_of(window.label()).map(str::to_string) else {
        return Ok(None);
    };
    let open_in = w.windows.windows_of(&id);
    Ok(Some(dto(w.fields.get(&id)?, open_in)))
}

/// Shows another field in this window.
#[tauri::command]
#[specta::specta]
pub fn window_switch_field(
    state: State<'_, AppState>,
    window: WebviewWindow,
    field_id: String,
) -> Result<(), CommandError> {
    let mut w = lock(&state)?;
    w.switch(window.label(), &field_id)?;
    remember_main(&state.paths, window.label(), &field_id);
    Ok(())
}

/// A further window showing the shell. Call it from an async command: creating a window from a
/// synchronous one can deadlock on Windows.
pub(crate) fn build_window(app: &AppHandle, label: &str) -> Result<(), CommandError> {
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title("Croft")
        .inner_size(1280.0, 800.0)
        .min_inner_size(800.0, 500.0);
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);
    // Windows and Linux: the shell draws the title bar and the window buttons (FR-2).
    #[cfg(not(target_os = "macos"))]
    let builder = builder.decorations(false);
    builder.build().map_err(|e| CommandError {
        code: "croft-host-window-create".into(),
        message: e.to_string(),
    })?;
    crate::app_icon::refresh(app);
    Ok(())
}

/// Set once the first-setup wizard is done, so closing its window then is not quitting.
static SETUP_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The first-setup wizard window (FR-64): the only window until it is done. It can be resized, so
/// large text fits.
pub(crate) fn build_setup_window(app: &AppHandle) -> Result<(), CommandError> {
    let builder =
        WebviewWindowBuilder::new(app, "setup", WebviewUrl::App("index.html?setup".into()))
            .title("Welcome to Croft")
            .inner_size(760.0, 640.0)
            .min_inner_size(520.0, 480.0)
            .center();
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.decorations(false);
    builder.build().map_err(|e| CommandError {
        code: "croft-host-window-create".into(),
        message: e.to_string(),
    })?;
    Ok(())
}

/// A window closed: closing the wizard before it is done quits, since there is nothing else yet.
pub fn setup_closed(app: &AppHandle, label: &str) {
    if label == "setup" && !SETUP_DONE.load(std::sync::atomic::Ordering::SeqCst) {
        app.exit(0);
    }
}

/// The wizard is done: the main window takes the field it made, shows, and reads it; the wizard
/// goes. Async because windows are changed from here.
#[tauri::command]
#[specta::specta]
pub async fn setup_finish(
    app: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<(), CommandError> {
    if window.label() != "setup" {
        return Err(CommandError {
            code: "croft-host-setup-notSetup".into(),
            message: "Only the first-setup window can finish setup.".into(),
        });
    }
    {
        let mut w = lock(&state)?;
        let field = w.windows.field_of("setup").map(str::to_string);
        w.windows.close("setup");
        if let Some(field) = field {
            w.switch("main", &field)?;
            remember_main(&state.paths, "main", &field);
        }
    }
    SETUP_DONE.store(true, std::sync::atomic::Ordering::SeqCst);
    let main = app.get_webview_window("main");
    if let Some(main) = &main {
        // The main shell was loaded before the field existed: read it again, then show it.
        let _ = main.eval("window.location.reload()");
        let _ = main.show();
        let _ = main.set_focus();
    }
    let _ = window.destroy();
    Ok(())
}

/// A note one window sends the others (Settings and the main window talk this way: what runs,
/// freeze and stop, the page to show). Typed here so the shell stays on its bindings (FR-80);
/// `payload` is JSON the receiving shell reads.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct ShellRelay {
    pub topic: String,
    pub payload: String,
}

/// Passes a note on to every window.
#[tauri::command]
#[specta::specta]
pub fn shell_relay(app: AppHandle, topic: String, payload: String) {
    use tauri_specta::Event as _;
    let _ = ShellRelay { topic, payload }.emit(&app);
}

const SETTINGS_FRAME: &str = "windows.settings_frame";

/// The Settings window's last size and position, as `w,h,x,y`.
fn saved_frame(paths: &Paths) -> Option<[f64; 4]> {
    let Ok(Some(SettingValue::String(text))) =
        Settings::new(paths.clone()).get(&Scope::Croft, SETTINGS_FRAME)
    else {
        return None;
    };
    let parts: Vec<f64> = text.split(',').filter_map(|p| p.parse().ok()).collect();
    <[f64; 4]>::try_from(parts).ok()
}

/// Remembers where the Settings window was when it was closed.
pub fn settings_closing(app: &AppHandle, window: &tauri::Window) {
    if window.label() != "settings" {
        return;
    }
    let (Ok(size), Ok(pos), Ok(scale)) = (
        window.inner_size(),
        window.outer_position(),
        window.scale_factor(),
    ) else {
        return;
    };
    if let Some(state) = app.try_state::<AppState>() {
        let text = format!(
            "{},{},{},{}",
            f64::from(size.width) / scale,
            f64::from(size.height) / scale,
            f64::from(pos.x) / scale,
            f64::from(pos.y) / scale
        );
        let _ = Settings::new(state.paths.clone()).set(
            &Scope::Croft,
            SETTINGS_FRAME,
            SettingValue::String(text),
        );
    }
}

/// Opens Settings (FR-65): one window for the whole app, showing the field of the window that
/// asked, on `page` when given. Asking again brings it forward. Async because windows are made
/// here.
#[tauri::command]
#[specta::specta]
pub async fn settings_open(
    app: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
    page: Option<String>,
) -> Result<(), CommandError> {
    {
        let mut w = lock(&state)?;
        let from = w.windows.field_of(window.label()).map(str::to_string);
        if let Some(field) = from {
            w.switch("settings", &field)?;
        }
    }
    if let Some(open) = app.get_webview_window("settings") {
        {
            use tauri_specta::Event as _;
            let _ = ShellRelay {
                topic: "settings-open".into(),
                payload: page.unwrap_or_default(),
            }
            .emit_to(&app, "settings");
        }
        let _ = open.show();
        let _ = open.set_focus();
        return Ok(());
    }
    let url = match &page {
        Some(p) if p.chars().all(|c| c.is_ascii_alphanumeric()) => {
            format!("index.html?settings={p}")
        }
        _ => "index.html?settings=look".to_string(),
    };
    let frame = saved_frame(&state.paths);
    let (width, height) = frame.map_or((900.0, 640.0), |f| (f[0].max(720.0), f[1].max(520.0)));
    let mut builder = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App(url.into()))
        .title("Settings")
        .inner_size(width, height)
        .min_inner_size(720.0, 520.0);
    builder = match frame {
        Some(f) => builder.position(f[2], f[3]),
        None => builder.center(),
    };
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.decorations(false);
    builder.build().map_err(|e| CommandError {
        code: "croft-host-window-create".into(),
        message: e.to_string(),
    })?;
    Ok(())
}

/// "New Window with Field": opens a second window showing `field_id` and returns its label.
/// Async because creating a window from a synchronous command can deadlock on Windows.
#[tauri::command]
#[specta::specta]
pub async fn window_new_with_field(
    app: AppHandle,
    state: State<'_, AppState>,
    field_id: String,
) -> Result<String, CommandError> {
    let label = lock(&state)?.new_window_with_field(&field_id)?;
    if let Err(e) = build_window(&app, &label) {
        // The window never existed, so it must not keep the field marked as open.
        lock(&state)?.windows.close(&label);
        return Err(e);
    }
    Ok(label)
}

/// A window closed: its field is no longer open there.
pub fn window_closed(app: &AppHandle, label: &str) {
    if let Some(state) = app.try_state::<AppState>()
        && let Ok(mut w) = state.workspace.lock()
    {
        w.windows.close(label);
    }
    // A window other than the first is gone for good: what its window-scoped sprouts saved for it
    // goes too (ADR-62). `main` keeps its state: it is the window that comes back at launch.
    if label != "main"
        && let Some(state) = app.try_state::<AppState>()
    {
        let _ = croft_core::projects::StateStore::new(state.paths.clone()).forget_window(label);
    }
}
