// index.html bitta joyda (repo ildizida) saqlanadi - bu shunchaki uni
// Tauri kutadigan alohida frontend-dist papkasiga nusxalaydi, shunda
// src-tauri/, .git/ va h.k. ilova paketiga qo'shilib ketmaydi.
import { mkdirSync, copyFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const here = dirname(fileURLToPath(import.meta.url));
const distDir = join(here, "frontend-dist");

mkdirSync(distDir, { recursive: true });
copyFileSync(join(here, "..", "index.html"), join(distDir, "index.html"));
copyFileSync(join(here, "..", "widget.html"), join(distDir, "widget.html"));
