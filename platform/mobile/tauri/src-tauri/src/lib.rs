//! Simple Office Mobile — Tauri 2.0 Shell (Desktop + Android + iOS)

pub mod ipc;

use std::env;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{Emitter, Manager, WindowEvent};

use ipc::{
    invoke_roundtrip_reply, lifecycle_focus_action, resolve_runtime_mode, EmbeddedMobileEngine,
    OfficeProcessBridge, OfficeRenderEnvelope, ShellRuntimeMode,
};

static APP_BACKGROUNDED: AtomicBool = AtomicBool::new(false);

struct ShellState {
    mode: ShellRuntimeMode,
    platform: String,
    last_render_json: String,
    bridge: Option<OfficeProcessBridge>,
    engine: EmbeddedMobileEngine,
}

#[derive(Debug, Serialize)]
struct RuntimeInfo {
    mode: ShellRuntimeMode,
    platform: String,
    ipc_version: u64,
    protocol: &'static str,
}

#[tauri::command]
fn get_runtime_info(state: tauri::State<'_, Mutex<ShellState>>) -> RuntimeInfo {
    let guard = state.lock().expect("shell state lock");
    RuntimeInfo {
        mode: guard.mode,
        platform: guard.platform.clone(),
        ipc_version: ipc::OFFICE_IPC_VERSION,
        protocol: ipc::OFFICE_IPC_PROTOCOL,
    }
}

#[tauri::command]
fn invoke_roundtrip_ping(seq: u64) -> String {
    invoke_roundtrip_reply(seq)
}

#[tauri::command]
fn get_last_render(state: tauri::State<'_, Mutex<ShellState>>) -> String {
    let guard = state.lock().expect("shell state lock");
    guard.last_render_json.clone()
}

#[tauri::command]
fn send_office_event(
    event_json: String,
    state: tauri::State<'_, Mutex<ShellState>>,
) -> Result<String, String> {
    let mut guard = state.lock().map_err(|_| "shell state poisoned".to_string())?;
    let reply = if let Some(ref mut bridge) = guard.bridge {
        bridge.send_event(&event_json)?
    } else {
        guard.engine.handle_event(&event_json)?
    };
    if let Ok(env) = OfficeRenderEnvelope::parse_json(&reply) {
        guard.last_render_json = serde_json::to_string(&env).unwrap_or_else(|_| reply.clone());
    }
    Ok(reply)
}

fn current_platform() -> &'static str {
    if cfg!(target_os = "ios") {
        "ios"
    } else if cfg!(target_os = "android") {
        "android"
    } else {
        "desktop"
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let env_mode = env::var("SIMPLE_OFFICE_RUNTIME_MODE").ok();
    let mode = resolve_runtime_mode(cfg!(mobile), env_mode.as_deref());
    let platform = current_platform().to_string();
    let engine = EmbeddedMobileEngine::new(&platform, 390, 844);
    let fallback_json = serde_json::to_string(&engine.render_envelope()).unwrap_or_default();

    let (bridge, initial_json) = if mode == ShellRuntimeMode::Subprocess {
        if let Ok(bin_path) = env::var("SIMPLE_OFFICE_BINARY") {
            let ff = env::var("SIMPLE_OFFICE_FORM_FACTOR").unwrap_or_else(|_| "phone".to_string());
            match OfficeProcessBridge::spawn(&bin_path, &platform, &ff) {
                Ok((b, first)) => (Some(b), first),
                Err(_) => (None, fallback_json),
            }
        } else {
            (None, fallback_json)
        }
    } else {
        (None, fallback_json)
    };

    let state = Mutex::new(ShellState {
        mode,
        platform,
        last_render_json: initial_json,
        bridge,
        engine,
    });

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_runtime_info,
            invoke_roundtrip_ping,
            get_last_render,
            send_office_event
        ])
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(focused) => {
                let was_bg = APP_BACKGROUNDED.load(Ordering::SeqCst);
                if let Some(ev_json) = lifecycle_focus_action(was_bg, *focused) {
                    APP_BACKGROUNDED.store(!focused, Ordering::SeqCst);
                    let state = window.state::<Mutex<ShellState>>();
                    if let Ok(mut guard) = state.lock() {
                        let reply_res = if let Some(ref mut bridge) = guard.bridge {
                            bridge.send_event(ev_json)
                        } else {
                            guard.engine.handle_event(ev_json)
                        };
                        if let Ok(reply) = reply_res {
                            if let Ok(env) = OfficeRenderEnvelope::parse_json(&reply) {
                                guard.last_render_json =
                                    serde_json::to_string(&env).unwrap_or_else(|_| reply.clone());
                            }
                            let _ = window.emit("office-render", reply);
                        }
                    };
                }
            }
            WindowEvent::Resized(size) => {
                let resize_json = format!(
                    "{{\"type\":\"resize\",\"width\":{},\"height\":{}}}",
                    size.width, size.height
                );
                let state = window.state::<Mutex<ShellState>>();
                if let Ok(mut guard) = state.lock() {
                    let reply_res = if let Some(ref mut bridge) = guard.bridge {
                        bridge.send_event(&resize_json)
                    } else {
                        guard.engine.handle_event(&resize_json)
                    };
                    if let Ok(reply) = reply_res {
                        if let Ok(env) = OfficeRenderEnvelope::parse_json(&reply) {
                            guard.last_render_json =
                                serde_json::to_string(&env).unwrap_or_else(|_| reply.clone());
                        }
                        let _ = window.emit("office-render", reply);
                    }
                };
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running Simple Office Mobile Tauri 2.0 shell");
}
