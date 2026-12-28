# Hopdrop website

The landing page is React with GSAP and Motion. The legal and help pages are plain
HTML that works without JavaScript.

    npm install
    npm run dev      # work on it
    npm run build    # finished site in dist/

It is built for https://thisiskurubaran.github.io/Hopdrop/. To serve it from another
address, change `base` in `vite.config.js` and the addresses in the page heads.

- `src/App.jsx`: the landing page. `prerender.js` puts its HTML into `index.html`.
- `src/site.css`: the styles of all pages.
- `src/parts.js`: the header and footer of all pages.
- `changelog/`: shows `CHANGELOG.md` from the top folder. Change it there.
- `privacy/`, `terms/`, `support/`, `licenses/`, `404.html`: the other pages.

When the app changes what it stores, sends or asks permission for, change
`privacy/index.html` and its date too.
