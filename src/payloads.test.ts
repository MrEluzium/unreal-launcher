import { describe, expect, it } from "vitest";
import { missingRequiredComponents } from "./payloads";
import type { PayloadDefinition, ToolchainStatus } from "./types";

const payload: PayloadDefinition = {
  id: "ue-5.6",
  label: "UE 5.6",
  engineVersion: "5.6",
  components: [
    { id: "Microsoft.VisualStudio.Workload.NativeGame", name: "Game development", required: true },
    { id: "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", name: "MSVC", required: true },
    { id: "Optional.Component", name: "Optional", required: false }
  ]
};

const baseToolchain: ToolchainStatus = {
  platform: "windows",
  supported: true,
  visualStudio: [],
  msvcToolsets: [],
  windowsSdks: [],
  dotnetSdks: [],
  runtimes: [],
  notes: []
};

describe("missingRequiredComponents", () => {
  it("returns required components when no toolchain is installed", () => {
    expect(missingRequiredComponents(payload, baseToolchain)).toEqual([
      "Microsoft.VisualStudio.Workload.NativeGame",
      "Microsoft.VisualStudio.Component.VC.Tools.x86.x64"
    ]);
  });

  it("does not require optional components", () => {
    expect(
      missingRequiredComponents(payload, {
        ...baseToolchain,
        visualStudio: [
          {
            instanceId: "vs",
            displayName: "Visual Studio",
            installationPath: "C:/VS"
          }
        ],
        msvcToolsets: ["14.38"]
      })
    ).toEqual([]);
  });
});
