export type BuildConfiguration =
  | "DebugGame Editor"
  | "Development Editor"
  | "DebugGame"
  | "Development"
  | "Shipping";

export interface ProjectOverrides {
  payloadId?: string | null;
  msvcVersion?: string | null;
}

export interface UnrealProject {
  id: string;
  name: string;
  uprojectPath: string;
  rootPath: string;
  engineAssociation?: string | null;
  sourceControl?: string | null;
  lastStatus?: string | null;
  overrides: ProjectOverrides;
}

export interface EngineInstall {
  id: string;
  label: string;
  version?: string | null;
  path: string;
  source: string;
}

export interface PayloadComponent {
  id: string;
  name: string;
  required: boolean;
}

export interface PayloadDefinition {
  id: string;
  label: string;
  engineVersion: string;
  recommendedMsvc?: string | null;
  windowsSdk?: string | null;
  components: PayloadComponent[];
}

export interface VisualStudioInstall {
  instanceId: string;
  displayName: string;
  installationPath: string;
  installationVersion?: string | null;
  productId?: string | null;
  catalogProductLineVersion?: string | null;
}

export interface ToolchainStatus {
  platform: string;
  supported: boolean;
  visualStudio: VisualStudioInstall[];
  msvcToolsets: string[];
  windowsSdks: string[];
  dotnetSdks: string[];
  runtimes: string[];
  notes: string[];
}

export interface LauncherSettings {
  scanRoots: string[];
  engineRoots: string[];
  selectedPayloadByEngine: Record<string, string>;
  enabledExtensions: Record<string, boolean>;
}

export interface ExtensionPermissionSet {
  filesystem?: string[];
  process?: boolean;
  git?: boolean;
  network?: boolean;
  env?: string[];
}

export interface ExtensionProjectAction {
  id: string;
  title: string;
  command: string;
  icon?: string | null;
  when?: string | null;
}

export interface ExtensionPanel {
  id: string;
  title: string;
  markdown?: string | null;
}

export interface ExtensionManifest {
  id: string;
  name: string;
  version: string;
  publisher: string;
  entry: string;
  permissions: ExtensionPermissionSet;
  contributes: {
    projectActions?: ExtensionProjectAction[];
    toolbarCommands?: ExtensionProjectAction[];
    projectPanels?: ExtensionPanel[];
    settingsPages?: ExtensionPanel[];
    payloads?: PayloadDefinition[];
  };
  compatibility?: {
    launcher?: string | null;
    unreal?: string[] | null;
  } | null;
}

export interface LoadedExtension {
  rootPath: string;
  manifest: ExtensionManifest;
  enabled: boolean;
  validationErrors: string[];
}

export interface LauncherSnapshot {
  settings: LauncherSettings;
  projects: UnrealProject[];
  engines: EngineInstall[];
  toolchain: ToolchainStatus;
  payloads: PayloadDefinition[];
  extensions: LoadedExtension[];
}

export interface ToolchainPlan {
  id: string;
  payloadId: string;
  installPath?: string | null;
  componentsToAdd: string[];
  commandLine: string[];
  requiresElevation: boolean;
  notes: string[];
}

export interface ProjectActionRequest {
  projectId: string;
  action: "build" | "regenerate" | "openFolder" | "clean";
  configuration?: BuildConfiguration;
  platform?: string;
  customArgs?: string;
  deepClean?: boolean;
}

export interface JobRecord {
  id: string;
  title: string;
  status: "queued" | "running" | "succeeded" | "failed";
  commandLine: string[];
  logs: string[];
  startedAt: string;
  finishedAt?: string | null;
}
