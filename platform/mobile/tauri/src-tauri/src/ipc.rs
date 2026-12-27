//! IPC protocol contract and process bridge between the Tauri 2.0 shell and
//! Simple Office Mobile (`src/office/mobile/main.spl --ipc`).

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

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

#[derive(Debug, Clone, Copy)]
struct FeatureSpec {
    id: &'static str,
    title: &'static str,
    estimated_kb: i64,
    file_extensions: &'static [&'static str],
    trigger_commands: &'static [&'static str],
    dependencies: &'static [&'static str],
}

/// Mirrors `src/office/mobile/feature_manifest.spl` 1:1.
const FEATURE_CATALOG: &[FeatureSpec] = &[
    FeatureSpec {
        id: "office.editor.find_replace",
        title: "Find & Replace",
        estimated_kb: 24,
        file_extensions: &[],
        trigger_commands: &["find", "replace", "editor.find", "editor.replace"],
        dependencies: &[],
    },
    FeatureSpec {
        id: "office.markdown",
        title: "Markdown Preview",
        estimated_kb: 48,
        file_extensions: &[".md", ".markdown"],
        trigger_commands: &["md.preview", "md.toggle"],
        dependencies: &[],
    },
    FeatureSpec {
        id: "office.word.rich_text",
        title: "Rich Text Formatting",
        estimated_kb: 96,
        file_extensions: &[".rtf"],
        trigger_commands: &[
            "word.bold",
            "word.italic",
            "word.underline",
            "word.heading",
            "word.style",
        ],
        dependencies: &[],
    },
    FeatureSpec {
        id: "office.word.tables",
        title: "Tables",
        estimated_kb: 64,
        file_extensions: &[],
        trigger_commands: &["word.insert_table", "word.table_ops"],
        dependencies: &["office.word.rich_text"],
    },
    FeatureSpec {
        id: "office.word.outline",
        title: "Outline & TOC",
        estimated_kb: 40,
        file_extensions: &[],
        trigger_commands: &["word.outline", "word.toc"],
        dependencies: &["office.word.rich_text"],
    },
    FeatureSpec {
        id: "office.codec.ooxml_odf",
        title: "DOCX / ODT Codec",
        estimated_kb: 180,
        file_extensions: &[".docx", ".odt", ".fodt"],
        trigger_commands: &[
            "office.export_docx",
            "office.export_odt",
            "office.import_docx",
        ],
        dependencies: &["office.word.rich_text"],
    },
    FeatureSpec {
        id: "office.sheets.calc",
        title: "Spreadsheets (Calc)",
        estimated_kb: 240,
        file_extensions: &[".csv", ".xlsx", ".ods", ".fods"],
        trigger_commands: &["office.open_calc", "sheets.recalc"],
        dependencies: &[],
    },
    FeatureSpec {
        id: "office.slides.impress",
        title: "Presentations (Slides)",
        estimated_kb: 210,
        file_extensions: &[".pptx", ".odp", ".deck"],
        trigger_commands: &["office.open_slides", "slides.present"],
        dependencies: &[],
    },
    FeatureSpec {
        id: "office.mail",
        title: "Mail",
        estimated_kb: 110,
        file_extensions: &[".eml"],
        trigger_commands: &["office.open_mail", "mail.compose"],
        dependencies: &[],
    },
    FeatureSpec {
        id: "office.planner",
        title: "Planner",
        estimated_kb: 90,
        file_extensions: &[],
        trigger_commands: &["office.open_planner", "planner.task_add"],
        dependencies: &[],
    },
];

struct SuiteAppSpec {
    id: &'static str,
    icon: &'static str,
    name: &'static str,
    meta: &'static str,
}

const SUITE_APPS: &[SuiteAppSpec] = &[
    SuiteAppSpec { id: "office", icon: "OF", name: "Office", meta: "Bare Editor" },
    SuiteAppSpec { id: "word", icon: "WD", name: "Word", meta: "Rich Docs" },
    SuiteAppSpec { id: "sheets", icon: "SH", name: "Sheets", meta: "Calc Grid" },
    SuiteAppSpec { id: "slides", icon: "SL", name: "Slides", meta: "Decks" },
    SuiteAppSpec { id: "mail", icon: "ML", name: "Mail", meta: "Inbox" },
    SuiteAppSpec { id: "planner", icon: "PL", name: "Planner", meta: "Tasks" },
    SuiteAppSpec { id: "notes", icon: "NT", name: "Notes", meta: "Markdown" },
    SuiteAppSpec { id: "files", icon: "FL", name: "Files", meta: "Vault" },
    SuiteAppSpec { id: "pdf", icon: "PF", name: "PDF", meta: "Reader" },
    SuiteAppSpec { id: "terminal", icon: "TM", name: "Terminal", meta: "Shell" },
    SuiteAppSpec { id: "browser", icon: "BR", name: "Browser", meta: "Web" },
    SuiteAppSpec { id: "settings", icon: "ST", name: "Settings", meta: "Themes" },
];

fn find_feature(id: &str) -> Option<&'static FeatureSpec> {
    FEATURE_CATALOG.iter().find(|f| f.id == id)
}

fn find_features_for_extension(path: &str) -> Vec<&'static str> {
    let clean = path.trim().to_ascii_lowercase();
    if clean.is_empty() {
        return Vec::new();
    }
    let last_dot = clean.rfind('.');
    let last_slash = clean.rfind(['/', '\\']);
    let ext = match last_dot {
        Some(dot) if last_slash.map_or(true, |slash| dot > slash) => &clean[dot..],
        _ => return Vec::new(),
    };
    if ext == ".txt" {
        return Vec::new();
    }
    FEATURE_CATALOG
        .iter()
        .filter(|f| f.file_extensions.iter().any(|e| *e == ext))
        .map(|f| f.id)
        .collect()
}

fn find_feature_for_command(cmd: &str) -> Option<&'static str> {
    let norm = cmd.trim().to_ascii_lowercase();
    if norm.is_empty() {
        return None;
    }
    FEATURE_CATALOG
        .iter()
        .find(|f| f.trigger_commands.iter().any(|t| *t == norm))
        .map(|f| f.id)
}

fn visit_feature_dfs(
    current_id: &str,
    visiting: &mut Vec<String>,
    visited: &mut Vec<String>,
    order: &mut Vec<String>,
) -> Result<(), String> {
    if visited.iter().any(|id| id == current_id) {
        return Ok(());
    }
    if visiting.iter().any(|id| id == current_id) {
        return Err(format!("dependency cycle detected involving: {current_id}"));
    }
    let spec = find_feature(current_id)
        .ok_or_else(|| format!("missing dependency: {current_id}"))?;
    visiting.push(current_id.to_string());
    for dep in spec.dependencies {
        visit_feature_dfs(dep, visiting, visited, order)?;
    }
    visiting.pop();
    visited.push(current_id.to_string());
    order.push(current_id.to_string());
    Ok(())
}

fn resolve_load_order(target_id: &str) -> Result<Vec<String>, String> {
    if find_feature(target_id).is_none() {
        return Err(format!("unknown feature: {target_id}"));
    }
    let mut visiting = Vec::new();
    let mut visited = Vec::new();
    let mut order = Vec::new();
    visit_feature_dfs(target_id, &mut visiting, &mut visited, &mut order)?;
    Ok(order)
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn path_basename(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return "Untitled.txt".to_string();
    }
    trimmed
        .rsplit(['/', '\\'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("Untitled.txt")
        .to_string()
}

fn compute_breakpoints(platform: &str, width: i32, height: i32) -> (&'static str, &'static str, i32, bool, i32, &'static str) {
    let w = width.max(1);
    let h = height.max(1);
    let shortest = w.min(h);
    let is_short = h < 480;
    let device = if shortest >= 600 { "tablet" } else { "phone" };
    let rail_min = 72 + 320;

    let (nav, nav_width) = if is_short {
        if w > h && w >= rail_min {
            ("rail", 72)
        } else {
            ("bottom", 0)
        }
    } else if w < 600 {
        ("bottom", 0)
    } else if w < 840 {
        if w >= rail_min {
            ("rail", 72)
        } else {
            ("bottom", 0)
        }
    } else if w >= 960 {
        ("sidebar", 240)
    } else if w >= 792 {
        ("rail", 72)
    } else {
        ("sidebar", 240)
    };

    let avail_w = (w - nav_width).max(0);
    let two_pane = w >= 840 && !is_short && avail_w >= 720;

    let p = platform.trim().to_ascii_lowercase();
    let (touch_min, store_mode) = if p == "ios" || p == "ipados" {
        (44, "lazy_aot_capsule")
    } else {
        (48, "dyn_smf")
    };

    (device, nav, nav_width, two_pane, touch_min, store_mode)
}

fn generate_theme_css(theme_name: &str, touch_min: i32, ime_bottom: i32) -> String {
    let norm = theme_name.trim().to_ascii_lowercase();
    let (
        well_bg,
        well_secondary,
        accent,
        text_primary,
        text_secondary,
        border_outer,
        specular_inner,
        chrome_bg,
        chrome_blur,
        chrome_sat,
        radius_lg,
        radius_md,
        radius_sm,
        shadow_umbra,
        shadow_penumbra,
    ) = match norm.as_str() {
        "aqua_dark" => (
            "#1E1E20",
            "#252528",
            "#0A84FF",
            "#F5F5F7",
            "#B8B8C2",
            "rgba(0, 0, 0, 0.58)",
            "rgba(255, 255, 255, 0.14)",
            "rgba(30, 30, 34, 0.80)",
            "22px",
            "145%",
            "12px",
            "10px",
            "6px",
            "0 8px 24px rgba(0, 0, 0, 0.42)",
            "0 1px 3px rgba(0, 0, 0, 0.36)",
        ),
        "liquid_light" => (
            "#FCFDFE",
            "#F3F6FA",
            "#0071E3",
            "#0F172A",
            "#475569",
            "rgba(15, 23, 42, 0.12)",
            "rgba(255, 255, 255, 0.82)",
            "rgba(248, 251, 255, 0.76)",
            "28px",
            "185%",
            "22px",
            "14px",
            "10px",
            "0 8px 24px rgba(0, 0, 0, 0.08)",
            "0 1px 3px rgba(0, 0, 0, 0.06)",
        ),
        "liquid_dark" => (
            "#0D1322",
            "#121A2D",
            "#38BDF8",
            "#F1F5F9",
            "#94A3B8",
            "rgba(2, 6, 23, 0.62)",
            "rgba(226, 240, 255, 0.24)",
            "rgba(13, 19, 34, 0.78)",
            "28px",
            "190%",
            "22px",
            "14px",
            "10px",
            "0 10px 28px rgba(0, 0, 0, 0.48)",
            "0 1px 3px rgba(0, 0, 0, 0.40)",
        ),
        _ => (
            // aqua_light (default)
            "#FFFFFF",
            "#F5F5F7",
            "#007AFF",
            "#1D1D1F",
            "#4A4A52",
            "rgba(0, 0, 0, 0.12)",
            "rgba(255, 255, 255, 0.72)",
            "rgba(248, 250, 252, 0.82)",
            "20px",
            "140%",
            "12px",
            "10px",
            "6px",
            "0 8px 24px rgba(0, 0, 0, 0.08)",
            "0 1px 3px rgba(0, 0, 0, 0.06)",
        ),
    };

    format!(
        ":root{{--app-content-well:{well_bg};--app-content-well-secondary:{well_secondary};--color-accent:{accent};--color-text-primary:{text_primary};--color-text-secondary:{text_secondary};--glass-border-outer:{border_outer};--glass-specular-inner:{specular_inner};--chrome-bg:{chrome_bg};--chrome-blur:{chrome_blur};--chrome-sat:{chrome_sat};--radius-lg:{radius_lg};--radius-md:{radius_md};--radius-sm:{radius_sm};--shadow-umbra:{shadow_umbra};--shadow-penumbra:{shadow_penumbra};--touch-min:{touch_min}px;--ime-bottom:{ime_bottom}px;}}\
body{{background:var(--app-content-well-secondary);color:var(--color-text-primary);}}\
.office-topbar,.office-nav,.office-ime-strip,.office-inspector{{background:var(--chrome-bg);backdrop-filter:blur(var(--chrome-blur)) saturate(var(--chrome-sat));-webkit-backdrop-filter:blur(var(--chrome-blur)) saturate(var(--chrome-sat));border-color:var(--glass-border-outer);box-shadow:inset 0 1px 0 var(--glass-specular-inner);}}\
.office-topbar button,.office-nav button,.office-ime-strip button,.office-feature-toolbar button,.suite-theme-strip button{{min-width:var(--touch-min);min-height:var(--touch-min);border-radius:var(--radius-sm);border-color:var(--glass-border-outer);}}\
.office-topbar{{padding-top:env(safe-area-inset-top);}}\
.office-bottom-bar,.office-ime-strip{{padding-bottom:max(env(safe-area-inset-bottom),var(--ime-bottom));}}\
.office-list-pane,.office-drawer,.office-contextual-panel,.suite-card-panel{{background:var(--app-content-well-secondary);border-color:var(--glass-border-outer);}}\
.suite-app-card{{background:var(--app-content-well);border-color:var(--glass-border-outer);border-radius:var(--radius-md);box-shadow:var(--shadow-penumbra);}}\
.suite-app-icon{{background:var(--color-accent);color:#FFFFFF;border-radius:var(--radius-sm);}}\
.office-badge,.suite-status-pill{{border-color:var(--glass-border-outer);color:var(--color-text-secondary);}}\
.office-feature-meta,.suite-app-meta,.office-statusbar{{color:var(--color-text-secondary);}}\
button:focus-visible{{outline:2px solid var(--color-accent);outline-offset:1px;}}\
.app-content-well{{background:var(--app-content-well);color:var(--color-text-primary);opacity:1;backdrop-filter:none;-webkit-backdrop-filter:none;border:none;width:100%;height:100%;}}"
    )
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
        let cleaned = raw.trim_start_matches('\u{FEFF}').trim();
        let env: Self =
            serde_json::from_str(cleaned).map_err(|e| format!("invalid render JSON: {e}"))?;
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
        let (form_factor, nav, _nav_w, two_pane, touch_min, store_mode) =
            compute_breakpoints(platform, width, height);
        let html = format!(
            "<div class=\"office-mobile-root\" data-device=\"{form_factor}\" data-nav=\"{nav}\" data-mode=\"bare\" data-theme=\"aqua_light\"><header class=\"office-topbar\"><span class=\"office-title\">Untitled.txt</span><span class=\"office-badge\">bare</span><button data-action=\"tab:features\">+ Feat</button></header><main class=\"office-workspace\"><section class=\"office-editor-column\"><textarea class=\"app-content-well office-bare-editor\" data-opaque=\"true\" data-blur=\"0\"></textarea><div class=\"office-statusbar\">Bare | Ln 1, Col 1 | 0w | 0KB</div></section></main></div>"
        );
        let css = generate_theme_css("aqua_light", touch_min, 0);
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

/// Interactive in-process mobile engine matching `src/office/mobile/app.spl`,
/// `layout.spl`, `feature_manifest.spl`, and `tauri_host.spl`.
#[derive(Debug, Clone)]
pub struct EmbeddedMobileEngine {
    pub platform: String,
    pub width: i32,
    pub height: i32,
    pub theme: String,
    pub active_app: String,
    pub active_tab: String,
    pub title: String,
    pub text: String,
    pub loaded_features: Vec<String>,
    pub revision: i64,
    pub modified: bool,
    pub suspended: bool,
    pub panel_title: String,
    pub panel_text: String,
    pub last_snapshot: String,
    pub quit_requested: bool,
    ime_bottom: i32,
}

impl EmbeddedMobileEngine {
    pub fn new(platform: &str, width: i32, height: i32) -> Self {
        Self {
            platform: platform.trim().to_ascii_lowercase(),
            width: width.max(1),
            height: height.max(1),
            theme: "aqua_light".to_string(),
            active_app: "office".to_string(),
            active_tab: "edit".to_string(),
            title: "Untitled.txt".to_string(),
            text: String::new(),
            loaded_features: Vec::new(),
            revision: 0,
            modified: false,
            suspended: false,
            panel_title: String::new(),
            panel_text: String::new(),
            last_snapshot: String::new(),
            quit_requested: false,
            ime_bottom: 0,
        }
    }

    pub fn loaded_kb(&self) -> i64 {
        self.loaded_features
            .iter()
            .filter_map(|id| find_feature(id).map(|s| s.estimated_kb))
            .sum()
    }

    fn is_loaded(&self, feature_id: &str) -> bool {
        self.loaded_features.iter().any(|id| id == feature_id)
    }

    fn load_feature(&mut self, feature_id: &str) -> Result<i64, String> {
        let id = feature_id.trim();
        let order = resolve_load_order(id)?;
        for dep_id in order {
            if !self.is_loaded(&dep_id) {
                self.loaded_features.push(dep_id);
            }
        }
        let total_kb = self.loaded_kb();
        self.panel_title = "Feature Loaded".to_string();
        self.panel_text = format!("{id} ({total_kb} KB total)");
        Ok(total_kb)
    }

    fn has_loaded_dependent(&self, feature_id: &str) -> Option<&'static str> {
        for loaded_id in &self.loaded_features {
            if loaded_id == feature_id {
                continue;
            }
            if let Some(spec) = find_feature(loaded_id) {
                if spec.dependencies.iter().any(|d| *d == feature_id) {
                    return Some(spec.id);
                }
            }
        }
        None
    }

    fn unload_feature(&mut self, feature_id: &str) -> Result<i64, String> {
        let id = feature_id.trim();
        let spec = find_feature(id).ok_or_else(|| format!("unknown feature: {id}"))?;
        if !self.is_loaded(id) {
            return Ok(0);
        }
        if let Some(dep_by) = self.has_loaded_dependent(id) {
            return Err(format!(
                "cannot unload '{id}': required by active feature '{dep_by}'"
            ));
        }
        self.loaded_features.retain(|f| f != id);
        self.panel_title = "Feature Unloaded".to_string();
        self.panel_text = format!("{id} (-{} KB)", spec.estimated_kb);
        Ok(spec.estimated_kb)
    }

    fn evict_all_features(&mut self) -> usize {
        let mut evicted = 0usize;
        loop {
            let victim = self
                .loaded_features
                .iter()
                .rev()
                .find(|id| self.has_loaded_dependent(id).is_none())
                .cloned();
            match victim {
                Some(id) => {
                    self.loaded_features.retain(|f| f != &id);
                    evicted += 1;
                }
                None => break,
            }
        }
        if evicted > 0 {
            self.panel_title = "Memory Reclaimed".to_string();
            self.panel_text = format!("Evicted {evicted} feature(s)");
        }
        evicted
    }

    fn handle_command(&mut self, raw_cmd: &str) -> Result<(), String> {
        let cmd = raw_cmd.trim();
        let norm = cmd.to_ascii_lowercase();
        if norm == "undo" || norm == "redo" {
            return Ok(());
        }
        if norm == "save" {
            self.modified = false;
            self.panel_title = "Saved".to_string();
            self.panel_text = format!("Saved {}", self.title);
            return Ok(());
        }
        if norm == "dismiss_panel" {
            self.panel_title.clear();
            self.panel_text.clear();
            return Ok(());
        }
        if let Some(rest) = norm.strip_prefix("feature_load:") {
            let _ = self.load_feature(rest)?;
            return Ok(());
        }
        if let Some(rest) = norm.strip_prefix("feature_unload:") {
            let _ = self.unload_feature(rest)?;
            return Ok(());
        }
        if let Some(rest) = cmd.strip_prefix("new_doc:") {
            let t = rest.trim();
            self.title = if t.is_empty() {
                "Untitled.txt".to_string()
            } else {
                t.to_string()
            };
            self.text.clear();
            self.modified = false;
            self.revision += 1;
            self.active_tab = "edit".to_string();
            return Ok(());
        }
        if let Some(fid) = find_feature_for_command(&norm) {
            let _ = self.load_feature(fid)?;
            self.panel_title = norm.clone();
            self.panel_text = format!("builtin:{fid}:{norm}:len={}", self.text.len());
            return Ok(());
        }
        Err(format!("unknown command: {cmd}"))
    }

    fn word_count(&self) -> usize {
        self.text.split_whitespace().count()
    }

    fn cursor_line_col(&self) -> (usize, usize) {
        let mut line = 1usize;
        let mut col = 1usize;
        for ch in self.text.chars() {
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        (line, col)
    }

    fn render_envelope_json(&self) -> Result<String, String> {
        serde_json::to_string(&self.render_envelope())
            .map_err(|e| format!("failed serializing render envelope: {e}"))
    }

    pub fn handle_event(&mut self, event_json: &str) -> Result<String, String> {
        let trimmed = event_json.trim_start_matches('\u{FEFF}').trim();
        if trimmed.is_empty() {
            return self.render_envelope_json();
        }
        let val: Value =
            serde_json::from_str(trimmed).map_err(|e| format!("invalid event JSON: {e}"))?;
        let ev_type = val
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let payload = val
            .get("payload")
            .and_then(Value::as_str)
            .unwrap_or("");
        let arg1 = val.get("arg1").and_then(Value::as_str).unwrap_or("");

        match ev_type.as_str() {
            "text_input" | "text" | "ime_commit" => {
                self.text.push_str(payload);
                self.revision += 1;
                self.modified = true;
            }
            "ime_compose" | "ime_cancel" => {}
            "backspace" => {
                if self.text.pop().is_some() {
                    self.revision += 1;
                    self.modified = true;
                }
            }
            "open_file" => {
                if !payload.trim().is_empty() {
                    self.title = path_basename(payload);
                    self.text = arg1.to_string();
                    self.panel_title.clear();
                    self.panel_text.clear();
                    self.modified = false;
                    self.revision += 1;
                    for fid in find_features_for_extension(payload) {
                        let _ = self.load_feature(fid)?;
                    }
                } else {
                    self.text = arg1.to_string();
                    self.modified = true;
                    self.revision += 1;
                }
            }
            "new_doc" => {
                let t = payload.trim();
                self.title = if t.is_empty() {
                    "Untitled.txt".to_string()
                } else {
                    t.to_string()
                };
                self.text.clear();
                self.panel_title.clear();
                self.panel_text.clear();
                self.active_tab = "edit".to_string();
                self.modified = false;
                self.revision += 1;
            }
            "save_file" | "save" => {
                if !payload.trim().is_empty() {
                    self.title = path_basename(payload);
                }
                self.modified = false;
                self.panel_title = "Saved".to_string();
                self.panel_text = format!("Saved {}", self.title);
            }
            "tab" => {
                let t = payload.trim().to_ascii_lowercase();
                if !t.is_empty() {
                    self.active_tab = t;
                }
            }
            "app_switch" => {
                let app = payload.trim().to_ascii_lowercase();
                self.active_app = if app.is_empty() {
                    "office".to_string()
                } else {
                    app
                };
                if self.active_app != "office" && self.active_tab == "apps" {
                    self.active_tab = "edit".to_string();
                }
            }
            "select_item" => {
                if !payload.trim().is_empty() {
                    self.panel_title = self.active_app.clone();
                    self.panel_text = payload.to_string();
                }
            }
            "feature_load" | "load" => {
                let _ = self.load_feature(payload)?;
            }
            "feature_unload" | "unload" => {
                let _ = self.unload_feature(payload)?;
            }
            "resize" => {
                if let Some(w) = val.get("width").and_then(Value::as_i64) {
                    self.width = (w as i32).max(1);
                }
                if let Some(h) = val.get("height").and_then(Value::as_i64) {
                    self.height = (h as i32).max(1);
                }
            }
            "safe_insets" => {
                if let Some(ime) = val.get("ime_bottom").and_then(Value::as_i64) {
                    self.ime_bottom = (ime as i32).max(0);
                }
            }
            "theme_change" | "theme" => {
                let next = payload.trim().to_ascii_lowercase();
                if !next.is_empty() {
                    self.theme = next;
                }
            }
            "memory_warning" => {
                let _ = self.evict_all_features();
            }
            "lifecycle_suspend" | "suspend" => {
                self.suspended = true;
                self.last_snapshot = format!(
                    "title={};rev={};len={};feats={};tab={}",
                    self.title,
                    self.revision,
                    self.text.len(),
                    self.loaded_features.len(),
                    self.active_tab
                );
            }
            "lifecycle_resume" | "resume" => {
                self.suspended = false;
            }
            "dismiss_panel" => {
                self.panel_title.clear();
                self.panel_text.clear();
            }
            "command" | "cmd" => {
                self.handle_command(payload)?;
            }
            "back" => {
                if !self.panel_title.is_empty() {
                    self.panel_title.clear();
                    self.panel_text.clear();
                } else if self.active_tab != "edit" {
                    self.active_tab = "edit".to_string();
                } else if self.active_app != "office" {
                    self.active_app = "office".to_string();
                }
            }
            "quit" | "exit" => {
                self.quit_requested = true;
                return Ok("{\"type\":\"quit\",\"ok\":true}".to_string());
            }
            _ => {}
        }

        self.render_envelope_json()
    }

    pub fn render_envelope(&self) -> OfficeRenderEnvelope {
        let (device, nav, nav_width, two_pane, touch_min, store_mode) =
            compute_breakpoints(&self.platform, self.width, self.height);
        let bare_mode = self.loaded_features.is_empty();
        let rich_text_loaded = self.is_loaded("office.word.rich_text");
        let loaded_kb = self.loaded_kb();
        let loaded_count = self.loaded_features.len() as i64;
        let mode_attr = if bare_mode { "bare" } else { "rich" };
        let (ln, col) = self.cursor_line_col();
        let words = self.word_count();
        let status_line = if bare_mode {
            format!("Bare | Ln {ln}, Col {col} | {words}w | {loaded_kb}KB")
        } else {
            format!("Rich({loaded_count}) | Ln {ln}, Col {col} | {words}w | {loaded_kb}KB")
        };

        let safe_title = escape_html(&self.title);
        let safe_text = escape_html(&self.text);
        let safe_theme = escape_html(&self.theme);
        let safe_tab = escape_html(&self.active_tab);
        let safe_app = escape_html(&self.active_app);
        let safe_status = escape_html(&status_line);

        let nav_html = match nav {
            "sidebar" => format!(
                "<aside class=\"office-nav office-sidebar\" data-nav=\"sidebar\" style=\"width:{nav_width}px\"><button data-action=\"tab:apps\">Apps</button><button data-action=\"tab:files\">Files</button><button data-action=\"tab:edit\">Edit</button><button data-action=\"tab:features\">+ Feature</button></aside>"
            ),
            "rail" => format!(
                "<aside class=\"office-nav office-rail\" data-nav=\"rail\" style=\"width:{nav_width}px\"><button data-action=\"tab:apps\">A</button><button data-action=\"tab:files\">F</button><button data-action=\"tab:edit\">E</button><button data-action=\"tab:features\">+</button></aside>"
            ),
            _ => String::new(),
        };

        let files_pane_html = format!(
            "<div class=\"office-files-pane\"><button data-cmd=\"new_doc:Untitled.txt\">+ New Bare Doc</button><ul class=\"office-recent-list\"><li class=\"office-recent-empty\">{safe_title}</li></ul></div>"
        );

        let outline_html = if two_pane {
            format!("<section class=\"office-list-pane\" aria-label=\"Files and Outline\">{files_pane_html}</section>")
        } else {
            String::new()
        };

        let toolbar_html = if !bare_mode && rich_text_loaded {
            "<div class=\"office-feature-toolbar\" role=\"toolbar\"><button data-cmd=\"word.bold\">B</button><button data-cmd=\"word.italic\">I</button><button data-cmd=\"word.heading\">H1</button><button data-cmd=\"word.insert_table\">Table</button><button data-cmd=\"find\">Find</button></div>".to_string()
        } else {
            String::new()
        };

        let mut center_overlay = String::new();
        if self.active_tab == "features" {
            let mut items = String::new();
            for spec in FEATURE_CATALOG {
                let loaded = self.is_loaded(spec.id);
                let state = if loaded { "loaded" } else { "dormant" };
                let btn = if loaded {
                    format!("<button data-cmd=\"feature_unload:{}\">Unload</button>", spec.id)
                } else {
                    format!("<button data-cmd=\"feature_load:{}\">Load</button>", spec.id)
                };
                items.push_str(&format!(
                    "<li class=\"office-feature-item\" data-feature=\"{}\" data-state=\"{state}\"><span class=\"office-feature-title\">{}</span><span class=\"office-feature-meta\">{state} · {}KB · {store_mode}</span>{btn}</li>",
                    spec.id,
                    escape_html(spec.title),
                    spec.estimated_kb
                ));
            }
            center_overlay.push_str(&format!(
                "<section class=\"office-drawer office-feature-drawer\" aria-label=\"Feature Loader\"><h3>Dynamic Features</h3><ul class=\"office-feature-list\">{items}</ul></section>"
            ));
        } else if self.active_tab == "files" && !two_pane {
            center_overlay.push_str(&format!(
                "<section class=\"office-drawer office-files-drawer\" aria-label=\"Recent Files\"><h3>Files</h3>{files_pane_html}</section>"
            ));
        } else if self.active_tab == "apps" {
            let mut cards = String::new();
            for app in SUITE_APPS {
                let active_cls = if self.active_app == app.id {
                    " suite-app-card-active"
                } else {
                    ""
                };
                cards.push_str(&format!(
                    "<button class=\"suite-app-card{active_cls}\" data-app=\"{}\"><span class=\"suite-app-icon\">{}</span><span class=\"suite-app-name\">{}</span><span class=\"suite-app-meta\">{}</span></button>",
                    app.id, app.icon, app.name, app.meta
                ));
            }
            center_overlay.push_str(&format!(
                "<section class=\"office-drawer suite-card-panel\" aria-label=\"Mobile Suite Launcher\"><div class=\"suite-theme-strip\"><button data-theme=\"aqua_light\">Aqua L</button><button data-theme=\"aqua_dark\">Aqua D</button><button data-theme=\"liquid_light\">Liquid L</button><button data-theme=\"liquid_dark\">Liquid D</button></div><div class=\"suite-launcher-grid\">{cards}</div></section>"
            ));
        }

        let panel_html = if !self.panel_title.is_empty() {
            format!(
                "<div class=\"office-contextual-panel\" role=\"region\" aria-label=\"{}\"><div class=\"office-panel-header\"><strong>{}</strong><button data-cmd=\"dismiss_panel\">Close</button></div><pre class=\"office-panel-body\">{}</pre></div>",
                escape_html(&self.panel_title),
                escape_html(&self.panel_title),
                escape_html(&self.panel_text)
            )
        } else {
            String::new()
        };

        let show_inspector = two_pane && self.width >= 960 && !bare_mode;
        let inspector_html = if show_inspector {
            let body = if !panel_html.is_empty() {
                panel_html
            } else {
                format!("<div class=\"office-inspector-meta\">Features: {loaded_count}</div>")
            };
            format!("<aside class=\"office-inspector\" aria-label=\"Inspector\">{body}</aside>")
        } else {
            if !panel_html.is_empty() {
                center_overlay.push_str(&panel_html);
            }
            String::new()
        };

        let bottom_html = if self.ime_bottom > 0 {
            "<footer class=\"office-ime-strip\" role=\"toolbar\"><button data-cmd=\"undo\">Undo</button><button data-cmd=\"redo\">Redo</button><button data-cmd=\"find\">Find+</button><button data-cmd=\"word.bold\">Rich+</button></footer>".to_string()
        } else if nav == "bottom" {
            "<nav class=\"office-nav office-bottom-bar\" data-nav=\"bottom\"><button data-action=\"tab:apps\">Apps</button><button data-action=\"tab:files\">Files</button><button data-action=\"tab:edit\">Edit</button><button data-action=\"tab:features\">+</button></nav>".to_string()
        } else {
            String::new()
        };

        let html = format!(
            "<div class=\"office-mobile-root\" data-device=\"{device}\" data-nav=\"{nav}\" data-mode=\"{mode_attr}\" data-tab=\"{safe_tab}\" data-app=\"{safe_app}\" data-theme=\"{safe_theme}\" data-two-pane=\"{two_pane}\">\
<header class=\"office-topbar\"><span class=\"office-title\">{safe_title}</span><span class=\"office-badge\">{mode_attr}</span><button data-action=\"tab:features\">+ Feat</button></header>\
<main class=\"office-workspace\">{nav_html}{outline_html}\
<section class=\"office-editor-column\">{toolbar_html}{center_overlay}<textarea class=\"app-content-well office-bare-editor\" aria-label=\"Document editor\" data-opaque=\"true\" data-blur=\"0\">{safe_text}</textarea><div class=\"office-statusbar\">{safe_status}</div></section>\
{inspector_html}</main>{bottom_html}</div>"
        );
        let css = generate_theme_css(&self.theme, touch_min, self.ime_bottom);

        OfficeRenderEnvelope {
            msg_type: "render".to_string(),
            ipc_version: OFFICE_IPC_VERSION,
            protocol: OFFICE_IPC_PROTOCOL.to_string(),
            backend: "tauri2".to_string(),
            platform: self.platform.clone(),
            store_mode: store_mode.to_string(),
            form_factor: device.to_string(),
            nav: nav.to_string(),
            active_tab: self.active_tab.clone(),
            two_pane,
            bare_mode,
            modified: self.modified,
            loaded_count,
            loaded_kb,
            loaded_features: self.loaded_features.clone(),
            theme: self.theme.clone(),
            width: self.width,
            height: self.height,
            revision: self.revision,
            html,
            css,
            semantic: OfficeSemanticMeta {
                device: device.to_string(),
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
    pub fn spawn(
        binary_path: &str,
        platform: &str,
        form_factor: &str,
    ) -> Result<(Self, String), String> {
        let mut child = Command::new(binary_path)
            .args(["--target", platform, "--form-factor", form_factor, "--ipc"])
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
        let mut drain = String::new();
        let _ = self.stdout.read_line(&mut drain);

        let mut exited = false;
        for _ in 0..20 {
            match self.child.try_wait() {
                Ok(Some(_)) => {
                    exited = true;
                    break;
                }
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(_) => break,
            }
        }
        if !exited {
            let _ = self.child.kill();
        }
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

    #[test]
    fn embedded_engine_lifecycle_deps_breakpoints_theme_and_memory() {
        let mut engine = EmbeddedMobileEngine::new("android", 390, 844);
        let init = engine.render_envelope();
        assert_eq!(init.form_factor, "phone");
        assert_eq!(init.nav, "bottom");
        assert!(init.bare_mode);
        assert_eq!(init.loaded_count, 0);
        assert_eq!(init.loaded_kb, 0);
        assert!(init.semantic.content_well_opaque);
        assert_eq!(init.semantic.content_well_blur_px, 0);

        // Text input with leading UTF-8 BOM
        let r_txt = engine
            .handle_event("\u{FEFF}{\"type\":\"text_input\",\"payload\":\"Embedded hello\"}")
            .expect("text input ok");
        let e_txt = OfficeRenderEnvelope::parse_json(&r_txt).expect("valid render");
        assert_eq!(e_txt.revision, 1);
        assert!(e_txt.html.contains("Embedded hello"));

        // Feature load with dependency auto-resolution: tables -> rich_text (64 + 96 = 160 KB)
        let r_load = engine
            .handle_event("{\"type\":\"feature_load\",\"payload\":\"office.word.tables\"}")
            .expect("load tables ok");
        let e_load = OfficeRenderEnvelope::parse_json(&r_load).expect("valid render");
        assert_eq!(e_load.loaded_count, 2);
        assert_eq!(e_load.loaded_kb, 160);
        assert!(!e_load.bare_mode);
        assert!(e_load
            .loaded_features
            .contains(&"office.word.rich_text".to_string()));
        assert!(e_load
            .loaded_features
            .contains(&"office.word.tables".to_string()));

        // Unloading rich_text must fail while tables depends on it
        let unload_err = engine.handle_event(
            "{\"type\":\"feature_unload\",\"payload\":\"office.word.rich_text\"}",
        );
        assert!(unload_err.is_err());

        // Resize to tablet landscape sidebar two-pane
        let r_resize = engine
            .handle_event("{\"type\":\"resize\",\"width\":1180,\"height\":820}")
            .expect("resize ok");
        let e_resize = OfficeRenderEnvelope::parse_json(&r_resize).expect("valid render");
        assert_eq!(e_resize.form_factor, "tablet");
        assert_eq!(e_resize.nav, "sidebar");
        assert!(e_resize.two_pane);

        // Theme change to liquid_dark
        let r_theme = engine
            .handle_event("{\"type\":\"theme_change\",\"payload\":\"liquid_dark\"}")
            .expect("theme ok");
        let e_theme = OfficeRenderEnvelope::parse_json(&r_theme).expect("valid render");
        assert_eq!(e_theme.theme, "liquid_dark");
        assert!(e_theme.css.contains("--app-content-well:#0D1322"));
        assert!(e_theme.css.contains("--color-accent:#38BDF8"));

        // Memory warning evicts cleanly back to bare 0KB
        let r_mem = engine
            .handle_event("{\"type\":\"memory_warning\"}")
            .expect("memory warning ok");
        let e_mem = OfficeRenderEnvelope::parse_json(&r_mem).expect("valid render");
        assert_eq!(e_mem.loaded_count, 0);
        assert_eq!(e_mem.loaded_kb, 0);
        assert!(e_mem.bare_mode);

        // Suspend / resume preserves text & revision
        let _ = engine
            .handle_event("{\"type\":\"lifecycle_suspend\"}")
            .expect("suspend ok");
        assert!(engine.suspended);
        let r_res = engine
            .handle_event("{\"type\":\"lifecycle_resume\"}")
            .expect("resume ok");
        assert!(!engine.suspended);
        let e_res = OfficeRenderEnvelope::parse_json(&r_res).expect("valid render");
        assert_eq!(e_res.revision, 1);
        assert!(e_res.html.contains("Embedded hello"));
    }

    #[test]
    fn live_simple_office_binary_ipc_roundtrip() -> Result<(), String> {
        let bin_path = match std::env::var("SIMPLE_OFFICE_BINARY") {
            Ok(val) if !val.trim().is_empty() => val,
            _ => {
                println!("SKIP: SIMPLE_OFFICE_BINARY not set");
                return Ok(());
            }
        };

        let (mut bridge, first_line) = OfficeProcessBridge::spawn(&bin_path, "android", "phone")?;
        let initial = OfficeRenderEnvelope::parse_json(&first_line)?;
        assert_eq!(initial.form_factor, "phone");
        assert_eq!(initial.nav, "bottom");
        assert!(initial.bare_mode);
        assert_eq!(initial.loaded_count, 0);
        assert!(initial.semantic.content_well_opaque);
        assert_eq!(initial.semantic.content_well_blur_px, 0);

        let r1 = bridge
            .send_event("\u{FEFF}{\"type\":\"text_input\",\"payload\":\"Rust bridge hello\"}")?;
        let e1 = OfficeRenderEnvelope::parse_json(&r1)?;
        assert_eq!(e1.revision, 1);
        assert!(e1.html.contains("Rust bridge hello"));

        let r2 = bridge.send_event("{\"type\":\"tab\",\"payload\":\"features\"}")?;
        let e2 = OfficeRenderEnvelope::parse_json(&r2)?;
        assert_eq!(e2.active_tab, "features");
        assert!(e2.html.contains("office-feature-drawer"));

        let r3 =
            bridge.send_event("{\"type\":\"feature_load\",\"payload\":\"office.word.tables\"}")?;
        let e3 = OfficeRenderEnvelope::parse_json(&r3)?;
        assert_eq!(e3.loaded_count, 2);
        assert!(!e3.bare_mode);

        let r4 = bridge.send_event("{\"type\":\"resize\",\"width\":1180,\"height\":820}")?;
        let e4 = OfficeRenderEnvelope::parse_json(&r4)?;
        assert_eq!(e4.form_factor, "tablet");
        assert_eq!(e4.nav, "sidebar");
        assert!(e4.two_pane);

        let r5 = bridge.send_event("{\"type\":\"theme_change\",\"payload\":\"liquid_dark\"}")?;
        let e5 = OfficeRenderEnvelope::parse_json(&r5)?;
        assert_eq!(e5.theme, "liquid_dark");

        let r6 = bridge.send_event("{\"type\":\"memory_warning\"}")?;
        let e6 = OfficeRenderEnvelope::parse_json(&r6)?;
        assert_eq!(e6.loaded_count, 0);
        assert_eq!(e6.loaded_kb, 0);
        assert!(e6.bare_mode);

        let _ = bridge.send_event("{\"type\":\"lifecycle_suspend\"}")?;
        let r7 = bridge.send_event("{\"type\":\"lifecycle_resume\"}")?;
        let e7 = OfficeRenderEnvelope::parse_json(&r7)?;
        assert!(e7.html.contains("Rust bridge hello"));

        let r8 = bridge.send_event("{\"type\":\"quit\"}")?;
        assert!(r8.contains("quit"));
        Ok(())
    }
}
