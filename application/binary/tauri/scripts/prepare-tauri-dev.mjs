import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const tauriRoot = path.resolve(scriptDir, "..");

const targetDebugDir = path.join(tauriRoot, "src-tauri", "target", "debug");
const sidecarInternalDir = path.resolve(
  tauriRoot,
  "..",
  "sidecar",
  "dist",
  "geti-inspect-backend",
  "_internal",
);
const internalLinkPath = path.join(targetDebugDir, "_internal");

fs.mkdirSync(targetDebugDir, { recursive: true });
fs.rmSync(internalLinkPath, { recursive: true, force: true });

const linkType = process.platform === "win32" ? "junction" : "dir";
fs.symlinkSync(sidecarInternalDir, internalLinkPath, linkType);
