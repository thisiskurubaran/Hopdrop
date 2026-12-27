import { useEffect, useRef, useState } from "react";
import { CALM } from "./hop.js";
import { ease, noise, space, whileSeen } from "./space.js";
import { logo } from "./Source.jsx";

const PARTS = [
  ["The app", "What you see and tap. Each one is made with its system’s own tools: Compose on Android, SwiftUI on Apple devices, WinUI on Windows."],
  ["The bridge", "Carries short messages between the app and the core: send this, accept that. The files themselves don’t pass through it."],
  ["The core", "One Rust library in every app. It finds devices, asks first, reads and writes the files, continues after a break and checks each file."],
  ["iroh", "Finds a way to the other device, and encrypts everything before it leaves yours."],
  ["The other device", "The same parts, the other way round. Only here can the files be read again."],
];

const WAYS = [
  ["direct", "Direct", "When there’s a direct way, files take it: over your Wi-Fi, or across the internet between two networks."],
  ["relay", "Through a relay", "If no direct way works, encrypted data passes through a relay server. The relay can’t open it."],
  ["link", "Web link", "No app on the other side? The core opens a small web page on your network. This way skips iroh, and is only encrypted if you turn on “Encrypt”."],
];

const LEFT = [-4.9, -3.8, -2.7, -1.6];
const STOPS = { direct: [...LEFT, 1.6, 2.7, 3.8, 4.9], relay: [...LEFT, 1.6, 2.7, 3.8, 4.9], link: [...LEFT.slice(0, 3), 2.7] };
const PAUSE = 0.35;

/** Each part as points on a plane, from -0.5 to 0.5: [across, up, color]. */
function shapes() {
  const frame = (wide, high, step = 0.055) => {
    const list = [];
    for (let t = -0.5; t <= 0.5; t += step) list.push([t * wide, high / 2, 1], [t * wide, -high / 2, 1], [wide / 2, t * high, 1], [-wide / 2, t * high, 1]);
    return list;
  };
  const app = frame(0.56, 1);
  for (const [y, wide] of [[0.26, 0.3], [0.12, 0.2], [-0.02, 0.3], [-0.16, 0.14]]) for (let x = 0; x <= wide; x += 0.045) app.push([x - 0.16, y, 2]);
  const bridge = frame(0.9, 0.9, 0.07);
  for (const side of [-1, 1])
    for (let t = -1; t <= 1; t += 0.09) {
      const bend = Math.abs(t) > 0.82 ? 0.08 : Math.abs(t) < 0.12 ? -0.07 : 0;
      bridge.push([side * (0.2 - bend), t * 0.27, 2]);
    }
  const core = [];
  for (let y = 180; y <= 850; y += 27) for (let x = 270; x <= 750; x += 27) {
    const color = logo(x, y);
    if (color) core.push([(x - 510) / 640, (512 - y) / 640, color]);
  }
  const iroh = [];
  for (const [r, count, color] of [[0.5, 60, 1], [0.36, 44, 1], [0.22, 28, 2]])
    for (let i = 0; i < count; i++) iroh.push([r * Math.cos((i / count) * 6.283), r * Math.sin((i / count) * 6.283), color]);
  const browser = frame(1.3, 0.94);
  for (let x = -0.62; x <= 0.62; x += 0.055) browser.push([x, 0.3, 1]);
  for (const [y, wide] of [[0.12, 0.7], [-0.02, 0.5], [-0.16, 0.6]]) for (let x = 0; x <= wide; x += 0.055) browser.push([x - 0.5, y, 2]);
  return { app, bridge, core, iroh, browser };
}

const FILE = [];
for (let x = -2; x <= 2; x++) for (let y = -2; y <= 2; y++) for (let z = -2; z <= 2; z++) if (x * x + y * y + z * z < 7) FILE.push([x, y, z]);

/** How Hopdrop is built, as a row of planes that a file crosses. */
export default function Inside() {
  const canvas = useRef(null);
  const scene = useRef(null);
  const [way, setWay] = useState("direct");
  const [part, setPart] = useState(-1);
  const [moving, setMoving] = useState(true);

  useEffect(() => {
    const node = canvas.current;
    const calm = matchMedia(CALM).matches;
    const world = space(node);
    const { view } = world;
    // From far away, so that both ends are about the same size.
    view.far = 34;
    const SHAPES = shapes();
    const now = { time: 0, clock: 0, way: "direct", run: !calm, part: -1, lit: new Array(8).fill(0) };
    let tall = false;
    // On a narrow screen the row stands upright.
    const put = (x, y, z, color, size) => (tall ? world.put(y, -x, z, color, size) : world.put(x, y, z, color, size));

    const planes = (id) => {
      const row = ["app", "bridge", "core", "iroh"].map((name, i) => [name, LEFT[i]]);
      return id === "link" ? [...row, ["browser", 2.7]] : [...row, ...row.map(([name, x]) => [name, -x]).reverse()];
    };
    const height = (x) => {
      const [from, to, top] = { direct: [-1.6, 1.6, 0.55], relay: [-1.6, 1.6, 1.75], link: [-2.7, 2.7, 1.5] }[now.way];
      const t = (x - from) / (to - from);
      return t < 0 || t > 1 ? 0 : 4 * t * (1 - t) * top;
    };
    /** Where it is: the place in the row, and the stop it left last. */
    const place = () => {
      const stops = STOPS[now.way];
      let left = now.time;
      for (let i = 0; i < stops.length - 1; i++) {
        const long = stops[i + 1] - stops[i];
        const take = long > 2 ? 2.4 : 0.75;
        if (left < PAUSE) return [stops[i], i];
        left -= PAUSE;
        if (left < take) return [stops[i] + long * ease(left / take), i + left / take];
        left -= take;
      }
      if (left > 1.4) now.time = 0;
      return [stops.at(-1), stops.length - 1];
    };

    const draw = (step) => {
      if (now.run) {
        now.time += step;
        now.clock += step;
      }
      const [x, at] = calm ? [now.way === "link" ? 0 : -0.5, 3.4] : place();
      const lone = now.way === "link";
      const last = STOPS[now.way].length - 1;
      const next = lone ? (at < 1 ? 0 : at < 2 ? 1 : at < 3 ? 2 : 4) : Math.min(4, Math.floor(at));
      if (!calm && next !== now.part) setPart((now.part = next));

      view.yaw = tall ? 0.5 + Math.sin(now.clock * 0.3) * 0.08 : 0.6 + Math.sin(now.clock * 0.3) * 0.06;
      view.pitch = tall ? 0.52 : 0.2;
      world.start();
      planes(now.way).forEach(([name, px], i) => {
        const near = Math.max(0, 1 - Math.abs(x - px) / 0.5);
        now.lit[i] = Math.max(near, now.lit[i] - step * 0.9);
        const skipped = lone && name === "iroh";
        const grow = 1.7 * (1 + now.lit[i] * 0.07);
        for (const [across, up, color] of SHAPES[name])
          put(px, up * grow, across * grow, skipped ? 0 : color, skipped ? 0.014 : 0.02 + now.lit[i] * 0.012);
      });
      // The way itself.
      const [from, to] = [STOPS[now.way][0], STOPS[now.way][last]];
      for (let p = from; p <= to; p += 0.11) put(p, height(p), 0, p < x ? 1 : 4, 0.016);
      if (now.way === "relay")
        for (const [r, count] of [[0.42, 34], [0.28, 24]])
          for (let i = 0; i < count; i++) {
            const turn = (i / count) * 6.283 + now.clock * 0.3;
            put(r * Math.cos(turn), 1.75, r * Math.sin(turn), 1, 0.018);
          }
      // A short message up to the core, the file from there, and scrambled while it is encrypted.
      const file = x > LEFT[2] - 0.05 && (lone || x < 2.75);
      const secret = !lone && x > LEFT[3] && x < 1.6 ? Math.min(1, (x - LEFT[3]) * 4, (1.6 - x) * 4) : 0;
      if (!file) put(x, height(x), 0, 3, 0.085);
      else
        FILE.forEach(([a, b, c], i) => {
          const loose = (k) => (noise(i + k + Math.floor(now.clock * 9) * 0.37) - 0.5) * 0.34 * secret;
          put(x + a * 0.085 + loose(0), height(x) + b * 0.085 + loose(90), c * 0.085 + loose(180), secret > 0.5 ? 2 : 3, 0.032);
        });
      world.draw();
    };
    const fit = () => {
      world.fit();
      tall = view.width < 700;
      [view.x, view.y] = [view.width / 2, view.height * (tall ? 0.5 : 0.57)];
      view.unit = tall ? Math.min(view.width / 3.9, view.height / 10.6) : Math.min(view.width / 10.2, view.height / 4.1);
      draw(0);
    };
    scene.current = {
      way(id) {
        Object.assign(now, { way: id, time: 0 });
        now.lit.fill(0);
        draw(0);
      },
      run: (on) => (now.run = on),
    };
    const size = new ResizeObserver(fit);
    size.observe(node);
    const stop = calm ? undefined : whileSeen(node, draw);
    return () => {
      size.disconnect();
      stop?.();
    };
  }, []);

  return (
    <section className="inside" id="architecture">
      <div className="inside-head">
        <h2>Inside Hopdrop</h2>
        <p>Follow a file through every part. It turns white where it is encrypted, and amber where it can be read.</p>
      </div>
      <div className="inside-pick needs-js">
        <div className="ways" role="group" aria-label="The way a file takes">
          {WAYS.map(([id, label]) => (
            <button
              type="button" key={id} aria-pressed={way === id}
              onClick={() => {
                setWay(id);
                scene.current.way(id);
              }}
            >
              {label}
            </button>
          ))}
        </div>
        <button
          type="button" className="pause"
          onClick={() => {
            scene.current.run(!moving);
            setMoving(!moving);
          }}
        >
          {moving ? "Pause" : "Play"}<span className="sr"> the animation</span>
        </button>
      </div>
      <p className="inside-way" aria-live="polite">{WAYS.find(([id]) => id === way)[2]}</p>
      <canvas ref={canvas} aria-hidden="true" />
      <ol>
        {PARTS.map(([name, text], i) => (
          <li key={name} className={part === i ? "here" : undefined}>
            <h3>{way === "link" && i === 4 ? "Any browser" : name}</h3>
            <p>{way === "link" && i === 4 ? "Phone, tablet or computer. Nothing to install." : text}</p>
          </li>
        ))}
      </ol>
    </section>
  );
}
