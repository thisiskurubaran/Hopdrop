import { useEffect, useRef, useState } from "react";
import { motion, useMotionValue } from "motion/react";
import { arch, asPath, CALM, gsap } from "./hop.js";
import { Device } from "./Devices.jsx";
import { REPO } from "./parts.js";

const KINDS = ["phone", "laptop", "tablet", "desktop"];
const AUTOMATIC_HOPS = 3;

export default function Hero() {
  const [at, setAt] = useState(0);
  const [over, setOver] = useState(-1);
  const [missed, setMissed] = useState(false);
  const [touched, setTouched] = useState(false);
  const stage = useRef(null);
  const trail = useRef(null);
  const place = useRef(0);
  const flight = useRef(null);
  const quiet = useRef(false);
  // GSAP and dragging move the dot through the same two values.
  const x = useMotionValue(0);
  const y = useMotionValue(0);

  const buttons = () => [...stage.current.querySelectorAll("button")];
  /** Where the dot rests on a device, seen from its first place on the phone. */
  const rest = (i) => {
    const [from, to] = [buttons()[0], buttons()[i]].map((b) => b.getBoundingClientRect());
    return { x: to.left + to.width / 2 - from.left - from.width / 2, y: to.top - from.top };
  };

  const hop = (i) => {
    flight.current?.kill();
    const from = { x: x.get(), y: y.get() };
    const to = rest(i);
    const landed = () => {
      place.current = i;
      setAt(i);
    };
    if (matchMedia(CALM).matches) {
      x.set(to.x);
      y.set(to.y);
      return landed();
    }
    const curve = arch(from, to, Math.max(46, Math.min(150, Math.abs(to.x - from.x) * 0.32)));
    const dot = { ...from };
    const phone = buttons()[0].getBoundingClientRect();
    const box = stage.current.getBoundingClientRect();
    const radius = stage.current.querySelector(".dot").offsetWidth / 2;
    const shift = { x: phone.left - box.left + phone.width / 2, y: phone.top - box.top - radius };
    trail.current.setAttribute("d", asPath(curve.map((p) => ({ x: p.x + shift.x, y: p.y + shift.y }))));
    const device = buttons()[i].querySelector("svg");
    flight.current = gsap
      .timeline()
      .set(trail.current, { strokeDashoffset: 1000 })
      .to(dot, {
        motionPath: { path: curve, type: "cubic" },
        duration: 0.85,
        ease: "sine.inOut",
        onUpdate: () => {
          x.set(dot.x);
          y.set(dot.y);
        },
      })
      .to(trail.current, { strokeDashoffset: 0, duration: 0.85, ease: "sine.inOut" }, "<")
      .call(landed)
      .to(device, { scaleY: 0.93, scaleX: 1.03, duration: 0.09, transformOrigin: "50% 100%" })
      .to(dot, { y: to.y + device.clientHeight * 0.07, duration: 0.09, onUpdate: () => y.set(dot.y) }, "<")
      .to(device, { scaleY: 1, scaleX: 1, duration: 0.7, ease: "elastic.out(1, 0.4)" })
      .to(dot, { y: to.y, duration: 0.7, ease: "elastic.out(1, 0.4)", onUpdate: () => y.set(dot.y) }, "<")
      .to(trail.current, { strokeDashoffset: -1000, duration: 0.6, ease: "sine.inOut" }, "<");
  };

  const send = (i) => {
    quiet.current = true;
    setTouched(true);
    setMissed(false);
    hop(i);
  };

  // A few hops to show the idea, then it waits for the visitor.
  useEffect(() => {
    if (matchMedia(CALM).matches) return;
    let left = AUTOMATIC_HOPS;
    const timer = setInterval(() => {
      if (quiet.current || left-- === 0) return clearInterval(timer);
      const shown = buttons().flatMap((b, i) => (b.offsetParent ? [i] : []));
      hop(shown[(shown.indexOf(place.current) + 1) % shown.length]);
    }, 2400);
    return () => {
      clearInterval(timer);
      flight.current?.kill();
    };
  }, []);

  useEffect(() => {
    const settle = () => {
      flight.current?.progress(1);
      if (!buttons()[place.current].offsetParent) {
        place.current = 0;
        setAt(0);
      }
      const to = rest(place.current);
      x.set(to.x);
      y.set(to.y);
    };
    addEventListener("resize", settle);
    return () => removeEventListener("resize", settle);
  }, []);

  /** The device under the dot, with some room around it. */
  const under = () => {
    const dot = stage.current.querySelector(".dot").getBoundingClientRect();
    const [cx, cy] = [dot.left + dot.width / 2, dot.top + dot.height / 2];
    return buttons().findIndex((b) => {
      const r = b.getBoundingClientRect();
      return r.width && cx > r.left - 14 && cx < r.right + 14 && cy > r.top - 50 && cy < r.bottom + 10;
    });
  };

  const drop = () => {
    const i = under();
    setOver(-1);
    send(i < 0 ? place.current : i);
    setMissed(i < 0);
  };

  const name = KINDS[at];
  const words = missed
    ? `Missed. It’s back on the ${name}.`
    : touched || at > 0
      ? `The ${name} has it. Where next?`
      : "The yellow dot is your file.";

  return (
    <section className="hero">
      <div className="hero-words">
        <h1>
          Send it to the device next to you<span className="stop">.</span>
        </h1>
        <div className="hero-side">
          <p>
            Hopdrop moves files, folders, photos and text between nearby phones, tablets and computers. It’s free, open
            source, and needs no account.
          </p>
          <p>
            <a className="button" href={REPO}>
              Get the source
            </a>
          </p>
          <p className="small">Version 0.1. Not in any app store yet.</p>
        </div>
      </div>
      <div className="stage" ref={stage}>
        <svg className="trail" aria-hidden="true">
          <path ref={trail} pathLength="1000" strokeDasharray="1000 1000" strokeDashoffset="1000" />
        </svg>
        {KINDS.map((kind, i) => (
          <div className={`spot spot-${kind}`} key={kind}>
            <button
              type="button"
              className={over === i ? "over" : undefined}
              aria-label={`Send the file to the ${kind}`}
              onClick={() => send(i)}
            >
              <Device kind={kind} dot={at === i} />
              <span>{kind}</span>
            </button>
            {i === 0 && (
              <motion.div
                className="dot"
                aria-hidden="true"
                style={{ x, y }}
                drag
                dragMomentum={false}
                whileHover={{ scale: 1.12 }}
                whileDrag={{ scale: 1.3 }}
                onDragStart={() => {
                  quiet.current = true;
                  flight.current?.kill();
                  gsap.set(trail.current, { strokeDashoffset: 1000 });
                  gsap.set(buttons().map((b) => b.querySelector("svg")), { scale: 1 });
                }}
                onDrag={() => setOver(under())}
                onDragEnd={drop}
              />
            )}
          </div>
        ))}
      </div>
      <p className="hero-status needs-js">
        <strong role="status" aria-live={touched ? "polite" : "off"}>
          {words}
        </strong>{" "}
        Drag the dot onto a device, or just tap one.
      </p>
    </section>
  );
}
