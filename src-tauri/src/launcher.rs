use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};
use thiserror::Error;
use uuid::Uuid;
use walkdir::WalkDir;

#[derive(Debug, Error)]
pub enum LauncherError {
    #[error("{0}")]
    Message(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
}

type Result<T> = std::result::Result<T, LauncherError>;

#[derive(Default)]
pub struct AppState {
    data: Mutex<LauncherData>,
}

impl AppState {
    pub fn load() -> Result<Self> {
        Ok(Self {
            data: Mutex::new(load_data()?),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherData {
    pub settings: LauncherSettings,
    pub projects: Vec<UnrealProject>,
}

impl Default for LauncherData {
    fn default() -> Self {
        Self {
            settings: LauncherSettings::default(),
            projects: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherSettings {
    pub scan_roots: Vec<String>,
    pub engine_roots: Vec<String>,
    pub selected_payload_by_engine: HashMap<String, String>,
    pub enabled_extensions: HashMap<String, bool>,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            scan_roots: Vec::new(),
            engine_roots: Vec::new(),
            selected_payload_by_engine: HashMap::new(),
            enabled_extensions: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectOverrides {
    pub payload_id: Option<String>,
    pub msvc_version: Option<String>,
}

impl Default for ProjectOverrides {
    fn default() -> Self {
        Self {
            payload_id: None,
            msvc_version: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnrealProject {
    pub id: String,
    pub name: String,
    pub uproject_path: String,
    pub root_path: String,
    pub engine_association: Option<String>,
    pub source_control: Option<String>,
    pub last_status: Option<String>,
    pub overrides: ProjectOverrides,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineInstall {
    pub id: String,
    pub label: String,
    pub version: Option<String>,
    pub path: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayloadComponent {
    pub id: String,
    pub name: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayloadDefinition {
    pub id: String,
    pub label: String,
    pub engine_version: String,
    pub recommended_msvc: Option<String>,
    pub windows_sdk: Option<String>,
    pub components: Vec<PayloadComponent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualStudioInstall {
    pub instance_id: String,
    pub display_name: String,
    pub installation_path: String,
    pub installation_version: Option<String>,
    pub product_id: Option<String>,
    pub catalog_product_line_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolchainStatus {
    pub platform: String,
    pub supported: bool,
    pub visual_studio: Vec<VisualStudioInstall>,
    pub msvc_toolsets: Vec<String>,
    pub windows_sdks: Vec<String>,
    pub dotnet_sdks: Vec<String>,
    pub runtimes: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionPermissionSet {
    pub filesystem: Option<Vec<String>>,
    pub process: Option<bool>,
    pub git: Option<bool>,
    pub network: Option<bool>,
    pub env: Option<Vec<String>>,
}

impl Default for ExtensionPermissionSet {
    fn default() -> Self {
        Self {
            filesystem: None,
            process: Some(false),
            git: Some(false),
            network: Some(false),
            env: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionProjectAction {
    pub id: String,
    pub title: String,
    pub command: String,
    pub icon: Option<String>,
    pub when: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionPanel {
    pub id: String,
    pub title: String,
    pub markdown: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionContributes {
    pub project_actions: Option<Vec<ExtensionProjectAction>>,
    pub toolbar_commands: Option<Vec<ExtensionProjectAction>>,
    pub project_panels: Option<Vec<ExtensionPanel>>,
    pub settings_pages: Option<Vec<ExtensionPanel>>,
    pub payloads: Option<Vec<PayloadDefinition>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionCompatibility {
    pub launcher: Option<String>,
    pub unreal: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub entry: String,
    pub permissions: ExtensionPermissionSet,
    pub contributes: ExtensionContributes,
    pub compatibility: Option<ExtensionCompatibility>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedExtension {
    pub root_path: String,
    pub manifest: ExtensionManifest,
    pub enabled: bool,
    pub validation_errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherSnapshot {
    pub settings: LauncherSettings,
    pub projects: Vec<UnrealProject>,
    pub engines: Vec<EngineInstall>,
    pub toolchain: ToolchainStatus,
    pub payloads: Vec<PayloadDefinition>,
    pub extensions: Vec<LoadedExtension>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolchainPlan {
    pub id: String,
    pub payload_id: String,
    pub install_path: Option<String>,
    pub components_to_add: Vec<String>,
    pub command_line: Vec<String>,
    pub requires_elevation: bool,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectActionRequest {
    pub project_id: String,
    pub action: String,
    pub configuration: Option<String>,
    pub platform: Option<String>,
    pub custom_args: Option<String>,
    pub deep_clean: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRecord {
    pub id: String,
    pub title: String,
    pub status: String,
    pub command_line: Vec<String>,
    pub logs: Vec<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

pub fn get_launcher_snapshot(state: &AppState) -> Result<LauncherSnapshot> {
    let data = state
        .data
        .lock()
        .map_err(|_| LauncherError::Message("Failed to lock launcher state".into()))?
        .clone();
    snapshot_from_data(&data)
}

pub fn save_settings_impl(
    state: &AppState,
    settings: LauncherSettings,
) -> Result<LauncherSnapshot> {
    let snapshot_data = {
        let mut data = state
            .data
            .lock()
            .map_err(|_| LauncherError::Message("Failed to lock launcher state".into()))?;
        data.settings = settings;
        normalize_settings(&mut data.settings);
        persist_data(&data)?;
        data.clone()
    };
    snapshot_from_data(&snapshot_data)
}

pub fn add_project_impl(state: &AppState, path: String) -> Result<LauncherSnapshot> {
    let project = parse_uproject(Path::new(&path))?;
    let snapshot_data = {
        let mut data = state
            .data
            .lock()
            .map_err(|_| LauncherError::Message("Failed to lock launcher state".into()))?;
        upsert_project(&mut data.projects, project);
        persist_data(&data)?;
        data.clone()
    };
    snapshot_from_data(&snapshot_data)
}

pub fn scan_projects_impl(state: &AppState, roots: Vec<String>) -> Result<LauncherSnapshot> {
    let mut discovered = Vec::new();
    for root in &roots {
        let root_path = Path::new(root);
        if !root_path.exists() {
            continue;
        }
        for entry in WalkDir::new(root_path)
            .follow_links(false)
            .max_depth(6)
            .into_iter()
            .filter_map(std::result::Result::ok)
        {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str()) == Some("uproject")
            {
                if let Ok(project) = parse_uproject(entry.path()) {
                    discovered.push(project);
                }
            }
        }
    }

    let snapshot_data = {
        let mut data = state
            .data
            .lock()
            .map_err(|_| LauncherError::Message("Failed to lock launcher state".into()))?;
        data.settings.scan_roots = merge_strings(data.settings.scan_roots.clone(), roots);
        for project in discovered {
            upsert_project(&mut data.projects, project);
        }
        persist_data(&data)?;
        data.clone()
    };
    snapshot_from_data(&snapshot_data)
}

pub fn plan_toolchain_impl(
    state: &AppState,
    payload_id: String,
    install_path: Option<String>,
) -> Result<ToolchainPlan> {
    let data = state
        .data
        .lock()
        .map_err(|_| LauncherError::Message("Failed to lock launcher state".into()))?
        .clone();
    let toolchain = detect_toolchain();
    let payloads = payloads_with_extensions(&data)?;
    let payload = payloads
        .iter()
        .find(|candidate| candidate.id == payload_id)
        .ok_or_else(|| LauncherError::Message(format!("Unknown payload `{payload_id}`")))?;

    Ok(build_toolchain_plan(payload, &toolchain, install_path))
}

pub fn execute_toolchain_plan_impl(plan: ToolchainPlan) -> Result<JobRecord> {
    let started = Utc::now().to_rfc3339();
    if !cfg!(windows) {
        return Ok(JobRecord {
            id: Uuid::new_v4().to_string(),
            title: "Toolchain install".into(),
            status: "failed".into(),
            command_line: plan.command_line,
            logs: vec!["Toolchain installation is only supported on Windows.".into()],
            started_at: started,
            finished_at: Some(Utc::now().to_rfc3339()),
        });
    }

    if plan.command_line.is_empty() {
        return Ok(JobRecord {
            id: Uuid::new_v4().to_string(),
            title: "Toolchain install".into(),
            status: "succeeded".into(),
            command_line: Vec::new(),
            logs: vec!["No installer changes are required.".into()],
            started_at: started,
            finished_at: Some(Utc::now().to_rfc3339()),
        });
    }

    #[cfg(windows)]
    {
        let executable = plan
            .command_line
            .first()
            .ok_or_else(|| LauncherError::Message("Installer command is empty".into()))?;
        let arguments = plan.command_line[1..].join(" ");
        let status = Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &format!(
                    "Start-Process -FilePath '{}' -ArgumentList '{}' -Verb RunAs -Wait",
                    executable.replace('\'', "''"),
                    arguments.replace('\'', "''")
                ),
            ])
            .status()?;

        return Ok(JobRecord {
            id: Uuid::new_v4().to_string(),
            title: "Toolchain install".into(),
            status: if status.success() {
                "succeeded"
            } else {
                "failed"
            }
            .into(),
            command_line: plan.command_line,
            logs: vec![format!("Installer exited with status {status}.")],
            started_at: started,
            finished_at: Some(Utc::now().to_rfc3339()),
        });
    }

    #[allow(unreachable_code)]
    Ok(JobRecord {
        id: Uuid::new_v4().to_string(),
        title: "Toolchain install".into(),
        status: "failed".into(),
        command_line: plan.command_line,
        logs: vec!["Unsupported platform.".into()],
        started_at: started,
        finished_at: Some(Utc::now().to_rfc3339()),
    })
}

pub fn run_project_action_impl(
    state: &AppState,
    request: ProjectActionRequest,
) -> Result<JobRecord> {
    let data = state
        .data
        .lock()
        .map_err(|_| LauncherError::Message("Failed to lock launcher state".into()))?
        .clone();
    let project = data
        .projects
        .iter()
        .find(|candidate| candidate.id == request.project_id)
        .ok_or_else(|| LauncherError::Message("Unknown project".into()))?;

    match request.action.as_str() {
        "openFolder" => {
            open::that(&project.root_path)?;
            Ok(job_success(
                "Open folder",
                vec![project.root_path.clone()],
                vec!["Folder opened.".into()],
            ))
        }
        "build" | "clean" => run_build_action(project, &data, &request),
        "regenerate" => run_regenerate_action(project, &data),
        other => Err(LauncherError::Message(format!(
            "Unknown project action `{other}`"
        ))),
    }
}

pub fn run_extension_command_impl(
    state: &AppState,
    extension_id: String,
    command_id: String,
    project_id: Option<String>,
) -> Result<JobRecord> {
    let data = state
        .data
        .lock()
        .map_err(|_| LauncherError::Message("Failed to lock launcher state".into()))?
        .clone();
    let extensions = load_extensions(&data)?;
    let extension = extensions
        .iter()
        .find(|candidate| candidate.manifest.id == extension_id && candidate.enabled)
        .ok_or_else(|| {
            LauncherError::Message("Extension is not enabled or not installed".into())
        })?;
    if !extension.validation_errors.is_empty() {
        return Err(LauncherError::Message(
            extension.validation_errors.join("; "),
        ));
    }

    let action_exists = extension
        .manifest
        .contributes
        .project_actions
        .as_ref()
        .into_iter()
        .flatten()
        .chain(
            extension
                .manifest
                .contributes
                .toolbar_commands
                .as_ref()
                .into_iter()
                .flatten(),
        )
        .any(|action| action.id == command_id || action.command == command_id);

    if !action_exists {
        return Err(LauncherError::Message(format!(
            "Extension `{extension_id}` does not contribute command `{command_id}`"
        )));
    }

    let entry = Path::new(&extension.root_path).join(&extension.manifest.entry);
    if !entry.exists() {
        return Err(LauncherError::Message(format!(
            "Extension entry `{}` does not exist",
            entry.display()
        )));
    }

    let project = project_id.and_then(|id| {
        data.projects
            .into_iter()
            .find(|candidate| candidate.id == id)
    });
    let context = serde_json::json!({
        "commandId": command_id,
        "project": project,
        "launcherVersion": env!("CARGO_PKG_VERSION")
    });
    let command_line = vec![
        "node".into(),
        entry.to_string_lossy().to_string(),
        command_id.clone(),
        context.to_string(),
    ];
    let started = Utc::now().to_rfc3339();
    let output = Command::new("node")
        .arg(&entry)
        .arg(&command_id)
        .arg(context.to_string())
        .current_dir(&extension.root_path)
        .env("UNREAL_LAUNCHER_EXTENSION_ID", &extension.manifest.id)
        .output()?;

    let mut logs = Vec::new();
    logs.push(String::from_utf8_lossy(&output.stdout).to_string());
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if !stderr.trim().is_empty() {
        logs.push(stderr);
    }

    Ok(JobRecord {
        id: Uuid::new_v4().to_string(),
        title: format!("Extension: {}", extension.manifest.name),
        status: if output.status.success() {
            "succeeded"
        } else {
            "failed"
        }
        .into(),
        command_line,
        logs,
        started_at: started,
        finished_at: Some(Utc::now().to_rfc3339()),
    })
}

fn snapshot_from_data(data: &LauncherData) -> Result<LauncherSnapshot> {
    let mut payloads = default_payloads();
    let extensions = load_extensions(data)?;
    for extension in &extensions {
        if extension.enabled && extension.validation_errors.is_empty() {
            if let Some(extension_payloads) = &extension.manifest.contributes.payloads {
                payloads.extend(extension_payloads.clone());
            }
        }
    }
    Ok(LauncherSnapshot {
        settings: data.settings.clone(),
        projects: data.projects.clone(),
        engines: detect_engines(data),
        toolchain: detect_toolchain(),
        payloads,
        extensions,
    })
}

fn load_data() -> Result<LauncherData> {
    let path = state_file_path()?;
    if !path.exists() {
        return Ok(LauncherData::default());
    }
    let content = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&content)?)
}

fn persist_data(data: &LauncherData) -> Result<()> {
    let path = state_file_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(data)?)?;
    Ok(())
}

fn app_data_dir() -> Result<PathBuf> {
    let base = dirs_next::config_dir()
        .ok_or_else(|| LauncherError::Message("Unable to resolve user config directory".into()))?;
    Ok(base.join("Unreal Project Launcher"))
}

fn state_file_path() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("state.json"))
}

fn normalize_settings(settings: &mut LauncherSettings) {
    settings.scan_roots = merge_strings(Vec::new(), settings.scan_roots.clone());
    settings.engine_roots = merge_strings(Vec::new(), settings.engine_roots.clone());
}

fn merge_strings(left: Vec<String>, right: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    left.into_iter()
        .chain(right)
        .filter(|item| !item.trim().is_empty())
        .filter(|item| seen.insert(item.to_lowercase()))
        .collect()
}

fn parse_uproject(path: &Path) -> Result<UnrealProject> {
    if !path.exists() {
        return Err(LauncherError::Message(format!(
            "Project file `{}` does not exist",
            path.display()
        )));
    }
    let canonical = path.canonicalize()?;
    let content = fs::read_to_string(&canonical)?;
    let value: Value = serde_json::from_str(&content)?;
    let root = canonical
        .parent()
        .ok_or_else(|| LauncherError::Message("Project file has no parent directory".into()))?
        .to_path_buf();
    let name = canonical
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("UnrealProject")
        .to_string();
    Ok(UnrealProject {
        id: stable_project_id(&canonical),
        name,
        uproject_path: canonical.to_string_lossy().to_string(),
        root_path: root.to_string_lossy().to_string(),
        engine_association: value
            .get("EngineAssociation")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        source_control: detect_source_control(&root),
        last_status: None,
        overrides: ProjectOverrides::default(),
    })
}

fn stable_project_id(path: &Path) -> String {
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        path.to_string_lossy().to_lowercase().as_bytes(),
    )
    .to_string()
}

fn detect_source_control(root: &Path) -> Option<String> {
    root.ancestors()
        .take(4)
        .find(|candidate| candidate.join(".git").exists())
        .map(|_| "git".to_string())
}

fn upsert_project(projects: &mut Vec<UnrealProject>, project: UnrealProject) {
    if let Some(existing) = projects
        .iter_mut()
        .find(|candidate| candidate.id == project.id)
    {
        let overrides = existing.overrides.clone();
        *existing = UnrealProject {
            overrides,
            ..project
        };
    } else {
        projects.push(project);
    }
    projects.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
}

fn detect_engines(data: &LauncherData) -> Vec<EngineInstall> {
    let mut engines = Vec::new();
    for root in &data.settings.engine_roots {
        collect_engine_from_path(Path::new(root), "manual", &mut engines);
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.filter_map(std::result::Result::ok) {
                if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
                    collect_engine_from_path(&entry.path(), "manual-child", &mut engines);
                }
            }
        }
    }

    #[cfg(windows)]
    {
        if let Some(program_files) = std::env::var_os("ProgramFiles") {
            let epic_root = Path::new(&program_files).join("Epic Games");
            if let Ok(entries) = fs::read_dir(epic_root) {
                for entry in entries.filter_map(std::result::Result::ok) {
                    collect_engine_from_path(&entry.path(), "epic", &mut engines);
                }
            }
        }
    }

    engines.sort_by(|left, right| left.label.cmp(&right.label));
    engines.dedup_by(|left, right| left.path.eq_ignore_ascii_case(&right.path));
    engines
}

fn collect_engine_from_path(path: &Path, source: &str, engines: &mut Vec<EngineInstall>) {
    let marker = path.join("Engine").join("Build").join("Build.version");
    if !marker.exists() {
        return;
    }

    let version = fs::read_to_string(marker)
        .ok()
        .and_then(|content| serde_json::from_str::<Value>(&content).ok())
        .map(|value| {
            let major = value
                .get("MajorVersion")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            let minor = value
                .get("MinorVersion")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            let patch = value
                .get("PatchVersion")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            format!("{major}.{minor}.{patch}")
        });

    let label = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("Unreal Engine")
        .to_string();

    engines.push(EngineInstall {
        id: stable_project_id(path),
        label,
        version,
        path: path.to_string_lossy().to_string(),
        source: source.into(),
    });
}

fn detect_toolchain() -> ToolchainStatus {
    if !cfg!(windows) {
        return ToolchainStatus {
            platform: std::env::consts::OS.into(),
            supported: false,
            visual_studio: Vec::new(),
            msvc_toolsets: Vec::new(),
            windows_sdks: Vec::new(),
            dotnet_sdks: detect_dotnet_sdks(),
            runtimes: Vec::new(),
            notes: vec![
                "Visual Studio payload installation is Windows-only. Project scanning and actions still work.".into(),
            ],
        };
    }

    let visual_studio = detect_visual_studio();
    let mut msvc_toolsets = BTreeSet::new();
    for install in &visual_studio {
        let tools = Path::new(&install.installation_path)
            .join("VC")
            .join("Tools")
            .join("MSVC");
        if let Ok(entries) = fs::read_dir(tools) {
            for entry in entries.filter_map(std::result::Result::ok) {
                if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
                    if let Some(name) = entry.file_name().to_str() {
                        msvc_toolsets.insert(name.to_string());
                    }
                }
            }
        }
    }

    ToolchainStatus {
        platform: "windows".into(),
        supported: true,
        visual_studio,
        msvc_toolsets: msvc_toolsets.into_iter().collect(),
        windows_sdks: detect_windows_sdks(),
        dotnet_sdks: detect_dotnet_sdks(),
        runtimes: Vec::new(),
        notes: vec![
            "Component-level verification is conservative; installer plans use idempotent Visual Studio component IDs.".into(),
        ],
    }
}

fn detect_visual_studio() -> Vec<VisualStudioInstall> {
    let vswhere = vswhere_path();
    let Some(vswhere) = vswhere else {
        return Vec::new();
    };
    let output = Command::new(vswhere)
        .args(["-all", "-products", "*", "-format", "json"])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_slice::<Value>(&output.stdout) else {
        return Vec::new();
    };

    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            Some(VisualStudioInstall {
                instance_id: item.get("instanceId")?.as_str()?.to_string(),
                display_name: item
                    .get("displayName")
                    .and_then(Value::as_str)
                    .unwrap_or("Visual Studio")
                    .to_string(),
                installation_path: item.get("installationPath")?.as_str()?.to_string(),
                installation_version: item
                    .get("installationVersion")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
                product_id: item
                    .get("productId")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
                catalog_product_line_version: item
                    .get("catalog")
                    .and_then(|catalog| catalog.get("productLineVersion"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
            })
        })
        .collect()
}

fn vswhere_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let program_files_x86 = std::env::var_os("ProgramFiles(x86)")?;
        let path = Path::new(&program_files_x86)
            .join("Microsoft Visual Studio")
            .join("Installer")
            .join("vswhere.exe");
        path.exists().then_some(path)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn detect_windows_sdks() -> Vec<String> {
    #[cfg(windows)]
    {
        let Some(program_files_x86) = std::env::var_os("ProgramFiles(x86)") else {
            return Vec::new();
        };
        let include = Path::new(&program_files_x86)
            .join("Windows Kits")
            .join("10")
            .join("Include");
        let Ok(entries) = fs::read_dir(include) else {
            return Vec::new();
        };
        return entries
            .filter_map(std::result::Result::ok)
            .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
            .filter_map(|entry| entry.file_name().to_str().map(ToOwned::to_owned))
            .collect();
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

fn detect_dotnet_sdks() -> Vec<String> {
    let output = Command::new("dotnet").arg("--list-sdks").output();
    let Ok(output) = output else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(ToOwned::to_owned)
        .collect()
}

fn payloads_with_extensions(data: &LauncherData) -> Result<Vec<PayloadDefinition>> {
    let mut payloads = default_payloads();
    for extension in load_extensions(data)? {
        if extension.enabled && extension.validation_errors.is_empty() {
            if let Some(extension_payloads) = extension.manifest.contributes.payloads {
                payloads.extend(extension_payloads);
            }
        }
    }
    Ok(payloads)
}

fn default_payloads() -> Vec<PayloadDefinition> {
    vec![
        PayloadDefinition {
            id: "ue-5.6-vs2022".into(),
            label: "Unreal Engine 5.6 recommended payload".into(),
            engine_version: "5.6".into(),
            recommended_msvc: Some("14.38 or newer".into()),
            windows_sdk: Some("10.0.26100 or newer".into()),
            components: vec![
                component(
                    "Microsoft.VisualStudio.Workload.NativeGame",
                    "Game development with C++",
                    true,
                ),
                component(
                    "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                    "MSVC x64/x86 build tools",
                    true,
                ),
                component(
                    "Microsoft.VisualStudio.Component.Windows11SDK.26100",
                    "Windows 11 SDK",
                    true,
                ),
                component(
                    "Microsoft.VisualStudio.Component.VC.Unreal",
                    "Visual Studio Tools for Unreal Engine",
                    true,
                ),
                component(
                    "Microsoft.VisualStudio.Component.VC.Unreal.Blueprint",
                    "Debugger tools for Unreal Engine Blueprints",
                    false,
                ),
                component(
                    "Microsoft.VisualStudio.Component.VC.Unreal.TestAdapter",
                    "Unreal Engine Test Adapter",
                    false,
                ),
            ],
        },
        PayloadDefinition {
            id: "ue-5.4-5.5-vs2022".into(),
            label: "Unreal Engine 5.4-5.5 compatibility payload".into(),
            engine_version: "5.4-5.5".into(),
            recommended_msvc: Some("14.38 or 14.40+".into()),
            windows_sdk: Some("10.0.22621 or newer".into()),
            components: vec![
                component(
                    "Microsoft.VisualStudio.Workload.NativeGame",
                    "Game development with C++",
                    true,
                ),
                component(
                    "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                    "MSVC x64/x86 build tools",
                    true,
                ),
                component(
                    "Microsoft.VisualStudio.Component.Windows10SDK.19041",
                    "Windows 10 SDK",
                    true,
                ),
                component(
                    "Microsoft.VisualStudio.Component.VC.Unreal",
                    "Visual Studio Tools for Unreal Engine",
                    true,
                ),
            ],
        },
    ]
}

fn component(id: &str, name: &str, required: bool) -> PayloadComponent {
    PayloadComponent {
        id: id.into(),
        name: name.into(),
        required,
    }
}

fn build_toolchain_plan(
    payload: &PayloadDefinition,
    toolchain: &ToolchainStatus,
    install_path: Option<String>,
) -> ToolchainPlan {
    let selected_install_path = install_path.or_else(|| {
        toolchain
            .visual_studio
            .first()
            .map(|install| install.installation_path.clone())
    });
    let components_to_add = payload
        .components
        .iter()
        .filter(|component| component.required || toolchain.visual_studio.is_empty())
        .map(|component| component.id.clone())
        .collect::<Vec<_>>();

    if !cfg!(windows) {
        return ToolchainPlan {
            id: Uuid::new_v4().to_string(),
            payload_id: payload.id.clone(),
            install_path: selected_install_path,
            components_to_add,
            command_line: Vec::new(),
            requires_elevation: false,
            notes: vec!["Installer execution is only supported on Windows.".into()],
        };
    }

    let installer = vs_installer_path().unwrap_or_else(|| PathBuf::from("setup.exe"));
    let mut command_line = vec![
        installer.to_string_lossy().to_string(),
        "modify".into(),
        "--passive".into(),
        "--norestart".into(),
        "--includeRecommended".into(),
    ];
    if let Some(path) = &selected_install_path {
        command_line.push("--installPath".into());
        command_line.push(path.clone());
    }
    for component in &components_to_add {
        command_line.push("--add".into());
        command_line.push(component.clone());
    }

    ToolchainPlan {
        id: Uuid::new_v4().to_string(),
        payload_id: payload.id.clone(),
        install_path: selected_install_path,
        components_to_add,
        command_line,
        requires_elevation: true,
        notes: vec![
            "Review this plan before execution. Visual Studio Installer component additions are idempotent.".into(),
        ],
    }
}

fn vs_installer_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let program_files_x86 = std::env::var_os("ProgramFiles(x86)")?;
        let path = Path::new(&program_files_x86)
            .join("Microsoft Visual Studio")
            .join("Installer")
            .join("setup.exe");
        path.exists().then_some(path)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn run_build_action(
    project: &UnrealProject,
    data: &LauncherData,
    request: &ProjectActionRequest,
) -> Result<JobRecord> {
    let engine = resolve_engine_for_project(project, data);
    let Some(engine) = engine else {
        return Ok(job_failed(
            "Build",
            Vec::new(),
            vec![
                "No engine path is configured for this project. Add an engine root in Settings."
                    .into(),
            ],
        ));
    };

    let config_label = request
        .configuration
        .clone()
        .unwrap_or_else(|| "Development Editor".into());
    let (target, config) = build_target_and_config(project, &config_label);
    let platform = request.platform.clone().unwrap_or_else(default_platform);
    let mut command_line =
        build_script_command(&engine, &target, &platform, &config, &project.uproject_path);
    if request.action == "clean" {
        command_line.push("-Clean".into());
    }
    if let Some(custom_args) = &request.custom_args {
        command_line.extend(split_args(custom_args));
    }

    if request.deep_clean.unwrap_or(false) {
        deep_clean_project(project)?;
    }

    run_command_job(
        if request.action == "clean" {
            "Clean"
        } else {
            "Build"
        },
        command_line,
        Some(PathBuf::from(&project.root_path)),
    )
}

fn run_regenerate_action(project: &UnrealProject, data: &LauncherData) -> Result<JobRecord> {
    if cfg!(windows) {
        if let Some(selector) = unreal_version_selector_path() {
            let command_line = vec![
                selector.to_string_lossy().to_string(),
                "/projectfiles".into(),
                project.uproject_path.clone(),
            ];
            return run_command_job(
                "Regenerate project files",
                command_line,
                Some(PathBuf::from(&project.root_path)),
            );
        }
    }

    let Some(engine) = resolve_engine_for_project(project, data) else {
        return Ok(job_failed(
            "Regenerate project files",
            Vec::new(),
            vec!["No engine path is configured for this project.".into()],
        ));
    };

    let script = if cfg!(windows) {
        engine.join("GenerateProjectFiles.bat")
    } else {
        engine.join("GenerateProjectFiles.sh")
    };
    let command_line = vec![
        script.to_string_lossy().to_string(),
        format!("-project={}", project.uproject_path),
        "-game".into(),
        "-engine".into(),
    ];
    run_command_job(
        "Regenerate project files",
        command_line,
        Some(PathBuf::from(&project.root_path)),
    )
}

fn resolve_engine_for_project(project: &UnrealProject, data: &LauncherData) -> Option<PathBuf> {
    let engines = detect_engines(data);
    if let Some(association) = &project.engine_association {
        if let Some(engine) = engines.iter().find(|engine| {
            engine.label.eq_ignore_ascii_case(association)
                || engine.version.as_deref() == Some(association.as_str())
                || engine.path.eq_ignore_ascii_case(association)
        }) {
            return Some(PathBuf::from(&engine.path));
        }
    }
    engines.first().map(|engine| PathBuf::from(&engine.path))
}

fn build_target_and_config(project: &UnrealProject, label: &str) -> (String, String) {
    let project_name = sanitize_target_name(&project.name);
    if let Some(config) = label.strip_suffix(" Editor") {
        (format!("{project_name}Editor"), config.to_string())
    } else {
        (project_name, label.to_string())
    }
}

fn sanitize_target_name(name: &str) -> String {
    name.chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect()
}

fn build_script_command(
    engine: &Path,
    target: &str,
    platform: &str,
    config: &str,
    uproject_path: &str,
) -> Vec<String> {
    let script = if cfg!(windows) {
        engine
            .join("Engine")
            .join("Build")
            .join("BatchFiles")
            .join("Build.bat")
    } else {
        engine
            .join("Engine")
            .join("Build")
            .join("BatchFiles")
            .join("Build.sh")
    };
    vec![
        script.to_string_lossy().to_string(),
        target.into(),
        platform.into(),
        config.into(),
        format!("-Project={uproject_path}"),
        "-WaitMutex".into(),
        "-FromMsBuild".into(),
    ]
}

fn default_platform() -> String {
    if cfg!(windows) {
        "Win64".into()
    } else if cfg!(target_os = "macos") {
        "Mac".into()
    } else {
        "Linux".into()
    }
}

fn split_args(value: &str) -> Vec<String> {
    value
        .split_whitespace()
        .filter(|part| !part.trim().is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn deep_clean_project(project: &UnrealProject) -> Result<()> {
    for folder in ["Binaries", "Intermediate"] {
        let path = Path::new(&project.root_path).join(folder);
        if path.exists() {
            fs::remove_dir_all(path)?;
        }
    }
    Ok(())
}

fn unreal_version_selector_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let program_files = std::env::var_os("ProgramFiles")?;
        let path = Path::new(&program_files)
            .join("Epic Games")
            .join("Launcher")
            .join("Engine")
            .join("Binaries")
            .join("Win64")
            .join("UnrealVersionSelector.exe");
        path.exists().then_some(path)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn run_command_job(
    title: &str,
    command_line: Vec<String>,
    cwd: Option<PathBuf>,
) -> Result<JobRecord> {
    let Some(executable) = command_line.first().cloned() else {
        return Ok(job_failed(
            title,
            command_line,
            vec!["Command line is empty.".into()],
        ));
    };
    let started = Utc::now().to_rfc3339();
    if !Path::new(&executable).exists() && executable.contains(['\\', '/']) {
        return Ok(JobRecord {
            id: Uuid::new_v4().to_string(),
            title: title.into(),
            status: "failed".into(),
            command_line,
            logs: vec![format!("Executable `{executable}` does not exist.")],
            started_at: started,
            finished_at: Some(Utc::now().to_rfc3339()),
        });
    }

    let mut command = Command::new(&executable);
    command.args(&command_line[1..]);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let output = command.output()?;
    let logs = vec![
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    ];
    Ok(JobRecord {
        id: Uuid::new_v4().to_string(),
        title: title.into(),
        status: if output.status.success() {
            "succeeded"
        } else {
            "failed"
        }
        .into(),
        command_line,
        logs,
        started_at: started,
        finished_at: Some(Utc::now().to_rfc3339()),
    })
}

fn job_success(title: &str, command_line: Vec<String>, logs: Vec<String>) -> JobRecord {
    JobRecord {
        id: Uuid::new_v4().to_string(),
        title: title.into(),
        status: "succeeded".into(),
        command_line,
        logs,
        started_at: Utc::now().to_rfc3339(),
        finished_at: Some(Utc::now().to_rfc3339()),
    }
}

fn job_failed(title: &str, command_line: Vec<String>, logs: Vec<String>) -> JobRecord {
    JobRecord {
        id: Uuid::new_v4().to_string(),
        title: title.into(),
        status: "failed".into(),
        command_line,
        logs,
        started_at: Utc::now().to_rfc3339(),
        finished_at: Some(Utc::now().to_rfc3339()),
    }
}

fn load_extensions(data: &LauncherData) -> Result<Vec<LoadedExtension>> {
    let mut roots = Vec::new();
    roots.push(app_data_dir()?.join("extensions"));
    for project in &data.projects {
        roots.push(
            Path::new(&project.root_path)
                .join(".unreal-launcher")
                .join("extensions"),
        );
    }

    let mut extensions = Vec::new();
    for root in roots {
        if !root.exists() {
            continue;
        }
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.filter_map(std::result::Result::ok) {
            if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
                continue;
            }
            let manifest_path = entry.path().join("unreal-launcher.extension.json");
            if !manifest_path.exists() {
                continue;
            }
            match fs::read_to_string(&manifest_path)
                .map_err(LauncherError::from)
                .and_then(|content| {
                    serde_json::from_str::<ExtensionManifest>(&content).map_err(LauncherError::from)
                }) {
                Ok(manifest) => {
                    let errors = validate_manifest(&manifest, &entry.path());
                    let enabled = data
                        .settings
                        .enabled_extensions
                        .get(&manifest.id)
                        .copied()
                        .unwrap_or(true);
                    extensions.push(LoadedExtension {
                        root_path: entry.path().to_string_lossy().to_string(),
                        manifest,
                        enabled,
                        validation_errors: errors,
                    });
                }
                Err(error) => {
                    extensions.push(LoadedExtension {
                        root_path: entry.path().to_string_lossy().to_string(),
                        manifest: invalid_manifest(&entry.path()),
                        enabled: false,
                        validation_errors: vec![error.to_string()],
                    });
                }
            }
        }
    }
    extensions.sort_by(|left, right| left.manifest.name.cmp(&right.manifest.name));
    Ok(extensions)
}

fn validate_manifest(manifest: &ExtensionManifest, root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let id_pattern = Regex::new(r"^[a-z][a-z0-9._-]{2,63}$").expect("valid regex");
    if !id_pattern.is_match(&manifest.id) {
        errors.push(
            "id must be 3-64 lowercase letters, numbers, dots, underscores, or dashes".into(),
        );
    }
    if manifest.name.trim().is_empty() {
        errors.push("name is required".into());
    }
    if manifest.publisher.trim().is_empty() {
        errors.push("publisher is required".into());
    }
    if manifest.entry.trim().is_empty() {
        errors.push("entry is required".into());
    }
    let entry = root.join(&manifest.entry);
    if !entry.exists() {
        errors.push(format!("entry `{}` does not exist", manifest.entry));
    }
    if let Some(actions) = &manifest.contributes.project_actions {
        for action in actions {
            if action.id.trim().is_empty() || action.command.trim().is_empty() {
                errors.push("projectActions require id and command".into());
            }
        }
    }
    errors
}

fn invalid_manifest(root: &Path) -> ExtensionManifest {
    ExtensionManifest {
        id: format!("invalid-{}", stable_project_id(root)),
        name: "Invalid extension".into(),
        version: "0.0.0".into(),
        publisher: "unknown".into(),
        entry: "".into(),
        permissions: ExtensionPermissionSet::default(),
        contributes: ExtensionContributes {
            project_actions: None,
            toolbar_commands: None,
            project_panels: None,
            settings_pages: None,
            payloads: None,
        },
        compatibility: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_uproject_engine_association() {
        let dir = tempdir().unwrap();
        let project = dir.path().join("Lyra.uproject");
        fs::write(
            &project,
            r#"{"FileVersion":3,"EngineAssociation":"5.6","Modules":[]}"#,
        )
        .unwrap();

        let parsed = parse_uproject(&project).unwrap();

        assert_eq!(parsed.name, "Lyra");
        assert_eq!(parsed.engine_association.as_deref(), Some("5.6"));
        assert_eq!(
            parsed.root_path,
            dir.path().canonicalize().unwrap().to_string_lossy()
        );
    }

    #[test]
    fn builds_editor_target_from_configuration() {
        let project = UnrealProject {
            id: "1".into(),
            name: "ShooterGame".into(),
            uproject_path: "ShooterGame.uproject".into(),
            root_path: ".".into(),
            engine_association: None,
            source_control: None,
            last_status: None,
            overrides: ProjectOverrides::default(),
        };

        assert_eq!(
            build_target_and_config(&project, "Development Editor"),
            ("ShooterGameEditor".into(), "Development".into())
        );
    }

    #[test]
    fn toolchain_plan_is_non_executable_off_windows() {
        let payload = default_payloads().remove(0);
        let plan = build_toolchain_plan(
            &payload,
            &ToolchainStatus {
                platform: "linux".into(),
                supported: false,
                visual_studio: Vec::new(),
                msvc_toolsets: Vec::new(),
                windows_sdks: Vec::new(),
                dotnet_sdks: Vec::new(),
                runtimes: Vec::new(),
                notes: Vec::new(),
            },
            None,
        );

        if !cfg!(windows) {
            assert!(plan.command_line.is_empty());
            assert!(!plan.requires_elevation);
        }
    }

    #[test]
    fn validates_extension_manifest_id_and_entry() {
        let dir = tempdir().unwrap();
        let manifest = ExtensionManifest {
            id: "Bad Id".into(),
            name: "Git".into(),
            version: "0.1.0".into(),
            publisher: "local".into(),
            entry: "host.mjs".into(),
            permissions: ExtensionPermissionSet::default(),
            contributes: ExtensionContributes {
                project_actions: Some(vec![ExtensionProjectAction {
                    id: "status".into(),
                    title: "Status".into(),
                    command: "status".into(),
                    icon: None,
                    when: None,
                }]),
                toolbar_commands: None,
                project_panels: None,
                settings_pages: None,
                payloads: None,
            },
            compatibility: None,
        };

        let errors = validate_manifest(&manifest, dir.path());

        assert!(errors.iter().any(|error| error.contains("id must")));
        assert!(errors.iter().any(|error| error.contains("entry")));
    }
}
