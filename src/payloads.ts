import type { PayloadDefinition, ToolchainStatus } from "./types";

export function missingRequiredComponents(
  payload: PayloadDefinition,
  toolchain: ToolchainStatus
): string[] {
  if (!toolchain.supported) {
    return payload.components.filter((component) => component.required).map((component) => component.id);
  }

  const detected = new Set<string>();
  if (toolchain.visualStudio.length > 0) {
    detected.add("Microsoft.VisualStudio.Workload.NativeGame");
  }
  if (toolchain.msvcToolsets.length > 0) {
    detected.add("Microsoft.VisualStudio.Component.VC.Tools.x86.x64");
  }
  if (toolchain.windowsSdks.length > 0) {
    detected.add("Microsoft.VisualStudio.Component.Windows11SDK.26100");
    detected.add("Microsoft.VisualStudio.Component.Windows10SDK.19041");
  }

  return payload.components
    .filter((component) => component.required && !detected.has(component.id))
    .map((component) => component.id);
}
