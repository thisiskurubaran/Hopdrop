// Puts the finished landing page into index.html, so that it can be read before
// or without JavaScript.
import { readFile, writeFile, rm } from "node:fs/promises";
import { render } from "./.ssr/server.js";

const file = new URL("dist/index.html", import.meta.url);
const html = await readFile(file, "utf8");
if (!html.includes("<!--app-->")) throw new Error("dist/index.html has no <!--app-->");
await writeFile(file, html.replace("<!--app-->", () => render()));
await rm(new URL(".ssr", import.meta.url), { recursive: true });
