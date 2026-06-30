# Unreal Project Launcher Extension Guide

Extensions are local trusted packages that add launcher commands, project tools, settings surfaces, and toolchain payloads. They are intentionally manifest-driven in v1: extensions contribute typed UI surfaces instead of mutating the core React app directly.

## Install Locations

The launcher scans these folders:

- User app data: `%APPDATA%\Unreal Project Launcher\extensions\<extension-folder>\`
- Project-local: `<project-root>\.unreal-launcher\extensions\<extension-folder>\`

Each extension folder must contain `unreal-launcher.extension.json`.

## Manifest

```json
{
  "id": "local.git-tools",
  "name": "Git Tools",
  "version": "0.1.0",
  "publisher": "local",
  "entry": "host.mjs",
  "permissions": {
    "filesystem": ["project"],
    "process": true,
    "git": true,
    "network": false,
    "env": ["PATH"]
  },
  "contributes": {
    "projectActions": [
      {
        "id": "git-status",
        "title": "Git Status",
        "command": "git-status",
        "icon": "git-branch"
      }
    ],
    "projectPanels": [
      {
        "id": "git-summary",
        "title": "Git",
        "markdown": "Run Git Status from the project toolbar."
      }
    ],
    "payloads": []
  },
  "compatibility": {
    "launcher": ">=0.1.0",
    "unreal": ["5.4", "5.5", "5.6"]
  }
}
```

### Required Fields

- `id`: stable lowercase identifier, 3-64 characters. Use reverse-DNS or publisher prefix style.
- `name`: display name.
- `version`: semantic version string.
- `publisher`: author or team.
- `entry`: Node-compatible command host file relative to the extension folder.
- `permissions`: declared capability intent shown to users.
- `contributes`: UI, command, hook, and payload contributions.

## Contribution Points

### `projectActions`

Adds buttons to the selected project toolbar. When clicked, the launcher runs the extension host with:

```text
node <entry> <command-id> <context-json>
```

The context JSON includes:

```json
{
  "commandId": "git-status",
  "project": {
    "id": "...",
    "name": "ShooterGame",
    "uprojectPath": "C:\\Repos\\ShooterGame\\ShooterGame.uproject",
    "rootPath": "C:\\Repos\\ShooterGame",
    "engineAssociation": "5.6"
  },
  "launcherVersion": "0.1.0"
}
```

The host should write useful output to stdout and return a non-zero exit code on failure.

### `toolbarCommands`

Global command buttons. These use the same command host protocol as `projectActions`, but may run without a project.

### `projectPanels`

Static typed panels rendered in the project detail view. v1 supports `title` and `markdown` text. Future versions can add richer typed panel data while keeping manifest compatibility.

### `settingsPages`

Static typed settings panels rendered in the extension/settings area.

### `payloads`

Adds custom Visual Studio/MSVC/SDK payload definitions. Use this when a project or engine fork requires a specific MSVC toolset or SDK.

```json
{
  "id": "studio.ue-5.3-msvc-14.36",
  "label": "Studio UE 5.3 MSVC 14.36",
  "engineVersion": "5.3",
  "recommendedMsvc": "14.36",
  "windowsSdk": "10.0.22621",
  "components": [
    {
      "id": "Microsoft.VisualStudio.Workload.NativeGame",
      "name": "Game development with C++",
      "required": true
    },
    {
      "id": "Microsoft.VisualStudio.Component.VC.14.36.17.6.x86.x64",
      "name": "MSVC 14.36 toolset",
      "required": true
    }
  ]
}
```

## Command Host Example

```js
import { spawnSync } from "node:child_process";

const [, , commandId, rawContext] = process.argv;
const context = JSON.parse(rawContext);

if (commandId === "git-status") {
  const result = spawnSync("git", ["status", "--short", "--branch"], {
    cwd: context.project.rootPath,
    encoding: "utf8"
  });
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 0);
}

console.error(`Unknown command: ${commandId}`);
process.exit(2);
```

## Permissions

Permissions are declarative in v1 and are shown before enabling an extension. Extensions are local trusted code, so do not install packages from unknown sources.

- `filesystem`: allowed intent, such as `project`, `engine`, or explicit paths.
- `process`: allows launching subprocesses from the extension host.
- `git`: declares use of Git commands.
- `network`: declares network access.
- `env`: environment variables the extension expects.

## Hooks

v1 reserves these hook names for compatibility, even if a specific build does not yet expose all of them in the UI:

- `beforeBuild`
- `afterBuild`
- `beforeClean`
- `afterClean`
- `beforeRegenerate`
- `afterRegenerate`

Hook command hosts receive the same context JSON as project actions plus the core action request.

## Packaging Checklist

- Keep all extension files inside one folder.
- Include `unreal-launcher.extension.json`.
- Keep the host script deterministic and non-interactive.
- Return non-zero exit codes on failure.
- Avoid shell-specific command strings; spawn executables directly.
- Document any external tools your extension expects, such as Git, Perforce, BuildGraph, Jenkins CLI, or internal deployment tools.

## Testing

1. Copy the extension folder into a scanned install location.
2. Restart or refresh the launcher.
3. Confirm the extension appears without validation errors.
4. Enable it in the Extensions view.
5. Run each command against a throwaway project.
6. Verify stdout/stderr appear in the job console and failures return a failed job.
