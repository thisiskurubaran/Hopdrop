import { useEffect, useRef, useState } from "react";
import { gsap } from "./hop.js";
import { ease, noise, space, whileSeen } from "./space.js";

// [when, version, features, security]
const PLANS = [
  ["January 2027", "0.1", ["Release on Google Play and the App Store"], []],
  ["January to March 2027", "0.2", [
    "Find nearby devices on iPhone and iPad (needs Apple’s permission)",
    "Mac download that opens without a warning",
    "Look at photos and files before accepting",
  ], [
    "Keep the device’s secret key in the system’s protected storage",
    "Compare a short code on both screens to be sure it’s the right device",
    "Block a device",
  ]],
  ["April to June 2027", "0.3", [
    "Tested Windows app with an installer",
    "Several transfers at once",
    "Send again to the same device with one tap",
    "Home screen widget and Quick Settings tile",
  ], [
    "Lock the app with a fingerprint, face or PIN",
    "Web links that close after a set time or number of downloads",
    "Automatic checks for known security holes in the parts Hopdrop uses",
  ]],
  ["July to September 2027", "0.4", [
    "Receive on a phone while Hopdrop is closed",
    "Continue browser uploads that were cut off",
    "Choose a folder for each device or file type",
  ], ["Check browser uploads for damage, as transfers between apps already are"]],
  ["October to December 2027", "1.0", [
    "Translations checked by native speakers",
    "Shared clipboard between your own devices",
  ], ["Security review by an outside expert, with the results published"]],
  ["No date yet", null, ["Keep a folder in sync between your own devices", "Send to a group of devices you saved"], []],
];

const Plans = ({ title, list }) => list.length > 0 && (
  <div>
    <h4>{title}</h4>
    <ul>{list.map((plan) => <li key={plan}>{plan}</li>)}</ul>
  </div>
);

/** A word as points, about 2.6 high and centered. */
function letters(word) {
  const pen = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const font = '500 200px "Hanken Grotesk Variable", system-ui, sans-serif';
  pen.font = font;
  const width = Math.ceil(pen.measureText(word).width) + 20;
  [pen.canvas.width, pen.canvas.height] = [width, 220];
  pen.font = font;
  pen.fillText(word, 10, 180);
  const { data } = pen.getImageData(0, 0, width, 220);
  const list = [];
  for (let y = 4; y < 220; y += 6) for (let x = 4; x < width; x += 6) if (data[(y * width + x) * 4 + 3] > 120) list.push([(x - width / 2) / 56, (180 - y) / 56]);
  return list;
}

const APART = 15;

/** The versions stand along a road of points, and scrolling walks down it. */
function journey(node, stage, tell) {
  const world = space(node);
  const { view } = world;
  const signs = PLANS.map(([, version]) => letters(version ?? "?"));
  const now = { at: 0, goal: 0, step: 0, clock: 0, wave: 9, look: 0, aim: 0, fall: 0 };

  const draw = (step) => {
    now.clock += step;
    now.wave += step;
    now.at += (now.goal - now.at) * Math.min(1, step * 9);
    now.look += (now.aim - now.look) * Math.min(1, step * 3);
    const { at } = now;
    const here = Math.round(at);
    if (here !== now.step) tell((now.step = here));
    const between = Math.abs(at - Math.floor(at));
    const hop = Math.sin(between * Math.PI);
    if (hop > 0.4) now.fall = 1;
    else if (now.fall && hop < 0.06) [now.fall, now.wave] = [0, 0];
    view.yaw = 0.24 + Math.sin(now.clock * 0.35) * 0.06 + now.look * 0.3;
    view.pitch = 0.24;
    world.start();

    // The ground, which passes underneath, and a ring that spreads where the drop lands.
    const slide = (at * APART) % 0.9;
    for (let z = -30; z < 7; z += 0.9)
      for (let x = -13; x <= 13; x += 0.9) {
        const off = Math.hypot(x, z + slide - 2.1) - now.wave * 7;
        const lift = Math.exp(-off * off * 0.9) * 0.5 * Math.max(0, 1 - now.wave / 1.6);
        world.put(x, lift - 1.1, z + slide, lift > 0.1 ? 3 : Math.abs(x) < 0.5 ? 1 : 4, 0.018 + lift * 0.03);
      }
    signs.forEach((points, i) => {
      const z = (at - i) * APART;
      if (z > 9 || z < -APART * 1.6) return;
      // Farther signs wait to the side. A sign that was passed breaks into its points.
      const away = Math.max(0, -z / APART);
      const broken = ease((z - 0.4) / 7);
      const color = away > 0.5 ? 4 : 2;
      points.forEach(([x, y], k) => {
        if (away > 0.7 && k % 2) return;
        const loose = (n) => (noise(k + n) - 0.5) * broken * 13;
        for (const deep of away > 0.3 ? [0] : [-0.3, -0.15, 0])
          world.put(x + away * 3.4 + loose(0), y - 0.75 + loose(400) + broken * 1.5, z + deep + loose(800), deep ? 1 : color, 0.034 * (1 - broken * 0.72));
      });
      // Where it stands.
      for (let k = 0; k < 40; k++) world.put(away * 3.4 + 2.3 * Math.cos((k / 40) * 6.283), -1.08, z + 2.3 * Math.sin((k / 40) * 6.283), away > 0.5 ? 4 : 1, 0.03);
    });
    // The drop, a small ball.
    for (let k = 0; k < 220; k++) {
      const h = 1 - (2 * (k + 0.5)) / 220;
      const r = Math.sqrt(1 - h * h) * 0.26;
      const turn = k * 2.4 + now.clock * 0.8;
      world.put(r * Math.cos(turn), h * 0.26 - 0.82 + hop * 2.3, 2.1 + r * Math.sin(turn), 3, 0.022);
    }
    world.draw();
  };
  const fit = () => {
    world.fit();
    const narrow = view.width < 900;
    [view.x, view.y] = narrow ? [view.width * 0.5, view.height * 0.24] : [view.width * 0.25, view.height * 0.5];
    view.unit = narrow ? Math.min(view.width / 7.6, view.height / 15) : Math.min(view.width / 11.5, view.height / 6.4);
    draw(0);
  };
  const size = new ResizeObserver(fit);
  size.observe(node);
  const move = (event) => (now.aim = event.clientX / innerWidth - 0.5);
  stage.addEventListener("pointermove", move);
  const stop = whileSeen(node, draw);
  return {
    go: (to) => (now.goal = to),
    end() {
      size.disconnect();
      stop();
      stage.removeEventListener("pointermove", move);
    },
  };
}

export default function Roadmap() {
  const root = useRef(null);
  const canvas = useRef(null);
  const trip = useRef(null);
  const [staged, setStaged] = useState(false);
  const [step, setStep] = useState(0);
  const last = PLANS.length - 1;

  useEffect(() => {
    const media = gsap.matchMedia();
    // Otherwise it stays a plain list.
    media.add("(prefers-reduced-motion: no-preference) and (min-height: 680px) and (min-width: 1100px), (prefers-reduced-motion: no-preference) and (min-height: 700px) and (max-width: 899px)", () => {
      setStaged(true);
      root.current.classList.add("travels");
      const way = journey(canvas.current, root.current, setStep);
      const line = root.current.querySelector(".stops i");
      const follow = ({ progress }) => {
        const far = progress * last;
        const i = Math.min(last - 1, Math.floor(far));
        // Stays at each version for a while.
        const to = i + ease((far - i - 0.24) / 0.52);
        way.go(to);
        line.style.transform = `scaleX(${to / last})`;
      };
      trip.current = gsap.timeline({
        scrollTrigger: { trigger: root.current, start: "top top", end: "bottom bottom", onUpdate: follow, onRefresh: follow },
      }).scrollTrigger;
      return () => {
        way.end();
        trip.current = null;
        setStaged(false);
        root.current?.classList.remove("travels");
      };
    });
    return () => media.revert();
  }, []);

  return (
    <section className="roadmap" id="roadmap">
      <div className="roadmap-head">
        <h2>What comes next</h2>
        <p>The plan for 2027, with new features and more security. Plans can change, and so can the dates.</p>
      </div>
      <div className="road" ref={root}>
        <div className="road-stage">
          <canvas ref={canvas} aria-hidden="true" />
          <ol>
            {PLANS.map(([when, version, features, security], i) => (
              <li className={`plan${step === i ? " now" : ""}`} key={when}>
                <div className="plan-when">
                  <h3><span>{version ? "Version " : ""}</span>{version ?? "Exploring"}</h3>
                  <p>{when}</p>
                </div>
                <div className={`plan-lists${security.length ? "" : " one"}`}>
                  <Plans title="Features" list={features} />
                  <Plans title="Security" list={security} />
                </div>
              </li>
            ))}
          </ol>
          <nav className="stops" aria-label="Versions" hidden={!staged}>
            <i aria-hidden="true" />
            {PLANS.map(([when, version], i) => (
              <button
                type="button" key={when} aria-current={step === i ? "step" : undefined} className={i <= step ? "past" : undefined}
                onClick={() => {
                  const { start, end } = trip.current;
                  scrollTo({ top: start + ((end - start) * i) / last, behavior: "smooth" });
                }}
              >
                {version ?? "Exploring"}<small>{when}</small>
              </button>
            ))}
          </nav>
        </div>
      </div>
    </section>
  );
}
