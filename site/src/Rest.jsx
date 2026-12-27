import { useEffect, useRef } from "react";
import { motion, useReducedMotion } from "motion/react";
import { gsap } from "./hop.js";
import { Device } from "./Devices.jsx";
import { Art } from "./Files.jsx";
import { REPO } from "./parts.js";

const page = (path) => import.meta.env.BASE_URL + path;

// Opens this website when a phone scans it.
const QR = "M1 1h7v1h-7zM10 1h1v1h-1zM13 1h1v1h-1zM16 1h1v1h-1zM18 1h3v1h-3zM23 1h7v1h-7zM1 2h1v1h-1zM7 2h1v1h-1zM9 2h1v1h-1zM12 2h2v1h-2zM16 2h1v1h-1zM19 2h1v1h-1zM21 2h1v1h-1zM23 2h1v1h-1zM29 2h1v1h-1zM1 3h1v1h-1zM3 3h3v1h-3zM7 3h1v1h-1zM9 3h5v1h-5zM16 3h1v1h-1zM18 3h2v1h-2zM23 3h1v1h-1zM25 3h3v1h-3zM29 3h1v1h-1zM1 4h1v1h-1zM3 4h3v1h-3zM7 4h1v1h-1zM10 4h3v1h-3zM15 4h1v1h-1zM20 4h1v1h-1zM23 4h1v1h-1zM25 4h3v1h-3zM29 4h1v1h-1zM1 5h1v1h-1zM3 5h3v1h-3zM7 5h1v1h-1zM9 5h1v1h-1zM14 5h6v1h-6zM23 5h1v1h-1zM25 5h3v1h-3zM29 5h1v1h-1zM1 6h1v1h-1zM7 6h1v1h-1zM9 6h2v1h-2zM12 6h1v1h-1zM14 6h1v1h-1zM16 6h1v1h-1zM18 6h4v1h-4zM23 6h1v1h-1zM29 6h1v1h-1zM1 7h7v1h-7zM9 7h1v1h-1zM11 7h1v1h-1zM13 7h1v1h-1zM15 7h1v1h-1zM17 7h1v1h-1zM19 7h1v1h-1zM21 7h1v1h-1zM23 7h7v1h-7zM9 8h2v1h-2zM13 8h1v1h-1zM16 8h3v1h-3zM20 8h1v1h-1zM1 9h2v1h-2zM4 9h1v1h-1zM7 9h2v1h-2zM11 9h1v1h-1zM14 9h4v1h-4zM21 9h1v1h-1zM23 9h3v1h-3zM27 9h2v1h-2zM1 10h6v1h-6zM8 10h2v1h-2zM11 10h2v1h-2zM14 10h5v1h-5zM21 10h3v1h-3zM26 10h1v1h-1zM29 10h1v1h-1zM3 11h2v1h-2zM7 11h1v1h-1zM10 11h2v1h-2zM15 11h1v1h-1zM17 11h2v1h-2zM20 11h1v1h-1zM23 11h2v1h-2zM26 11h3v1h-3zM4 12h2v1h-2zM14 12h2v1h-2zM17 12h1v1h-1zM19 12h3v1h-3zM27 12h2v1h-2zM1 13h1v1h-1zM3 13h2v1h-2zM7 13h3v1h-3zM13 13h2v1h-2zM16 13h3v1h-3zM21 13h4v1h-4zM26 13h1v1h-1zM28 13h2v1h-2zM2 14h2v1h-2zM6 14h1v1h-1zM9 14h6v1h-6zM17 14h1v1h-1zM20 14h2v1h-2zM2 15h3v1h-3zM7 15h1v1h-1zM13 15h3v1h-3zM18 15h2v1h-2zM23 15h1v1h-1zM25 15h5v1h-5zM2 16h1v1h-1zM5 16h1v1h-1zM8 16h2v1h-2zM13 16h3v1h-3zM17 16h3v1h-3zM23 16h4v1h-4zM28 16h1v1h-1zM1 17h1v1h-1zM3 17h3v1h-3zM7 17h2v1h-2zM10 17h3v1h-3zM16 17h1v1h-1zM18 17h1v1h-1zM20 17h3v1h-3zM28 17h1v1h-1zM2 18h1v1h-1zM8 18h1v1h-1zM10 18h2v1h-2zM14 18h1v1h-1zM17 18h1v1h-1zM19 18h1v1h-1zM22 18h3v1h-3zM26 18h1v1h-1zM29 18h1v1h-1zM1 19h1v1h-1zM3 19h5v1h-5zM10 19h1v1h-1zM15 19h1v1h-1zM25 19h1v1h-1zM28 19h2v1h-2zM4 20h3v1h-3zM8 20h1v1h-1zM11 20h2v1h-2zM16 20h3v1h-3zM21 20h1v1h-1zM24 20h2v1h-2zM28 20h2v1h-2zM1 21h1v1h-1zM4 21h4v1h-4zM9 21h1v1h-1zM11 21h4v1h-4zM16 21h2v1h-2zM21 21h5v1h-5zM27 21h1v1h-1zM9 22h1v1h-1zM12 22h2v1h-2zM17 22h1v1h-1zM21 22h1v1h-1zM25 22h1v1h-1zM27 22h3v1h-3zM1 23h7v1h-7zM9 23h5v1h-5zM19 23h1v1h-1zM21 23h1v1h-1zM23 23h1v1h-1zM25 23h1v1h-1zM28 23h1v1h-1zM1 24h1v1h-1zM7 24h1v1h-1zM10 24h1v1h-1zM12 24h3v1h-3zM17 24h1v1h-1zM21 24h1v1h-1zM25 24h5v1h-5zM1 25h1v1h-1zM3 25h3v1h-3zM7 25h1v1h-1zM12 25h1v1h-1zM15 25h4v1h-4zM21 25h5v1h-5zM1 26h1v1h-1zM3 26h3v1h-3zM7 26h1v1h-1zM9 26h2v1h-2zM12 26h1v1h-1zM14 26h1v1h-1zM17 26h3v1h-3zM21 26h1v1h-1zM23 26h6v1h-6zM1 27h1v1h-1zM3 27h3v1h-3zM7 27h1v1h-1zM11 27h2v1h-2zM14 27h2v1h-2zM17 27h2v1h-2zM22 27h1v1h-1zM25 27h3v1h-3zM29 27h1v1h-1zM1 28h1v1h-1zM7 28h1v1h-1zM9 28h4v1h-4zM18 28h2v1h-2zM21 28h1v1h-1zM24 28h1v1h-1zM28 28h1v1h-1zM1 29h7v1h-7zM9 29h1v1h-1zM11 29h1v1h-1zM13 29h2v1h-2zM18 29h1v1h-1zM21 29h2v1h-2zM24 29h2v1h-2zM28 29h1v1h-1z";

const SPRING = { type: "spring", stiffness: 170, damping: 17 };
const seen = { once: true, amount: 0.55 };
const FAN = [["film", -168, -13], ["note", -58, -4], ["folder", 58, 5], ["photo", 168, 13]];

export function Things() {
  const calm = useReducedMotion();
  // Movements start from a place that also looks right when nothing moves.
  const move = (from, to, delay = 0) => ({
    initial: from,
    whileInView: to,
    viewport: seen,
    transition: calm ? { duration: 0 } : { ...SPRING, delay },
  });
  return (
    <section className="things">
      <h2>What you can send, and how it gets there</h2>
      <div className="bento">
        <article className="cell files">
          <div className="fan" aria-hidden="true">
            {FAN.map(([id, x, turn], i) => (
              <motion.div key={id} {...move({ x: x * 0.25 + "%", rotate: 0 }, { x: x * 0.62 + "%", rotate: turn }, i * 0.05)} whileHover={{ y: -18 }}>
                <Art id={id} />
              </motion.div>
            ))}
          </div>
          <h3>Files, photos and videos</h3>
          <p>One or many, from the app or from another app’s share menu. On Android, installed apps too.</p>
        </article>

        <article className="cell folders">
          <div className="big-folder" aria-hidden="true">
            <i className="back" />
            {["#fff", "#BFD0FF", "#2746E8"].map((color, i) => (
              <motion.i key={color} className="sheet" style={{ background: color, left: `${16 + i * 13}%` }} {...move({ y: "42%" }, { y: `${i * 9}%`, rotate: (i - 1) * 7 }, 0.1 + i * 0.08)} />
            ))}
            <i className="front" />
          </div>
          <h3>Whole folders</h3>
          <p>With what’s in them. From a phone, up to 800 files.</p>
        </article>

        <article className="cell words">
          <div className="notes" aria-hidden="true">
            <motion.p {...move({ x: "-8%" }, { x: 0 })}>The gate code is 4471</motion.p>
            <motion.p className="mine" {...move({ x: "8%" }, { x: 0 }, 0.12)}>example.com/tickets</motion.p>
            <motion.p {...move({ x: "-8%" }, { x: 0 }, 0.24)}>12 Harbour Street</motion.p>
          </div>
          <h3>Text and the clipboard</h3>
          <p>A link, an address, a note, or what you just copied.</p>
        </article>

        <article className="cell code">
          <motion.svg className="qr" viewBox="-1 -1 33 33" role="img" aria-label="A code that opens this website" {...move({ rotate: -8, scale: 0.92 }, { rotate: 0, scale: 1 })}>
            <rect x="-1" y="-1" width="33" height="33" rx="4" fill="#fff" />
            <path d={QR} fill="#10163A" />
          </motion.svg>
          <h3>Far away? Show a code</h3>
          <p>It also works between two different networks, and pairs the devices for next time.</p>
        </article>

        <article className="cell link">
          <motion.div className="browser" aria-hidden="true" {...move({ y: "10%" }, { y: 0 })}>
            <div><i /><i /><i /><span>192.168.1.20</span></div>
            <p>This link needs a PIN</p>
            <ol><li>4</li><li>7</li><li>1</li><li className="caret" /></ol>
          </motion.div>
          <h3>No Hopdrop? Open a link</h3>
          <p>Any browser on the same network can download, or send to you. Add a PIN or encryption.</p>
        </article>
      </div>
    </section>
  );
}

const Hidden = ({ width }) => (
  <>
    <span className="bar" style={{ width }} aria-hidden="true" />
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
  ["Android", "phone", "Android 7 or later", "Needs testing", "Builds and installs. The newest screens still need a try on real phones."],
  ["iPhone and iPad", "tablet", "iOS 18 or later", "Needs testing", "Runs, though most testing was in the simulator. Finding nearby devices needs a permission from Apple; until then, use codes. Keep the app open while it sends."],
  ["Mac", "laptop", "Apple silicon, macOS 15 or later", "Works", "Keeps receiving from the menu bar. Not notarized, so other Macs warn before opening it."],
  ["Windows", "desktop", "", "Not run yet", "In development. It compiles, but nobody has run it yet."],
  ["Command line", null, "Mac, Linux, Windows", "Works on the Mac", "On Linux and Windows it passes the automatic tests, but nobody has used it there yet."],
];

export const Where = () => (
  <section className="where">
    <h2>Where it runs today</h2>
    <p className="lead">This is an early version. For now you build it from the source yourself, so here is how far along each one is.</p>
    <ul>
      {PLATFORMS.map(([name, kind, needs, state, status]) => (
        <motion.li key={name} whileHover="up">
          <div className="where-art" aria-hidden="true">
            {kind ? (
              <motion.div variants={{ up: { y: -8 } }}><Device kind={kind} /></motion.div>
            ) : (
              <motion.pre variants={{ up: { y: -8 } }}><b>$</b> hopdrop send beach.jpg{"\n"}<i># shows a code to scan</i></motion.pre>
            )}
          </div>
          <h3>{name}</h3>
          {needs && <p className="needs">{needs}</p>}
          <p>{status}</p>
          <span className={`state ${state.startsWith("Works") ? "good" : ""}`}>{state}</span>
        </motion.li>
      ))}
    </ul>
  </section>
);

export function Source() {
  const section = useRef(null);
  // The dot opens up into the last section.
  useEffect(() => {
    const media = gsap.matchMedia();
    media.add("(prefers-reduced-motion: no-preference)", () => {
      gsap
        .timeline({ scrollTrigger: { trigger: section.current, start: "top 82%", end: "top 25%", scrub: 0.3 } })
        .fromTo(
          section.current,
          { clipPath: "circle(26px at 50% 60px)" },
          { clipPath: "circle(1500px at 50% 1534px)", ease: "power3.in", duration: 2 },
        )
        .to(section.current, { clipPath: "circle(2400px at 50% 1600px)", ease: "none", duration: 0.7 });
    });
    return () => media.revert();
  }, []);
  return (
    <div className="source-place">
      <section className="source" ref={section}>
        <h2>Take it apart.</h2>
        <div>
          <p>
            All of Hopdrop is on GitHub under the MIT license: the Rust core, the apps and this page. Read it, build it,
            change it, or tell us what broke. For now the code is on the branch <code>v0.1</code>.
          </p>
          <p className="source-links">
            <a className="button dark" href={REPO}>
              Open the repository
            </a>
            <a href={`${REPO}/issues`}>Report a problem</a>
          </p>
        </div>
      </section>
    </div>
  );
}
