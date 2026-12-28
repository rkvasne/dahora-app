import { existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";

const isWin = process.platform === "win32";
const venvPython = resolve(
  process.cwd(),
  isWin ? ".venv/Scripts/python.exe" : ".venv/bin/python",
);

const pythonCmd = existsSync(venvPython)
  ? venvPython
  : isWin
    ? "py"
    : "python3";
const args = process.argv.slice(2);

const result = spawnSync(pythonCmd, args, {
  stdio: "inherit",
});

if (result.error) {
  console.error(`Failed to run ${pythonCmd}: ${result.error.message}`);
  process.exit(1);
}

process.exit(result.status ?? 1);
