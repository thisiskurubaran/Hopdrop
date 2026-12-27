// The header and footer that every page shares. vite.config.js puts them in.
export const REPO = "https://github.com/thisiskurubaran/Hopdrop";

const logo = `<svg viewBox="201 184 624 656" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width="112" stroke-linecap="round"><path d="M342 240V784"/><path d="M342 560a160 160 0 0 1 320 0"/></g><circle cx="662" cy="762" r="78" fill="#FFC53D"/></svg>`;

const header = (base) => `<a class="skip" href="#main">Skip to content</a>
<header class="top">
  <a class="home" href="${base}">${logo}<span>Hopdrop</span></a>
  <nav aria-label="Main">
    <a class="wide" href="${base}#how">How it works</a>
    <a href="${base}privacy/">Privacy</a>
    <a href="${base}support/">Help</a>
    <a href="${REPO}">GitHub</a>
  </nav>
</header>`;

const footer = (base) => `<footer class="foot">
  <nav aria-label="Footer">
    <ul>
      <li><a href="${base}">Home</a></li>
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
  <div class="foot-word" aria-hidden="true">Hopdrop<i></i></div>
</footer>`;

const font = (name) =>
  `<link rel="preload" as="font" type="font/woff2" crossorigin href="/node_modules/@fontsource-variable/${name}/files/${name}-latin-wght-normal.woff2" />`;

const head = `<meta name="theme-color" content="#2746E8" />
    <link rel="icon" href="/icon.svg" type="image/svg+xml" />
    <link rel="apple-touch-icon" href="/icon-512.png" />
    ${font("gabarito")}
    ${font("hanken-grotesk")}
    <link rel="stylesheet" href="/src/site.css" />`;

export const parts = (base) => ({
  name: "hopdrop-parts",
  transformIndexHtml: {
    order: "pre",
    handler: (html) =>
      html
        .replace("<!--head-->", head)
        .replace("<!--header-->", () => header(base))
        .replace("<!--footer-->", () => footer(base)),
  },
});
