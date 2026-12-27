//! IPC protocol contract and process bridge between the Tauri 2.0 shell and
//! Simple Office Mobile (`src/office/mobile/main.spl --ipc`).

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde::{Deserialize, Serialize};

pub const OFFICE_IPC_VERSION: u64 = 1;
pub const OFFICE_IPC_PROTOCOL: &str = "app://";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellRuntimeMode {
    InProcess,
    Subprocess,
}

/// Resolve runtime execution mode:
/// - `SIMPLE_OFFICE_RUNTIME_MODE=in_process` forces `InProcess`.
/// - `SIMPLE_OFFICE_RUNTIME_MODE=subprocess` forces `Subprocess` (desktop/dev only).
/// - Otherwise mobile (`cfg!(mobile)`) defaults to `InProcess` (App Store compliant)
///   and desktop defaults to `Subprocess`.
pub fn resolve_runtime_mode(is_mobile: bool, env_mode: Option<&str>) -> ShellRuntimeMode {
    if let Some(raw) = env_mode {
        let normalized = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "in_process" | "in-process" | "embedded" => return ShellRuntimeMode::InProcess,
            "subprocess" => {
                if !is_mobile {
                    return ShellRuntimeMode::Subprocess;
                }
            }
            _ => {}
        }
    }
    if is_mobile {
        ShellRuntimeMode::InProcess
    } else {
        ShellRuntimeMode::Subprocess
    }
}

/// Deterministic ping/pong round-trip reply (never a constant).
pub fn invoke_roundtrip_reply(seq: u64) -> String {
    format!("pong:{}", seq.saturating_mul(2).saturating_add(1))
}

/// Map window focus transitions to Simple Office Mobile lifecycle events.
pub fn lifecycle_focus_action(was_backgrounded: bool, now_focused: bool) -> Option<&'static str> {
    match (was_backgrounded, now_focused) {
        (false, false) => Some("{\"type\":\"lifecycle_suspend\"}"),
        (true, true) => Some("{\"type\":\"lifecycle_resume\"}"),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfficeSemanticMeta {
    pub device: String,
    pub nav: String,
    pub two_pane: bool,
    pub touch_min: i32,
    pub content_well_opaque: bool,
    pub content_well_blur_px: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfficeRenderEnvelope {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub ipc_version: u64,
    pub protocol: String,
    pub backend: String,
    pub platform: String,
    #[serde(default)]
    pub store_mode: String,
    pub form_factor: String,
    pub nav: String,
    #[serde(default)]
    pub active_tab: String,
    pub two_pane: bool,
    pub bare_mode: bool,
    #[serde(default)]
    pub modified: bool,
    pub loaded_count: i64,
    pub loaded_kb: i64,
    pub loaded_features: Vec<String>,
    pub theme: String,
    pub width: i32,
    pub height: i32,
    pub revision: i64,
    pub html: String,
    pub css: String,
    pub semantic: OfficeSemanticMeta,
}

impl OfficeRenderEnvelope {
    pub fn parse_json(raw: &str) -> Result<Self, String> {
        let env: Self =
            serde_json::from_str(raw.trim()).map_err(|e| format!("invalid render JSON: {e}"))?;
        if env.msg_type != "render" {
            return Err(format!("expected type='render', got '{}'", env.msg_type));
        }
        if env.ipc_version != OFFICE_IPC_VERSION {
            return Err(format!(
                "unsupported ipc_version {}, expected {}",
                env.ipc_version, OFFICE_IPC_VERSION
            ));
        }
        if !env.semantic.content_well_opaque || env.semantic.content_well_blur_px != 0 {
            return Err("Golden Material Layering Law violated on content well".to_string());
        }
        Ok(env)
    }

    pub fn fallback_bare_envelope(platform: &str, width: i32, height: i32) -> Self {
        let shortest = width.min(height);
        let (form_factor, nav, two_pane) = if shortest >= 600 {
            if width >= 960 && height >= 480 {
                ("tablet", "sidebar", true)
            } else if width >= 840 && height >= 480 {
                ("tablet", "rail", true)
            } else {
                ("tablet", "rail", false)
            }
        } else if height < 480 && width >= 392 {
            ("phone", "rail", false)
        } else {
            ("phone", "bottom", false)
        };
        let touch_min = if platform == "ios" || platform == "ipados" {
            44
        } else {
            48
        };
        let store_mode = if platform == "ios" || platform == "ipados" {
            "lazy_aot_capsule"
        } else {
            "dyn_smf"
        };
        let html = format!(
            "<div class=\"office-mobile-root\" data-device=\"{form_factor}\" data-nav=\"{nav}\" data-mode=\"bare\" data-theme=\"aqua_light\"><header class=\"office-topbar\"><span class=\"office-title\">Untitled.txt</span><span class=\"office-badge\">bare</span><button data-action=\"tab:features\">+ Feat</button></header><main class=\"office-workspace\"><section class=\"office-editor-column\"><textarea class=\"app-content-well office-bare-editor\" data-opaque=\"true\" data-blur=\"0\"></textarea><div class=\"office-statusbar\">Bare | Ln 1, Col 1 | 0w | 0KB</div></section></main></div>"
        );
        let css = format!(
            ":root{{--app-content-well:#FFFFFF;--color-text-primary:#1D1D1F;--touch-min:{touch_min}px;--radius-lg:12px;--radius-sm:6px;--ime-bottom:0px;}}.office-topbar,.office-nav{{background:rgba(248,250,252,0.82);backdrop-filter:blur(20px);}}.office-topbar button,.office-nav button{{min-width:var(--touch-min);min-height:var(--touch-min);}}.app-content-well{{background:var(--app-content-well);color:var(--color-text-primary);opacity:1;backdrop-filter:none;border:none;width:100%;height:100%;}}"
        );
        Self {
            msg_type: "render".to_string(),
            ipc_version: OFFICE_IPC_VERSION,
            protocol: OFFICE_IPC_PROTOCOL.to_string(),
            backend: "tauri2".to_string(),
            platform: platform.to_string(),
            store_mode: store_mode.to_string(),
            form_factor: form_factor.to_string(),
            nav: nav.to_string(),
            active_tab: "edit".to_string(),
            two_pane,
            bare_mode: true,
            modified: false,
            loaded_count: 0,
            loaded_kb: 0,
            loaded_features: Vec::new(),
            theme: "aqua_light".to_string(),
            width,
            height,
            revision: 0,
            html,
            css,
            semantic: OfficeSemanticMeta {
                device: form_factor.to_string(),
                nav: nav.to_string(),
                two_pane,
                touch_min,
                content_well_opaque: true,
                content_well_blur_px: 0,
            },
        }
    }
}

/// Optional desktop/dev subprocess bridge to `office_mobile_main --ipc`.
pub struct OfficeProcessBridge {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl OfficeProcessBridge {
    pub fn spawn(binary_path: &str, platform: &str, form_factor: &str) -> Result<(Self, String), String> {
        let mut child = Command::new(binary_path)
            .args([
                "--target",
                platform,
                "--form-factor",
                form_factor,
                "--ipc",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("failed to spawn '{binary_path}': {e}"))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "missing stdin pipe".to_string())?;
        let stdout_raw = child
            .stdout
            .take()
            .ok_or_else(|| "missing stdout pipe".to_string())?;
        let mut stdout = BufReader::new(stdout_raw);
        let mut first_line = String::new();
        stdout
            .read_line(&mut first_line)
            .map_err(|e| format!("failed reading initial render envelope: {e}"))?;
        if first_line.trim().is_empty() {
            return Err("office subprocess exited without emitting initial render".to_string());
        }
        Ok((
            Self {
                child,
                stdin,
                stdout,
            },
            first_line.trim().to_string(),
        ))
    }

    pub fn send_event(&mut self, event_json: &str) -> Result<String, String> {
        let clean = event_json.trim().replace('\n', " ");
        writeln!(self.stdin, "{clean}")
            .and_then(|()| self.stdin.flush())
            .map_err(|e| format!("failed writing IPC event: {e}"))?;
        let mut line = String::new();
        self.stdout
            .read_line(&mut line)
            .map_err(|e| format!("failed reading IPC response: {e}"))?;
        if line.trim().is_empty() {
            return Err("EOF from office IPC subprocess".to_string());
        }
        Ok(line.trim().to_string())
    }
}

impl Drop for OfficeProcessBridge {
    fn drop(&mut self) {
        let _ = writeln!(self.stdin, "{{\"type\":\"quit\"}}");
        let _ = self.stdin.flush();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_mode_enforces_in_process_on_mobile() {
        assert_eq!(resolve_runtime_mode(true, None), ShellRuntimeMode::InProcess);
        assert_eq!(
            resolve_runtime_mode(true, Some("subprocess")),
            ShellRuntimeMode::InProcess
        );
        assert_eq!(
            resolve_runtime_mode(false, None),
            ShellRuntimeMode::Subprocess
        );
        assert_eq!(
            resolve_runtime_mode(false, Some("in_process")),
            ShellRuntimeMode::InProcess
        );
    }

    #[test]
    fn invoke_roundtrip_is_deterministic() {
        assert_eq!(invoke_roundtrip_reply(0), "pong:1");
        assert_eq!(invoke_roundtrip_reply(20), "pong:41");
    }

    #[test]
    fn lifecycle_focus_transitions_map_correctly() {
        assert_eq!(
            lifecycle_focus_action(false, false),
            Some("{\"type\":\"lifecycle_suspend\"}")
        );
        assert_eq!(
            lifecycle_focus_action(true, true),
            Some("{\"type\":\"lifecycle_resume\"}")
        );
        assert_eq!(lifecycle_focus_action(false, true), None);
        assert_eq!(lifecycle_focus_action(true, false), None);
    }

    #[test]
    fn fallback_envelopes_cover_phone_and_tablet_layouts() {
        let phone = OfficeRenderEnvelope::fallback_bare_envelope("android", 390, 844);
        assert_eq!(phone.form_factor, "phone");
        assert_eq!(phone.nav, "bottom");
        assert!(!phone.two_pane);
        assert!(phone.bare_mode);
        assert_eq!(phone.loaded_count, 0);
        assert_eq!(phone.semantic.touch_min, 48);

        let phone_land = OfficeRenderEnvelope::fallback_bare_envelope("android", 844, 390);
        assert_eq!(phone_land.form_factor, "phone");
        assert_eq!(phone_land.nav, "rail");

        let tab_p = OfficeRenderEnvelope::fallback_bare_envelope("ios", 820, 1180);
        assert_eq!(tab_p.form_factor, "tablet");
        assert_eq!(tab_p.nav, "rail");
        assert!(!tab_p.two_pane);
        assert_eq!(tab_p.store_mode, "lazy_aot_capsule");
        assert_eq!(tab_p.semantic.touch_min, 44);

        let tab_l = OfficeRenderEnvelope::fallback_bare_envelope("ios", 1180, 820);
        assert_eq!(tab_l.form_factor, "tablet");
        assert_eq!(tab_l.nav, "sidebar");
        assert!(tab_l.two_pane);
    }

    #[test]
    fn parses_real_simple_office_render_envelope_and_rejects_blur_violation() {
        let sample = r#"{"type":"render","ipc_version":1,"protocol":"app://","backend":"tauri2","platform":"android","store_mode":"dyn_smf","form_factor":"phone","nav":"bottom","active_tab":"edit","two_pane":false,"bare_mode":true,"modified":false,"loaded_count":0,"loaded_kb":0,"loaded_features":[],"theme":"aqua_light","width":390,"height":844,"revision":0,"html":"<div class=\"office-mobile-root\"></div>","css":":root{--app-content-well:#FFFFFF;}","semantic":{"device":"phone","nav":"bottom","two_pane":false,"touch_min":48,"content_well_opaque":true,"content_well_blur_px":0}}"#;
        let parsed = OfficeRenderEnvelope::parse_json(sample).expect("valid envelope");
        assert_eq!(parsed.backend, "tauri2");
        assert_eq!(parsed.protocol, "app://");
        assert_eq!(parsed.loaded_count, 0);
        assert!(parsed.bare_mode);

        let bad_blur = sample.replace("\"content_well_blur_px\":0", "\"content_well_blur_px\":12");
        assert!(OfficeRenderEnvelope::parse_json(&bad_blur).is_err());

        let bad_ver = sample.replace("\"ipc_version\":1", "\"ipc_version\":99");
        assert!(OfficeRenderEnvelope::parse_json(&bad_ver).is_err());
    }
}
