import { useEffect, useRef } from "react";
import { gsap } from "./hop.js";
import { Glyph } from "./glyphs.jsx";
import { STORE_DATE } from "./parts.js";

const page = (path) => import.meta.env.BASE_URL + path;

// Opens this website when a phone scans it.
const QR = "M1 1h7v1h-7zM10 1h1v1h-1zM13 1h1v1h-1zM16 1h1v1h-1zM18 1h3v1h-3zM23 1h7v1h-7zM1 2h1v1h-1zM7 2h1v1h-1zM9 2h1v1h-1zM12 2h2v1h-2zM16 2h1v1h-1zM19 2h1v1h-1zM21 2h1v1h-1zM23 2h1v1h-1zM29 2h1v1h-1zM1 3h1v1h-1zM3 3h3v1h-3zM7 3h1v1h-1zM9 3h5v1h-5zM16 3h1v1h-1zM18 3h2v1h-2zM23 3h1v1h-1zM25 3h3v1h-3zM29 3h1v1h-1zM1 4h1v1h-1zM3 4h3v1h-3zM7 4h1v1h-1zM10 4h3v1h-3zM15 4h1v1h-1zM20 4h1v1h-1zM23 4h1v1h-1zM25 4h3v1h-3zM29 4h1v1h-1zM1 5h1v1h-1zM3 5h3v1h-3zM7 5h1v1h-1zM9 5h1v1h-1zM14 5h6v1h-6zM23 5h1v1h-1zM25 5h3v1h-3zM29 5h1v1h-1zM1 6h1v1h-1zM7 6h1v1h-1zM9 6h2v1h-2zM12 6h1v1h-1zM14 6h1v1h-1zM16 6h1v1h-1zM18 6h4v1h-4zM23 6h1v1h-1zM29 6h1v1h-1zM1 7h7v1h-7zM9 7h1v1h-1zM11 7h1v1h-1zM13 7h1v1h-1zM15 7h1v1h-1zM17 7h1v1h-1zM19 7h1v1h-1zM21 7h1v1h-1zM23 7h7v1h-7zM9 8h2v1h-2zM13 8h1v1h-1zM16 8h3v1h-3zM20 8h1v1h-1zM1 9h2v1h-2zM4 9h1v1h-1zM7 9h2v1h-2zM11 9h1v1h-1zM14 9h4v1h-4zM21 9h1v1h-1zM23 9h3v1h-3zM27 9h2v1h-2zM1 10h6v1h-6zM8 10h2v1h-2zM11 10h2v1h-2zM14 10h5v1h-5zM21 10h3v1h-3zM26 10h1v1h-1zM29 10h1v1h-1zM3 11h2v1h-2zM7 11h1v1h-1zM10 11h2v1h-2zM15 11h1v1h-1zM17 11h2v1h-2zM20 11h1v1h-1zM23 11h2v1h-2zM26 11h3v1h-3zM4 12h2v1h-2zM14 12h2v1h-2zM17 12h1v1h-1zM19 12h3v1h-3zM27 12h2v1h-2zM1 13h1v1h-1zM3 13h2v1h-2zM7 13h3v1h-3zM13 13h2v1h-2zM16 13h3v1h-3zM21 13h4v1h-4zM26 13h1v1h-1zM28 13h2v1h-2zM2 14h2v1h-2zM6 14h1v1h-1zM9 14h6v1h-6zM17 14h1v1h-1zM20 14h2v1h-2zM2 15h3v1h-3zM7 15h1v1h-1zM13 15h3v1h-3zM18 15h2v1h-2zM23 15h1v1h-1zM25 15h5v1h-5zM2 16h1v1h-1zM5 16h1v1h-1zM8 16h2v1h-2zM13 16h3v1h-3zM17 16h3v1h-3zM23 16h4v1h-4zM28 16h1v1h-1zM1 17h1v1h-1zM3 17h3v1h-3zM7 17h2v1h-2zM10 17h3v1h-3zM16 17h1v1h-1zM18 17h1v1h-1zM20 17h3v1h-3zM28 17h1v1h-1zM2 18h1v1h-1zM8 18h1v1h-1zM10 18h2v1h-2zM14 18h1v1h-1zM17 18h1v1h-1zM19 18h1v1h-1zM22 18h3v1h-3zM26 18h1v1h-1zM29 18h1v1h-1zM1 19h1v1h-1zM3 19h5v1h-5zM10 19h1v1h-1zM15 19h1v1h-1zM25 19h1v1h-1zM28 19h2v1h-2zM4 20h3v1h-3zM8 20h1v1h-1zM11 20h2v1h-2zM16 20h3v1h-3zM21 20h1v1h-1zM24 20h2v1h-2zM28 20h2v1h-2zM1 21h1v1h-1zM4 21h4v1h-4zM9 21h1v1h-1zM11 21h4v1h-4zM16 21h2v1h-2zM21 21h5v1h-5zM27 21h1v1h-1zM9 22h1v1h-1zM12 22h2v1h-2zM17 22h1v1h-1zM21 22h1v1h-1zM25 22h1v1h-1zM27 22h3v1h-3zM1 23h7v1h-7zM9 23h5v1h-5zM19 23h1v1h-1zM21 23h1v1h-1zM23 23h1v1h-1zM25 23h1v1h-1zM28 23h1v1h-1zM1 24h1v1h-1zM7 24h1v1h-1zM10 24h1v1h-1zM12 24h3v1h-3zM17 24h1v1h-1zM21 24h1v1h-1zM25 24h5v1h-5zM1 25h1v1h-1zM3 25h3v1h-3zM7 25h1v1h-1zM12 25h1v1h-1zM15 25h4v1h-4zM21 25h5v1h-5zM1 26h1v1h-1zM3 26h3v1h-3zM7 26h1v1h-1zM9 26h2v1h-2zM12 26h1v1h-1zM14 26h1v1h-1zM17 26h3v1h-3zM21 26h1v1h-1zM23 26h6v1h-6zM1 27h1v1h-1zM3 27h3v1h-3zM7 27h1v1h-1zM11 27h2v1h-2zM14 27h2v1h-2zM17 27h2v1h-2zM22 27h1v1h-1zM25 27h3v1h-3zM29 27h1v1h-1zM1 28h1v1h-1zM7 28h1v1h-1zM9 28h4v1h-4zM18 28h2v1h-2zM21 28h1v1h-1zM24 28h1v1h-1zM28 28h1v1h-1zM1 29h7v1h-7zM9 29h1v1h-1zM11 29h1v1h-1zM13 29h2v1h-2zM18 29h1v1h-1zM21 29h2v1h-2zM24 29h2v1h-2zM28 29h1v1h-1z";

const THINGS = [
  ["photo", "Files, photos and videos", "One or many, from the app or from another app’s share menu. On Android, installed apps too."],
  ["folder", "Whole folders", "With what’s in them. From a phone, up to 800 files."],
  ["text", "Text and the clipboard", "A link, an address, a note, or what you just copied."],
  [null, "Far away? Show a code", "It also works between two different networks, and pairs the devices for next time."],
  ["link", "No Hopdrop? Open a link", "Any browser on the same network can download, or send to you. Add a PIN or encryption."],
];

export const Things = () => (
  <section className="things">
    <h2>What you can send, and how it gets there</h2>
    <ul>
      {THINGS.map(([glyph, title, text]) => (
        <li key={title}>
          {glyph ? <Glyph name={glyph} all /> : (
            <svg className="qr" viewBox="-2 -2 35 35" role="img" aria-label="A code that opens this website">
              <rect x="-2" y="-2" width="35" height="35" fill="#f2f4ff" />
              <path d={QR} fill="#08090f" />
            </svg>
          )}
          <h3>{title}</h3>
          <p>{text}</p>
        </li>
      ))}
    </ul>
  </section>
);

const Hidden = ({ width }) => (
  <>
    <svg className="bar" style={{ width }} aria-hidden="true">
      <pattern id="dots" width="12" height="12" patternUnits="userSpaceOnUse"><circle cx="6" cy="6" r="3.2" /></pattern>
      <rect width="100%" height="100%" fill="url(#dots)" />
    </svg>
    <span className="sr">Not visible</span>
  </>
);

export function Privacy() {
  const table = useRef(null);
  useEffect(() => {
    const media = gsap.matchMedia();
    media.add("(prefers-reduced-motion: no-preference)", () => {
      gsap.from(table.current.querySelectorAll(".bar"), {
        scaleX: 0,
        transformOrigin: "0 50%",
        duration: 0.7,
        ease: "power3.inOut",
        stagger: 0.12,
        scrollTrigger: { trigger: table.current, start: "top 65%" },
      });
    });
    return () => media.revert();
  }, []);
  return (
    <section className="privacy">
      <h2>What a relay server gets to see</h2>
      <div className="privacy-body">
        <table ref={table}>
          <caption className="sr">What the relay servers can and can’t see</caption>
          <tbody>
            <tr><th scope="row">Device ID</th><td>7c1e 90b4 52fa …</td></tr>
            <tr><th scope="row">IP address</th><td>203.0.113.24</td></tr>
            <tr><th scope="row">Device name</th><td><Hidden width="58%" /></td></tr>
            <tr><th scope="row">File names</th><td><Hidden width="86%" /></td></tr>
            <tr><th scope="row">What’s inside</th><td><Hidden width="100%" /></td></tr>
          </tbody>
        </table>
        <div className="facts">
          <p>
            To help devices on different networks find each other, Hopdrop uses public servers run by n0, the makers of
            iroh. If no direct connection works, encrypted data passes through them. They can’t open it.
          </p>
          <p>Don’t want that? “Local network only” in Settings contacts no outside server.</p>
          <p>The Hopdrop project itself gets nothing. It has no servers, no accounts, no ads and no statistics.</p>
          <p>
            One thing to know: a web link is not encrypted unless you turn on “Encrypt”. Until then, others on the same
            network could read along.
          </p>
          <p>
            <a href={page("privacy/")}>Read the privacy policy</a>
          </p>
        </div>
      </div>
    </section>
  );
}

const PLATFORMS = [
  ["Android", "Android 7 or later", "Needs testing", "Builds and installs. The newest screens still need a try on real phones."],
  ["iPhone and iPad", "iOS 18 or later", "Needs testing", "Runs, though most testing was in the simulator. Finding nearby devices needs a permission from Apple; until then, use codes. Keep the app open while it sends."],
  ["Mac", "Apple silicon, macOS 15 or later", "Works", "Keeps receiving from the menu bar. Not notarized, so other Macs warn before opening it."],
  ["Windows", "", "Not run yet", "In development. It compiles, but nobody has run it yet."],
  ["Command line", "Mac, Linux, Windows", "Works on the Mac", "On Linux and Windows it passes the automatic tests, but nobody has used it there yet."],
];

export const Where = () => (
  <section className="where">
    <div className="where-head">
      <h2>Where it runs today</h2>
      <p>
        This is an early version, so here is how far along each one is. Android, iPhone and iPad are planned for the stores
        in {STORE_DATE}. <a href={page("downloads/")}>See all downloads</a>
      </p>
    </div>
    <ul>
      {PLATFORMS.map(([name, needs, state, status]) => (
        <li key={name}>
          <h3>{name}</h3>
          <p>{status}{needs && <span>{needs}</span>}</p>
          <span className={`state ${state.startsWith("Works") ? "good" : ""}`}>{state}</span>
        </li>
      ))}
    </ul>
  </section>
);
