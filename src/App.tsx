import { open } from "@tauri-apps/plugin-dialog";
import {
  Boxes,
  Brush,
  ChevronRight,
  Code2,
  FolderOpen,
  Hammer,
  HardDriveDownload,
  Play,
  Plug,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  Sparkles,
  Trash2,
  Wrench
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { launcherApi } from "./api";
import { missingRequiredComponents } from "./payloads";
import type {
  BuildConfiguration,
  ExtensionProjectAction,
  JobRecord,
  LauncherSnapshot,
  ProjectActionRequest,
  ToolchainPlan,
  UnrealProject
} from "./types";

type View = "projects" | "toolchains" | "extensions" | "settings";

const configurations: BuildConfiguration[] = [
  "Development Editor",
  "DebugGame Editor",
  "Development",
  "DebugGame",
  "Shipping"
];

export function App() {
  const [snapshot, setSnapshot] = useState<LauncherSnapshot | null>(null);
  const [selectedProjectId, setSelectedProjectId] = useState<string | null>(null);
  const [view, setView] = useState<View>("projects");
  const [projectPath, setProjectPath] = useState("");
  const [scanRoot, setScanRoot] = useState("");
  const [engineRoot, setEngineRoot] = useState("");
  const [configuration, setConfiguration] = useState<BuildConfiguration>("Development Editor");
  const [platform, setPlatform] = useState("Win64");
  const [customArgs, setCustomArgs] = useState("");
  const [selectedPayloadId, setSelectedPayloadId] = useState<string | null>(null);
  const [toolchainPlan, setToolchainPlan] = useState<ToolchainPlan | null>(null);
  const [jobs, setJobs] = useState<JobRecord[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    refresh();
  }, []);

  const selectedProject = useMemo(
    () => snapshot?.projects.find((project) => project.id === selectedProjectId) ?? snapshot?.projects[0] ?? null,
    [selectedProjectId, snapshot?.projects]
  );

  const selectedPayload =
    snapshot?.payloads.find((payload) => payload.id === selectedPayloadId) ?? snapshot?.payloads[0] ?? null;

  async function refresh() {
    setBusy(true);
    setError(null);
    try {
      const state = await launcherApi.getState();
      setSnapshot(state);
      setSelectedPayloadId((current) => current ?? state.payloads[0]?.id ?? null);
      setSelectedProjectId((current) => current ?? state.projects[0]?.id ?? null);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }

  async function perform<T>(operation: () => Promise<T>, after?: (result: T) => void) {
    setBusy(true);
    setError(null);
    try {
      const result = await operation();
      after?.(result);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }

  async function chooseProjectFile() {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Unreal project", extensions: ["uproject"] }]
    });
    if (typeof selected === "string") {
      setProjectPath(selected);
    }
  }

  async function chooseFolder(setter: (value: string) => void) {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setter(selected);
    }
  }

  function appendJob(job: JobRecord) {
    setJobs((current) => [job, ...current].slice(0, 12));
  }

  function setState(state: LauncherSnapshot) {
    setSnapshot(state);
    setSelectedProjectId((current) => current ?? state.projects[0]?.id ?? null);
  }

  async function addProject() {
    if (!projectPath.trim()) return;
    await perform(() => launcherApi.addProject(projectPath.trim()), setState);
    setProjectPath("");
  }

  async function scanProjects() {
    const roots = scanRoot.trim()
      ? Array.from(new Set([...(snapshot?.settings.scanRoots ?? []), scanRoot.trim()]))
      : snapshot?.settings.scanRoots ?? [];
    if (roots.length === 0) return;
    await perform(() => launcherApi.scanProjects(roots), setState);
    setScanRoot("");
  }

  async function saveRoots() {
    if (!snapshot) return;
    const next = {
      ...snapshot.settings,
      scanRoots: scanRoot.trim()
        ? Array.from(new Set([...snapshot.settings.scanRoots, scanRoot.trim()]))
        : snapshot.settings.scanRoots,
      engineRoots: engineRoot.trim()
        ? Array.from(new Set([...snapshot.settings.engineRoots, engineRoot.trim()]))
        : snapshot.settings.engineRoots
    };
    await perform(() => launcherApi.saveSettings(next), setState);
    setScanRoot("");
    setEngineRoot("");
  }

  async function runAction(action: ProjectActionRequest["action"], deepClean = false) {
    if (!selectedProject) return;
    await perform(
      () =>
        launcherApi.runProjectAction({
          projectId: selectedProject.id,
          action,
          configuration,
          platform,
          customArgs,
          deepClean
        }),
      appendJob
    );
  }

  async function planToolchain() {
    if (!selectedPayload) return;
    await perform(() => launcherApi.planToolchain(selectedPayload.id), setToolchainPlan);
  }

  async function executePlan() {
    if (!toolchainPlan) return;
    await perform(() => launcherApi.executeToolchainPlan(toolchainPlan), appendJob);
  }

  async function runExtensionAction(action: ExtensionProjectAction) {
    if (!selectedProject) return;
    await perform(() => launcherApi.runExtensionCommand(action.command, action.id, selectedProject.id), appendJob);
  }

  if (!snapshot) {
    return (
      <div className="boot">
        <div className="boot-mark">
          <Sparkles size={32} />
        </div>
        <p>Loading project launcher...</p>
      </div>
    );
  }

  return (
    <main className="shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">UL</div>
          <div>
            <strong>Unreal Launcher</strong>
            <span>Toolchain authority</span>
          </div>
        </div>

        <nav className="nav">
          <button className={view === "projects" ? "active" : ""} onClick={() => setView("projects")}>
            <Boxes size={18} /> Projects
          </button>
          <button className={view === "toolchains" ? "active" : ""} onClick={() => setView("toolchains")}>
            <Wrench size={18} /> Toolchains
          </button>
          <button className={view === "extensions" ? "active" : ""} onClick={() => setView("extensions")}>
            <Plug size={18} /> Extensions
          </button>
          <button className={view === "settings" ? "active" : ""} onClick={() => setView("settings")}>
            <Settings size={18} /> Settings
          </button>
        </nav>

        <div className="project-list">
          <div className="section-title">Library</div>
          {snapshot.projects.length === 0 ? (
            <p className="muted small">Add a `.uproject` or scan a workspace folder.</p>
          ) : (
            snapshot.projects.map((project) => (
              <button
                key={project.id}
                className={`project-row ${selectedProject?.id === project.id ? "active" : ""}`}
                onClick={() => {
                  setSelectedProjectId(project.id);
                  setView("projects");
                }}
              >
                <Code2 size={18} />
                <span>{project.name}</span>
                <ChevronRight size={16} />
              </button>
            ))
          )}
        </div>
      </aside>

      <section className="workspace">
        <header className="topbar">
          <div>
            <p className="eyebrow">Workspace</p>
            <h1>{viewTitle(view, selectedProject)}</h1>
          </div>
          <div className="topbar-actions">
            <button className="icon-button" onClick={refresh} disabled={busy} title="Refresh">
              <RefreshCw size={18} />
            </button>
          </div>
        </header>

        {error && <div className="error">{error}</div>}

        {view === "projects" && (
          <ProjectView
            snapshot={snapshot}
            selectedProject={selectedProject}
            projectPath={projectPath}
            setProjectPath={setProjectPath}
            chooseProjectFile={chooseProjectFile}
            addProject={addProject}
            scanRoot={scanRoot}
            setScanRoot={setScanRoot}
            chooseScanRoot={() => chooseFolder(setScanRoot)}
            scanProjects={scanProjects}
            configuration={configuration}
            setConfiguration={setConfiguration}
            platform={platform}
            setPlatform={setPlatform}
            customArgs={customArgs}
            setCustomArgs={setCustomArgs}
            runAction={runAction}
            runExtensionAction={runExtensionAction}
          />
        )}

        {view === "toolchains" && (
          <ToolchainView
            snapshot={snapshot}
            selectedPayloadId={selectedPayload?.id ?? ""}
            setSelectedPayloadId={setSelectedPayloadId}
            planToolchain={planToolchain}
            toolchainPlan={toolchainPlan}
            executePlan={executePlan}
          />
        )}

        {view === "extensions" && (
          <ExtensionsView snapshot={snapshot} setSnapshot={setSnapshot} />
        )}

        {view === "settings" && (
          <SettingsView
            snapshot={snapshot}
            scanRoot={scanRoot}
            engineRoot={engineRoot}
            setScanRoot={setScanRoot}
            setEngineRoot={setEngineRoot}
            chooseScanRoot={() => chooseFolder(setScanRoot)}
            chooseEngineRoot={() => chooseFolder(setEngineRoot)}
            saveRoots={saveRoots}
          />
        )}

        <JobConsole jobs={jobs} />
      </section>
    </main>
  );
}

function ProjectView(props: {
  snapshot: LauncherSnapshot;
  selectedProject: UnrealProject | null;
  projectPath: string;
  setProjectPath: (path: string) => void;
  chooseProjectFile: () => void;
  addProject: () => void;
  scanRoot: string;
  setScanRoot: (path: string) => void;
  chooseScanRoot: () => void;
  scanProjects: () => void;
  configuration: BuildConfiguration;
  setConfiguration: (value: BuildConfiguration) => void;
  platform: string;
  setPlatform: (value: string) => void;
  customArgs: string;
  setCustomArgs: (value: string) => void;
  runAction: (action: ProjectActionRequest["action"], deepClean?: boolean) => void;
  runExtensionAction: (action: ExtensionProjectAction) => void;
}) {
  const enabledActions = props.snapshot.extensions
    .filter((extension) => extension.enabled && extension.validationErrors.length === 0)
    .flatMap((extension) =>
      (extension.manifest.contributes.projectActions ?? []).map((action) => ({
        ...action,
        command: extension.manifest.id
      }))
    );

  return (
    <div className="content-grid">
      <section className="panel main-panel">
        <div className="panel-header">
          <div>
            <p className="eyebrow">Selected project</p>
            <h2>{props.selectedProject?.name ?? "No project selected"}</h2>
          </div>
          {props.selectedProject?.sourceControl && <span className="pill">{props.selectedProject.sourceControl}</span>}
        </div>

        {props.selectedProject ? (
          <>
            <dl className="facts">
              <div>
                <dt>Project file</dt>
                <dd>{props.selectedProject.uprojectPath}</dd>
              </div>
              <div>
                <dt>Engine association</dt>
                <dd>{props.selectedProject.engineAssociation ?? "Not set"}</dd>
              </div>
              <div>
                <dt>Payload override</dt>
                <dd>{props.selectedProject.overrides.payloadId ?? "Use engine default"}</dd>
              </div>
            </dl>

            <div className="action-toolbar">
              <button onClick={() => props.runAction("build")}>
                <Hammer size={18} /> Build
              </button>
              <button onClick={() => props.runAction("regenerate")}>
                <RefreshCw size={18} /> Regenerate Files
              </button>
              <button onClick={() => props.runAction("openFolder")}>
                <FolderOpen size={18} /> Open Folder
              </button>
              <button className="secondary" onClick={() => props.runAction("clean")}>
                <Trash2 size={18} /> Clean
              </button>
              <button className="secondary danger" onClick={() => props.runAction("clean", true)}>
                <Trash2 size={18} /> Deep Clean
              </button>
              {enabledActions.map((action) => (
                <button key={`${action.command}:${action.id}`} className="secondary" onClick={() => props.runExtensionAction(action)}>
                  <Plug size={18} /> {action.title}
                </button>
              ))}
            </div>

            <div className="form-grid compact">
              <label>
                Configuration
                <select value={props.configuration} onChange={(event) => props.setConfiguration(event.target.value as BuildConfiguration)}>
                  {configurations.map((config) => (
                    <option key={config}>{config}</option>
                  ))}
                </select>
              </label>
              <label>
                Platform
                <input value={props.platform} onChange={(event) => props.setPlatform(event.target.value)} />
              </label>
              <label className="wide">
                Custom build args
                <input value={props.customArgs} onChange={(event) => props.setCustomArgs(event.target.value)} placeholder="-WaitMutex -FromMsBuild" />
              </label>
            </div>
          </>
        ) : (
          <p className="muted">Import or scan for a project to enable build actions.</p>
        )}
      </section>

      <section className="panel">
        <div className="panel-header">
          <h2>Add projects</h2>
        </div>
        <div className="stack">
          <label>
            `.uproject` path
            <div className="input-action">
              <input value={props.projectPath} onChange={(event) => props.setProjectPath(event.target.value)} placeholder="C:\\Work\\Game\\Game.uproject" />
              <button className="icon-button" onClick={props.chooseProjectFile} title="Browse project">
                <FolderOpen size={18} />
              </button>
            </div>
          </label>
          <button onClick={props.addProject}>
            <Play size={18} /> Add Project
          </button>
          <label>
            Scan root
            <div className="input-action">
              <input value={props.scanRoot} onChange={(event) => props.setScanRoot(event.target.value)} placeholder="C:\\Repos" />
              <button className="icon-button" onClick={props.chooseScanRoot} title="Browse folder">
                <FolderOpen size={18} />
              </button>
            </div>
          </label>
          <button className="secondary" onClick={props.scanProjects}>
            <Search size={18} /> Scan
          </button>
        </div>
      </section>

      {props.snapshot.extensions
        .filter((extension) => extension.enabled)
        .flatMap((extension) => extension.manifest.contributes.projectPanels ?? [])
        .map((panel) => (
          <section className="panel" key={panel.id}>
            <div className="panel-header">
              <h2>{panel.title}</h2>
            </div>
            <p className="muted">{panel.markdown}</p>
          </section>
        ))}
    </div>
  );
}

function ToolchainView(props: {
  snapshot: LauncherSnapshot;
  selectedPayloadId: string;
  setSelectedPayloadId: (id: string) => void;
  planToolchain: () => void;
  toolchainPlan: ToolchainPlan | null;
  executePlan: () => void;
}) {
  const payload = props.snapshot.payloads.find((item) => item.id === props.selectedPayloadId) ?? props.snapshot.payloads[0];
  const missing = payload ? missingRequiredComponents(payload, props.snapshot.toolchain) : [];

  return (
    <div className="content-grid">
      <section className="panel main-panel">
        <div className="panel-header">
          <div>
            <p className="eyebrow">Toolchain health</p>
            <h2>{props.snapshot.toolchain.supported ? "Windows toolchain management" : "Detection only"}</h2>
          </div>
          <span className={`status ${props.snapshot.toolchain.supported ? "ok" : "warn"}`}>
            {props.snapshot.toolchain.platform}
          </span>
        </div>

        <div className="metric-grid">
          <Metric label="Visual Studio" value={String(props.snapshot.toolchain.visualStudio.length)} />
          <Metric label="MSVC toolsets" value={String(props.snapshot.toolchain.msvcToolsets.length)} />
          <Metric label="Windows SDKs" value={String(props.snapshot.toolchain.windowsSdks.length)} />
          <Metric label=".NET SDKs" value={String(props.snapshot.toolchain.dotnetSdks.length)} />
        </div>

        <div className="list">
          {props.snapshot.toolchain.visualStudio.map((vs) => (
            <div className="list-row" key={vs.instanceId}>
              <ShieldCheck size={18} />
              <div>
                <strong>{vs.displayName}</strong>
                <span>{vs.installationPath}</span>
              </div>
            </div>
          ))}
          {props.snapshot.toolchain.notes.map((note) => (
            <div className="list-row" key={note}>
              <Wrench size={18} />
              <div>{note}</div>
            </div>
          ))}
        </div>
      </section>

      <section className="panel">
        <div className="panel-header">
          <h2>Payload plan</h2>
        </div>
        <div className="stack">
          <label>
            Recommended payload
            <select value={props.selectedPayloadId} onChange={(event) => props.setSelectedPayloadId(event.target.value)}>
              {props.snapshot.payloads.map((item) => (
                <option value={item.id} key={item.id}>
                  {item.label}
                </option>
              ))}
            </select>
          </label>
          {payload && (
            <div className="payload">
              <p>
                <strong>Engine:</strong> {payload.engineVersion}
              </p>
              <p>
                <strong>MSVC:</strong> {payload.recommendedMsvc ?? "Latest supported"}
              </p>
              <p>
                <strong>Windows SDK:</strong> {payload.windowsSdk ?? "Latest supported"}
              </p>
              <p>
                <strong>Missing required:</strong> {missing.length === 0 ? "None detected" : missing.join(", ")}
              </p>
            </div>
          )}
          <button onClick={props.planToolchain}>
            <HardDriveDownload size={18} /> Review Installer Plan
          </button>
          {props.toolchainPlan && (
            <div className="plan-box">
              <strong>Command preview</strong>
              <code>{props.toolchainPlan.commandLine.join(" ")}</code>
              <p>{props.toolchainPlan.notes.join(" ")}</p>
              <button className="danger" onClick={props.executePlan}>
                <ShieldCheck size={18} /> Execute with UAC
              </button>
            </div>
          )}
        </div>
      </section>
    </div>
  );
}

function ExtensionsView(props: { snapshot: LauncherSnapshot; setSnapshot: (snapshot: LauncherSnapshot) => void }) {
  async function toggle(id: string, enabled: boolean) {
    const settings = {
      ...props.snapshot.settings,
      enabledExtensions: {
        ...props.snapshot.settings.enabledExtensions,
        [id]: enabled
      }
    };
    props.setSnapshot(await launcherApi.saveSettings(settings));
  }

  return (
    <div className="content-grid">
      <section className="panel main-panel">
        <div className="panel-header">
          <div>
            <p className="eyebrow">Local extension host</p>
            <h2>Extensions</h2>
          </div>
          <Plug size={22} />
        </div>
        {props.snapshot.extensions.length === 0 ? (
          <p className="muted">Install local extensions under the app data extensions folder or a project `.unreal-launcher/extensions` directory.</p>
        ) : (
          <div className="extension-list">
            {props.snapshot.extensions.map((extension) => (
              <div className="extension-card" key={`${extension.rootPath}:${extension.manifest.id}`}>
                <div>
                  <strong>{extension.manifest.name}</strong>
                  <span>
                    {extension.manifest.publisher} · {extension.manifest.version}
                  </span>
                  {extension.validationErrors.map((validationError) => (
                    <p className="error-inline" key={validationError}>
                      {validationError}
                    </p>
                  ))}
                </div>
                <label className="switch">
                  <input
                    type="checkbox"
                    checked={extension.enabled}
                    onChange={(event) => toggle(extension.manifest.id, event.target.checked)}
                  />
                  <span />
                </label>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function SettingsView(props: {
  snapshot: LauncherSnapshot;
  scanRoot: string;
  engineRoot: string;
  setScanRoot: (path: string) => void;
  setEngineRoot: (path: string) => void;
  chooseScanRoot: () => void;
  chooseEngineRoot: () => void;
  saveRoots: () => void;
}) {
  return (
    <div className="content-grid">
      <section className="panel main-panel">
        <div className="panel-header">
          <h2>Discovery settings</h2>
        </div>
        <div className="form-grid">
          <label>
            Add scan root
            <div className="input-action">
              <input value={props.scanRoot} onChange={(event) => props.setScanRoot(event.target.value)} />
              <button className="icon-button" onClick={props.chooseScanRoot} title="Browse folder">
                <FolderOpen size={18} />
              </button>
            </div>
          </label>
          <label>
            Add engine root
            <div className="input-action">
              <input value={props.engineRoot} onChange={(event) => props.setEngineRoot(event.target.value)} />
              <button className="icon-button" onClick={props.chooseEngineRoot} title="Browse folder">
                <FolderOpen size={18} />
              </button>
            </div>
          </label>
        </div>
        <button onClick={props.saveRoots}>
          <Settings size={18} /> Save Settings
        </button>
        <div className="two-columns">
          <PathList title="Project scan roots" paths={props.snapshot.settings.scanRoots} />
          <PathList title="Engine roots" paths={props.snapshot.settings.engineRoots} />
        </div>
      </section>
    </div>
  );
}

function JobConsole({ jobs }: { jobs: JobRecord[] }) {
  return (
    <section className="console">
      <div className="console-header">
        <strong>Jobs</strong>
        <span>{jobs.length} recent</span>
      </div>
      {jobs.length === 0 ? (
        <p className="muted small">Run a project action or installer plan to see logs.</p>
      ) : (
        jobs.map((job) => (
          <details key={job.id} open={jobs[0]?.id === job.id}>
            <summary>
              <span>{job.title}</span>
              <span className={`status ${job.status === "succeeded" ? "ok" : job.status === "failed" ? "bad" : "warn"}`}>
                {job.status}
              </span>
            </summary>
            <code>{job.commandLine.join(" ")}</code>
            <pre>{job.logs.join("\n")}</pre>
          </details>
        ))
      )}
    </section>
  );
}

function Metric({ label, value }: { label: string; value: string }) {
  return (
    <div className="metric">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}

function PathList({ title, paths }: { title: string; paths: string[] }) {
  return (
    <div className="path-list">
      <h3>{title}</h3>
      {paths.length === 0 ? <p className="muted small">None configured.</p> : paths.map((path) => <code key={path}>{path}</code>)}
    </div>
  );
}

function viewTitle(view: View, selectedProject: UnrealProject | null) {
  if (view === "projects") return selectedProject?.name ?? "Projects";
  if (view === "toolchains") return "Toolchains";
  if (view === "extensions") return "Extensions";
  return "Settings";
}
