# Unreal Project Launcher

A Tauri + React desktop launcher for Unreal Engine projects with source codebases. The app is designed to manage project discovery, Unreal build actions, Visual Studio/MSVC/SDK payload review, and local extensions.

## Current Features

- Add `.uproject` files manually or scan configured workspace folders.
- Detect configured Unreal Engine roots and Epic-installed engines on Windows.
- Detect Visual Studio instances, MSVC toolsets, Windows SDKs, and .NET SDKs on Windows.
- Review Visual Studio Installer component payloads before running an elevated install/update command.
- Run project actions: Build, Regenerate Files, Open Folder, Clean, and Deep Clean.
- Load local extensions from app data and project-local extension folders.
- Render extension-contributed project actions and project panels.

## Development

```powershell
npm install
npm run tauri:dev
```

Frontend-only preview:

```powershell
npm run dev
```

Checks:

```powershell
npm test
npm run build
cd src-tauri
cargo test
```

## Extension Development

See [docs/extensions.md](docs/extensions.md).

## Windows Toolchain QA

See [docs/windows-toolchain-checklist.md](docs/windows-toolchain-checklist.md).
