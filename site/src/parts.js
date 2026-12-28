import { readFileSync } from "node:fs";

// The header and footer that every page shares. vite.config.js puts them in.
export const REPO = "https://github.com/thisiskurubaran/Hopdrop";

/** When the apps are planned to be in the stores. */
export const STORE_DATE = "early 2027";

const STORES = [
  ["Google Play", "M22.018 13.298l-3.919 2.218-3.515-3.493 3.543-3.521 3.891 2.202a1.49 1.49 0 0 1 0 2.594zM1.337.924a1.486 1.486 0 0 0-.112.568v21.017c0 .217.045.419.124.6l11.155-11.087L1.337.924zm12.207 10.065l3.258-3.238L3.45.195a1.466 1.466 0 0 0-.946-.179l11.04 10.973zm0 2.067l-11 10.933c.298.036.612-.016.906-.183l13.324-7.54-3.23-3.21z"],
  ["App Store", "M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701"],
];
/** Not links yet: there is nothing to open before that day. */
export const stores = (only) =>
  `<ul class="stores">${STORES.filter(([name]) => !only || name === only)
    .map(([name, path]) => `<li><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${path}"/></svg><span><small>Coming soon to</small> ${name}</span></li>`)
    .join("")}</ul>`;

const logo = `<svg viewBox="201 184 624 656" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width="112" stroke-linecap="round"><path d="M342 240V784"/><path d="M342 560a160 160 0 0 1 320 0"/></g><circle cx="662" cy="762" r="78" fill="#FFC53D"/></svg>`;

const header = (base) => `<a class="skip" href="#main">Skip to content</a>
<header class="top">
  <a class="home" href="${base}">${logo}<span>Hopdrop</span></a>
  <nav aria-label="Main">
    <a class="wide" href="${base}#how">How it works</a>
    <a class="wide" href="${base}#architecture">Architecture</a>
    <a class="wide" href="${base}#compare">Compare</a>
    <a href="${base}downloads/">Downloads</a>
    <a class="wide" href="${base}privacy/">Privacy</a>
    <a href="${base}support/">Help</a>
    <a href="${REPO}">GitHub</a>
  </nav>
</header>`;

const footer = (base) => `<footer class="foot">
  <nav aria-label="Footer">
    <ul>
      <li><a href="${base}">Home</a></li>
      <li><a href="${base}downloads/">Downloads</a></li>
      <li><a href="${base}test/">Join the Android test</a></li>
      <li><a href="${base}changelog/">Changelog</a></li>
      <li><a href="${base}support/">Help</a></li>
      <li><a href="${base}privacy/">Privacy policy</a></li>
      <li><a href="${base}terms/">Terms</a></li>
      <li><a href="${base}licenses/">Licenses</a></li>
    </ul>
    <ul>
      <li><a href="${REPO}">Source code</a></li>
      <li><a href="${REPO}/issues">Report a problem</a></li>
      <li><a href="mailto:thisiskurubaran@gmail.com">thisiskurubaran@gmail.com</a></li>
    </ul>
  </nav>
  <p>Made by Hopdrop contributors. MIT license.<br>This site sets no cookies and has no analytics.</p>
</footer>`;

const font = (name) =>
  `<link rel="preload" as="font" type="font/woff2" crossorigin href="/node_modules/@fontsource-variable/${name}/files/${name}-latin-wght-normal.woff2" />`;

const head = `<meta name="theme-color" content="#08090F" />
    <link rel="icon" href="/icon.svg" type="image/svg+xml" />
    <link rel="apple-touch-icon" href="/icon-512.png" />
    ${font("gabarito")}
    ${font("hanken-grotesk")}
    <link rel="stylesheet" href="/src/site.css" />`;

/** CHANGELOG.md as HTML, with a link to each version. It only uses headings, bold lines and lists. */
const changelog = () => {
  const text = readFileSync(new URL("../../CHANGELOG.md", import.meta.url), "utf8");
  const plain = (line) => line.replace(/&/g, "&amp;").replace(/</g, "&lt;");
  const links = [];
  const blocks = text.split(/\n(?=## )/).slice(1).join("\n").split(/\n\n+|\n(?=- )|(?<=\*\*)\n/).map((block) => {
    const line = plain(block.trim().replace(/\n\s*/g, " "));
    if (line.startsWith("## ")) {
      const [, version, date] = line.match(/^## (\S+)(?: \((.+)\))?$/);
      const id = `v${version.replaceAll(".", "-")}`;
      links.push(`<a href="#${id}">Version ${version}</a>`);
      return `<h2 id="${id}">Version ${version}</h2>${date ? `<p>${date}</p>` : ""}`;
    }
    if (line.startsWith("**")) return `<h3>${line.replaceAll("**", "")}</h3>`;
    return line.startsWith("- ") ? `<li>${line.slice(2)}</li>` : `<p>${line}</p>`;
  });
  const body = blocks.join("\n").replace(/(?:<li>.*<\/li>\n?)+/g, (items) => `<ul>\n${items}</ul>\n`);
  return `<nav class="paper-nav" aria-label="Versions">${links.join("")}</nav>\n<div class="text">${body}</div>`;
};

export const parts = (base) => ({
  name: "hopdrop-parts",
  transformIndexHtml: {
    order: "pre",
    handler: (html) =>
      html
        .replace("<!--head-->", head)
        .replace("<!--changelog-->", changelog)
        .replace(/<!--store:(.*?)-->/g, (_, name) => stores(name))
        .replaceAll("<!--store-date-->", STORE_DATE)
        .replace("<!--header-->", () => header(base))
        .replace("<!--footer-->", () => footer(base)),
  },
});
