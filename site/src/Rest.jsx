import { useEffect, useRef, useState } from "react";
import { motion, useReducedMotion } from "motion/react";
import { gsap, ScrollTrigger } from "./hop.js";
import { REPO } from "./parts.js";

const page = (path) => import.meta.env.BASE_URL + path;

const THINGS = [
  ["Files", "One or many, from the app or from another app’s share menu."],
  ["Folders", "With what’s in them. From a phone, up to 800 files."],
  ["Photos and videos", "On a phone, they arrive in Photos or the gallery."],
  ["Text", "A link, an address, a note. Sent along with files, it becomes a file too."],
  ["The clipboard", "Copy something, tap Paste in Hopdrop, send."],
  ["Installed apps", "Android only."],
];

export function Things() {
  const [active, setActive] = useState(0);
  const [y, setY] = useState(0);
  const list = useRef(null);
  const calm = useReducedMotion();

  // The dot hops to the row that is hovered, or that is in the middle of the screen.
  useEffect(() => {
    const context = gsap.context(() => {
      [...list.current.children].forEach((row, i) =>
        ScrollTrigger.create({ trigger: row, start: "top 55%", end: "bottom 55%", onToggle: (t) => t.isActive && setActive(i) }),
      );
    });
    return () => context.revert();
  }, []);
  useEffect(() => {
    const place = () => {
      const name = list.current.children[active].querySelector("h3");
      setY(name.offsetTop + name.offsetHeight / 2);
    };
    place();
    addEventListener("resize", place);
    return () => removeEventListener("resize", place);
  }, [active]);

  return (
    <section className="things">
      <h2>What you can send</h2>
      <div className="things-list">
        <ul ref={list}>
          {THINGS.map(([name, note], i) => (
            <li key={name} onPointerEnter={(e) => e.pointerType === "mouse" && setActive(i)}>
              <h3>{name}</h3>
              <p>{note}</p>
            </li>
          ))}
        </ul>
        <motion.div
          className="things-dot needs-js"
          aria-hidden="true"
          initial={false}
          animate={{ y, x: calm ? 0 : [0, -22, 0] }}
          transition={calm ? { duration: 0 } : { duration: 0.35, ease: "easeInOut" }}
        />
      </div>
      <div className="ways">
        <h3>And if they’re far away, or don’t have Hopdrop?</h3>
        <p>
          <strong>Show a code.</strong> The other device scans it with Hopdrop. This also works between two different
          networks, and pairs the devices for next time.
        </p>
        <p>
          <strong>Open a web link.</strong> Any browser on the same network can download from it, or send files to you. Add
          a PIN, approve each visitor, or turn on encryption.
        </p>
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
  ["Android", "Android 7 or later", "Builds and installs. The newest screens still need a try on real phones."],
  ["iPhone and iPad", "iOS 18 or later", "Runs, though most testing was in the simulator. Finding nearby devices needs a permission from Apple; until then, use codes. Keep the app open while it sends."],
  ["Mac", "Apple silicon, macOS 15 or later", "Works, and keeps receiving from the menu bar. Not notarized, so other Macs warn before opening it."],
  ["Windows", "", "In development. It compiles, but nobody has run it yet."],
  ["Command line", "Mac, Linux, Windows", "Works on the Mac. On Linux and Windows it passes the automatic tests, but nobody has used it there yet."],
];

export const Where = () => (
  <section className="where">
    <h2>Where it runs today</h2>
    <p className="lead">This is an early version. For now you build it from the source yourself, so here is how far along each one is.</p>
    <dl>
      {PLATFORMS.map(([name, needs, status]) => (
        <div key={name}>
          <dt>
            {name}
            {needs && <span>{needs}</span>}
          </dt>
          <dd>{status}</dd>
        </div>
      ))}
    </dl>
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
