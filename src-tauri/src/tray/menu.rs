//! 托盘右键菜单：最近对话、「更多」子菜单、设置 / 关于 / 退出。
//! 开发包额外露出「重新做一次引导」。

use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    AppHandle, Emitter, Manager,
};

use super::face_icon::TRAY_ID;
use super::menu_model::{
    listed_sessions, parse_session_item_id, session_item_id, split_recent, valid_session_id,
    TraySession,
};
use super::{persist_window_geometry, show_main_window};
use crate::memory::{db, MemoryStore};

const ID_SETTINGS: &str = "settings";
const ID_ABOUT: &str = "about";
const ID_ONBOARDING: &str = "onboarding-reset";
const ID_QUIT: &str = "quit";
const ID_MORE: &str = "more";

/// 前端启动或窗口再显示时取走；窗口尚未创建时事件会丢。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrayIntent {
    Session { id: String },
    Settings,
    About,
}

#[derive(Default)]
pub struct TrayMenuState {
    current_id: Mutex<String>,
    pending: Mutex<Option<TrayIntent>>,
}

impl TrayMenuState {
    fn current_id(&self) -> String {
        self.current_id
            .lock()
            .ok()
            .map(|g| g.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "default".into())
    }

    fn set_current_id(&self, id: String) {
        if let Ok(mut guard) = self.current_id.lock() {
            *guard = id;
        }
    }

    fn put_intent(&self, intent: TrayIntent) {
        if let Ok(mut guard) = self.pending.lock() {
            *guard = Some(intent);
        }
    }

    fn take_intent(&self) -> Option<TrayIntent> {
        self.pending.lock().ok().and_then(|mut g| g.take())
    }
}

pub fn install_state(app: &AppHandle) {
    app.manage(TrayMenuState::default());
}

pub fn build(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let listed = load_listed(app);
    let (recent, more) = split_recent(&listed);
    let current = app
        .try_state::<TrayMenuState>()
        .map(|s| s.current_id())
        .unwrap_or_else(|| "default".into());

    let menu = Menu::new(app)?;
    let mut held_checks: Vec<CheckMenuItem<tauri::Wry>> = Vec::new();

    for session in &recent {
        let item = session_check(app, session, &current)?;
        menu.append(&item)?;
        held_checks.push(item);
    }

    let mut more_checks: Vec<CheckMenuItem<tauri::Wry>> = Vec::new();
    if !more.is_empty() {
        let submenu = Submenu::with_id(app, ID_MORE, "更多", true)?;
        for session in &more {
            let item = session_check(app, session, &current)?;
            submenu.append(&item)?;
            more_checks.push(item);
        }
        menu.append(&submenu)?;
    }

    if !recent.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }

    let settings = MenuItem::with_id(app, ID_SETTINGS, "设置…", true, None::<&str>)?;
    let about = MenuItem::with_id(app, ID_ABOUT, "关于", true, None::<&str>)?;
    menu.append(&settings)?;
    menu.append(&about)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    if cfg!(debug_assertions) {
        let redo = MenuItem::with_id(app, ID_ONBOARDING, "重新做一次引导", true, None::<&str>)?;
        menu.append(&redo)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }

    let quit = MenuItem::with_id(app, ID_QUIT, "退出", true, None::<&str>)?;
    menu.append(&quit)?;

    // CheckMenuItem 句柄要活到 append 完成；Menu 自己会留一份原生项。
    drop(held_checks);
    drop(more_checks);
    Ok(menu)
}

pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return Ok(());
    };
    tray.set_menu(Some(build(app)?))?;
    Ok(())
}

pub fn on_event(app: &AppHandle, id: &str) {
    if let Some(session_id) = parse_session_item_id(id) {
        if session_is_listed(app, session_id) {
            dispatch(app, TrayIntent::Session {
                id: session_id.to_string(),
            });
        }
        return;
    }
    match id {
        ID_SETTINGS => dispatch(app, TrayIntent::Settings),
        ID_ABOUT => dispatch(app, TrayIntent::About),
        ID_ONBOARDING if cfg!(debug_assertions) => redo_onboarding(app),
        ID_QUIT => {
            persist_window_geometry(app);
            app.exit(0);
        }
        _ => {}
    }
}

#[tauri::command]
pub fn tray_take_intent(app: AppHandle) -> Option<TrayIntent> {
    app.try_state::<TrayMenuState>()
        .and_then(|s| s.take_intent())
}

#[tauri::command]
pub fn tray_sync_current_session(app: AppHandle, id: String) -> Result<(), String> {
    if !valid_session_id(&id) {
        return Err("invalid session id".into());
    }
    if let Some(state) = app.try_state::<TrayMenuState>() {
        state.set_current_id(id);
    }
    refresh(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn tray_refresh_menu(app: AppHandle) -> Result<(), String> {
    refresh(&app).map_err(|e| e.to_string())
}

fn dispatch(app: &AppHandle, intent: TrayIntent) {
    if let Some(state) = app.try_state::<TrayMenuState>() {
        state.put_intent(intent);
    }
    show_main_window(app);
    let _ = app.emit("tray:intent", ());
}

fn redo_onboarding(app: &AppHandle) {
    if let Some(store) = app.try_state::<MemoryStore>() {
        if let Ok(conn) = store.inner().write_guard() {
            let _ = db::remove_setting(&conn, "onboarding_done");
        }
    }
    show_main_window(app);
}

fn session_check(
    app: &AppHandle,
    session: &TraySession,
    current: &str,
) -> tauri::Result<CheckMenuItem<tauri::Wry>> {
    CheckMenuItem::with_id(
        app,
        session_item_id(&session.id),
        &session.label,
        true,
        session.id == current,
        None::<&str>,
    )
}

fn load_listed(app: &AppHandle) -> Vec<TraySession> {
    let Some(store) = app.try_state::<MemoryStore>() else {
        return Vec::new();
    };
    store
        .inner()
        .with_read(|conn| db::session_list(conn, false))
        .map(|rows| listed_sessions(&rows))
        .unwrap_or_default()
}

fn session_is_listed(app: &AppHandle, id: &str) -> bool {
    load_listed(app).iter().any(|s| s.id == id)
}
