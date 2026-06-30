# Windows Toolchain Acceptance Checklist

Use this checklist before trusting a new payload definition or installer change.

## Detection

- Visual Studio instances appear in the Toolchains view.
- MSVC toolset versions are listed from `VC\Tools\MSVC`.
- Windows SDK versions are listed from `Windows Kits\10\Include`.
- .NET SDK versions appear when `dotnet --list-sdks` is available.
- Non-Windows systems show detection-only status and do not expose installer execution.

## Payload Review

- Select the Unreal Engine payload matching the project or engine version.
- Confirm required components include the game development workload, MSVC tools, Windows SDK, and Unreal VS tools.
- Confirm the command preview uses Visual Studio Installer `setup.exe modify`.
- Confirm `--includeRecommended`, `--passive`, and `--norestart` are present.
- Confirm the selected Visual Studio `--installPath` is correct when modifying an existing instance.

## Execution

- Click Execute only after reviewing the command preview.
- Confirm Windows UAC prompts before installer execution.
- Confirm Visual Studio Installer opens or runs passively.
- Confirm the job console records the installer exit status.
- Refresh detection after installation and verify the expected MSVC/SDK versions are visible.

## Project Actions

- Build `Development Editor` for a known-good C++ Unreal project.
- Regenerate project files with UnrealVersionSelector when installed.
- Run Clean and verify UnrealBuildTool receives `-Clean`.
- Run Deep Clean only on a disposable project and verify `Binaries` and `Intermediate` are removed.
