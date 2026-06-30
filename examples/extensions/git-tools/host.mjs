import { spawnSync } from "node:child_process";

const [, , commandId, rawContext] = process.argv;
const context = JSON.parse(rawContext);

if (commandId === "git-status") {
  if (!context.project?.rootPath) {
    console.error("Git Status requires a selected project.");
    process.exit(2);
  }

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
