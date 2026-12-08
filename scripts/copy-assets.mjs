import { copyFile, mkdir } from "node:fs/promises";

await mkdir("../static/js", { recursive: true });
await copyFile("node_modules/htmx.org/dist/htmx.min.js", "../static/js/htmx.min.js");
await copyFile("src/enhance.js", "../static/js/enhance.js");
