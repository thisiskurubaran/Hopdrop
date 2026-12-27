import { useEffect, useRef, useState } from "react";
import { CALM } from "./hop.js";
import { Glyph, points } from "./glyphs.jsx";
import { ease, noise, space, whileSeen } from "./space.js";
import { STORE_DATE, stores } from "./parts.js";

const FILES = [["photo", "Photo"], ["video", "Video"], ["folder", "Folder"], ["text", "Text"]];
const FLIGHT = 2.1; // seconds
const SPREAD = 0.45; // how much of the flight passes between the first and the last point

/** Points along a rounded rectangle, w wide and h high, around the middle. */
function outline(w, h, r, step) {
  const list = [];
  const line = (x1, y1, x2, y2) => {
    const n = Math.max(1, Math.round(Math.hypot(x2 - x1, y2 - y1) / step));
    for (let i = 0; i < n; i++) list.push([x1 + ((x2 - x1) * i) / n, y1 + ((y2 - y1) * i) / n]);
  };
  const [a, b] = [w / 2, h / 2];
  const bend = (x, y, from) => {
    const n = Math.max(2, Math.round((r * Math.PI) / 2 / step));
    for (let i = 0; i < n; i++) {
      const angle = from + ((Math.PI / 2) * i) / n;
      list.push([x + r * Math.cos(angle), y + r * Math.sin(angle)]);
    }
  };
  line(a, -b + r, a, b - r);
  bend(a - r, b - r, 0);
  line(a - r, b, -a + r, b);
  bend(-a + r, b - r, Math.PI / 2);
  line(-a, b - r, -a, -b + r);
  bend(-a + r, -b + r, Math.PI);
  line(-a + r, -b, a - r, -b);
  bend(a - r, -b + r, Math.PI * 1.5);
  return list;
}

/** Turns points of a flat picture into places in the scene. */
const place = ({ x, y = 0, z = 0, yaw = 0, lean = 0 }) => {
  const [s, c, sl, cl] = [Math.sin(yaw), Math.cos(yaw), Math.sin(lean), Math.cos(lean)];
  return (px, py, pz = 0) => {
    const [ly, lz] = [py * cl - pz * sl, py * sl + pz * cl];
    return [x + px * c + lz * s, y + ly, z + lz * c - px * s];
  };
};

function build(narrow) {
  const phoneAt = narrow ? { x: -1.75, z: 0.75, yaw: 0.42 } : { x: -3.05, z: 0.5, yaw: 0.5 };
  const laptopAt = narrow ? { x: 1.15, z: -0.35, yaw: -0.32 } : { x: 2.35, z: 0, yaw: -0.36 };
  const [wide, deep] = narrow ? [3, 1.9] : [3.9, 2.45];
  const still = [];
  const phone = place({ ...phoneAt, y: 1.42 });
  for (const depth of [0.07, -0.07])
    for (const [x, y] of outline(1.3, 2.6, 0.24, 0.062)) still.push([...phone(x, y, depth), depth > 0 ? 2 : 1, 0.016]);
  for (let x = -2; x <= 2; x++) still.push([...phone(x * 0.05, 1.12, 0.07), 1, 0.016]);

  const base = place(laptopAt);
  for (const [x, y] of outline(wide, deep, 0.16, 0.068)) still.push([...base(x, 0.06, y), 2, 0.016]);
  for (let row = 0; row < 5; row++)
    for (let x = -wide / 2 + 0.35; x <= wide / 2 - 0.34; x += 0.155) still.push([...base(x, 0.06, -deep / 2 + 0.38 + row * 0.19), 1, 0.017]);
  for (const [x, y] of outline(wide * 0.28, deep * 0.27, 0.08, 0.085)) still.push([...base(x, 0.06, y + deep * 0.29), 4, 0.016]);
  const hinge = base(0, 0.08, -deep / 2);
  const lid = place({ x: hinge[0], y: hinge[1], z: hinge[2], yaw: laptopAt.yaw, lean: -0.24 });
  for (const [x, y] of outline(wide, deep, 0.16, 0.062)) still.push([...lid(x, y + deep / 2), 2, 0.016]);

  const size = narrow ? 0.72 : 0.94;
  return {
    still,
    onPhone: (x, y) => phone(x * 0.49, y * 0.49, 0.09),
    onLaptop: (x, y) => lid(x * size, y * size + deep / 2, 0.03),
    phoneAt,
    laptopAt,
  };
}

export default function Hero() {
  const [state, setState] = useState(["ready", null]); // "ready", "sending" or "arrived", and which
  const [touched, setTouched] = useState(false);
  const [moving, setMoving] = useState(true);
  const section = useRef(null);
  const canvas = useRef(null);
  const scene = useRef(null);

  useEffect(() => {
    const calm = matchMedia(CALM).matches;
    const world = space(canvas.current);
    const { view } = world;
    const shapes = Object.fromEntries(FILES.map(([id]) => [id, points(id)]));
    const now = { time: 0, next: 1.6, turn: 0, run: !calm, auto: true, shown: "photo", ready: 1, kept: null, flight: null, waves: [], aim: [0, 0], look: [0, 0] };
    let set = build(false);

    const floor = (x, z) => {
      let lift = 0;
      for (const wave of now.waves) {
        const age = now.time - wave.start;
        const off = Math.hypot(x - wave.x, z - wave.z) - age * 4.6;
        lift += Math.exp(-off * off * 2.2) * 0.42 * Math.max(0, 1 - age / 2.4);
      }
      return lift;
    };

    const land = () => {
      const { id } = now.flight;
      now.kept = id;
      now.flight = null;
      now.waves.push({ x: set.laptopAt.x, z: set.laptopAt.z, start: now.time });
      setState(["arrived", id]);
    };

    const draw = (step) => {
      if (now.run) now.time += step;
      now.waves = now.waves.filter((wave) => now.time - wave.start < 2.4);
      now.look[0] += (now.aim[0] - now.look[0]) * Math.min(1, step * 3);
      now.look[1] += (now.aim[1] - now.look[1]) * Math.min(1, step * 3);
      view.yaw = now.look[0] * 0.3 + Math.sin(now.time * 0.25) * 0.05;
      view.pitch = 0.2 + now.look[1] * 0.1;
      world.start();

      for (let z = -9; z <= 3.6; z += 0.45)
        for (let x = -11.25; x <= 11.25; x += 0.45) {
          const lift = floor(x, z);
          world.put(x, lift, z, lift > 0.2 ? 3 : lift > 0.05 ? 1 : z < -4 ? 0 : 4, 0.013 + lift * 0.07);
        }
      for (const [x, y, z, color, size] of set.still) world.put(x, y, z, color, size);

      if (now.flight) {
        const age = (now.time - now.flight.start) / FLIGHT;
        shapes[now.flight.id].forEach(([x, y, color], i) => {
          const luck = noise(i);
          const t = ease((age - luck * SPREAD) / (1 - SPREAD));
          const [a, b] = [set.onPhone(x, y), set.onLaptop(x, y)];
          const loose = Math.sin(Math.PI * t);
          world.put(
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t + loose * (1.15 + noise(i + 500) * 0.75),
            a[2] + (b[2] - a[2]) * t + loose * (noise(i + 900) - 0.5) * 1.7,
            color, 0.016 + 0.014 * t + loose * 0.006,
          );
        });
        if (age >= 1) land();
      } else {
        now.ready = Math.min(1, now.ready + step * 1.6);
        shapes[now.shown].forEach(([x, y, color], i) => noise(i) <= now.ready && world.put(...set.onPhone(x, y), color, 0.016));
      }
      if (now.kept) {
        const gone = now.flight ? ease(((now.time - now.flight.start) / FLIGHT) * 2) : 0;
        shapes[now.kept].forEach(([x, y, color], i) => {
          if (noise(i + 70) < gone) return;
          const [px, py, pz] = set.onLaptop(x, y);
          world.put(px, py, pz, color, 0.03);
        });
      }
      world.draw();

      if (now.auto && now.run && !now.flight && now.time > now.next) {
        const [id] = FILES[now.turn++ % FILES.length];
        send(id);
      }
    };

    const send = (id) => {
      if (now.flight) land();
      now.next = now.time + 5.4;
      now.shown = id;
      now.ready = 0;
      if (calm) {
        now.kept = id;
        now.ready = 1;
        setState(["arrived", id]);
        return draw(0);
      }
      now.flight = { id, start: now.time };
      now.waves.push({ x: set.phoneAt.x, z: set.phoneAt.z, start: now.time });
      setState(["sending", id]);
    };

    const fit = () => {
      world.fit();
      const narrow = view.width < 720;
      set = build(narrow);
      view.x = view.width / 2;
      view.unit = narrow ? view.width / 6 : Math.min(view.width / 11.6, view.height / 6.9);
      view.y = view.height * (narrow ? 0.78 : 0.82);
      if (calm) draw(0);
    };
    const size = new ResizeObserver(fit);
    size.observe(canvas.current);

    const aim = (event) => {
      if (event.pointerType === "mouse") now.aim = [event.clientX / innerWidth - 0.5, event.clientY / innerHeight - 0.5];
    };
    let stop;
    if (!calm) {
      section.current.addEventListener("pointermove", aim);
      stop = whileSeen(canvas.current, draw);
    }
    scene.current = {
      send: (id) => {
        now.auto = false;
        now.run = true;
        send(id);
      },
      run: (on) => {
        now.run = on;
        if (on) now.auto = true;
      },
    };
    const element = section.current;
    return () => {
      size.disconnect();
      stop?.();
      element.removeEventListener("pointermove", aim);
    };
  }, []);

  const [step, id] = state;
  const name = FILES.find(([key]) => key === id)?.[1];
  const words = { ready: "Pick something to send", sending: `${name} on its way`, arrived: `${name} arrived` }[step];

  return (
    <section className="hero" ref={section}>
      <canvas ref={canvas} aria-hidden="true" />
      <div className="hero-words">
        <h1>Send it to the device next to you</h1>
        <div>
          <p>
            Files, folders, photos and text, straight from one phone, tablet or computer to another. Free, open source,
            and no account.
          </p>
          <div className="hero-act">
            <div dangerouslySetInnerHTML={{ __html: stores() }} />
            <p>Planned for {STORE_DATE}. <a href={`${import.meta.env.BASE_URL}downloads/`}>All downloads</a> <a href={`${import.meta.env.BASE_URL}test/`}>Join the test</a></p>
          </div>
        </div>
      </div>
      <div className="deck needs-js">
        <p role="status" aria-live={touched ? "polite" : "off"} className={step}>{words}</p>
        <div className="picks">
          {FILES.map(([key, label]) => (
            <button
              type="button" key={key} className={id === key ? "on" : undefined}
              onClick={() => {
                setTouched(true);
                setMoving(true);
                scene.current.send(key);
              }}
            >
              <Glyph name={key} />
              <span className="sr">Send: </span>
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
    </section>
  );
}
