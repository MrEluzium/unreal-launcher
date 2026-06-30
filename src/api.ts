import { invoke } from "@tauri-apps/api/core";
import type {
  JobRecord,
  LauncherSettings,
  LauncherSnapshot,
  ProjectActionRequest,
  ToolchainPlan
} from "./types";

const demoSnapshot: LauncherSnapshot = {
  settings: {
    scanRoots: [],
    engineRoots: [],
    selectedPayloadByEngine: {},
    enabledExtensions: {}
  },
  projects: [],
  engines: [],
  payloads: [
    {
      id: "ue-5.6-vs2022",
      label: "Unreal Engine 5.6 + Visual Studio 2022",
      engineVersion: "5.6",
      recommendedMsvc: "14.38 or newer",
      windowsSdk: "10.0.26100 or newer",
      components: [
        {
          id: "Microsoft.VisualStudio.Workload.NativeGame",
          name: "Game development with C++",
          required: true
        },
        {
          id: "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
          name: "MSVC x64/x86 build tools",
          required: true
        },
        {
          id: "Microsoft.VisualStudio.Component.Windows11SDK.26100",
          name: "Windows 11 SDK",
          required: true
        }
      ]
    }
  ],
  toolchain: {
    platform: "browser-preview",
    supported: false,
    visualStudio: [],
    msvcToolsets: [],
    windowsSdks: [],
    dotnetSdks: [],
    runtimes: [],
    notes: ["Run inside Tauri to inspect local Unreal and Visual Studio installations."]
  },
  extensions: []
};

async function call<T>(command: string, args?: Record<string, unknown>, fallback?: T): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    if (fallback !== undefined) {
      console.warn(`Using fallback for ${command}:`, error);
      return fallback;
    }
    throw error;
  }
}

export const launcherApi = {
  getState: () => call<LauncherSnapshot>("get_launcher_state", undefined, demoSnapshot),
  saveSettings: (settings: LauncherSettings) => call<LauncherSnapshot>("save_settings", { settings }, demoSnapshot),
  addProject: (path: string) => call<LauncherSnapshot>("add_project", { path }, demoSnapshot),
  scanProjects: (roots: string[]) => call<LauncherSnapshot>("scan_projects", { roots }, demoSnapshot),
  planToolchain: (payloadId: string, installPath?: string | null) =>
    call<ToolchainPlan>("plan_toolchain", { payloadId, installPath }),
  executeToolchainPlan: (plan: ToolchainPlan) => call<JobRecord>("execute_toolchain_plan", { plan }),
  runProjectAction: (request: ProjectActionRequest) => call<JobRecord>("run_project_action", { request }),
  runExtensionCommand: (extensionId: string, commandId: string, projectId?: string | null) =>
    call<JobRecord>("run_extension_command", { extensionId, commandId, projectId })
};
