import { useEffect, useRef, useState } from "react";
import { motion } from "motion/react";
import { CALM, gsap } from "./hop.js";
import { Device } from "./Devices.jsx";

const SIZE = 3.5;
const CENTER = [360, 330];
const RADIUS = 250;
const spot = (p) => [CENTER[0] - RADIUS * Math.cos(Math.PI * p), CENTER[1] - RADIUS * Math.sin(Math.PI * p)];
const ARCH = `M${CENTER[0] - RADIUS} ${CENTER[1]}a${RADIUS} ${RADIUS} 0 0 1 ${2 * RADIUS} 0`;
const gigabytes = (p) => `${(SIZE * p).toFixed(2)} GB`;

export default function Resume() {
  // "ready", "moving", "cut" or "done"
  const [state, setState] = useState("ready");
  const [kept, setKept] = useState(0);
  const root = useRef(null);
  const run = useRef(null);

  useEffect(() => {
    const find = (name) => root.current.querySelector(name);
    const [line, dot, percent, amount] = [".done-line", ".arch-dot", ".percent", ".amount"].map(find);
    const progress = { p: 0 };
    const tween = gsap.to(progress, {
      p: 1,
      duration: 11,
      ease: "none",
      paused: true,
      onUpdate: () => {
        const [cx, cy] = spot(progress.p);
        line.setAttribute("stroke-dashoffset", 1 - progress.p);
        dot.setAttribute("cx", cx);
        dot.setAttribute("cy", cy);
        percent.textContent = `${Math.floor(progress.p * 100)}%`;
        amount.textContent = gigabytes(progress.p);
      },
      onComplete: () => setState("done"),
    });
    run.current = { tween, progress };
    let watch;
    if (!matchMedia(CALM).matches) {
      watch = new IntersectionObserver(
        ([entry]) => {
          if (!entry.isIntersecting) return;
          watch.disconnect();
          if (tween.progress() > 0) return;
          tween.play();
          setState("moving");
        },
        { threshold: 0.6 },
      );
      watch.observe(find(".demo"));
    }
    return () => {
      watch?.disconnect();
      tween.kill();
    };
  }, []);

  const press = () => {
    const { tween, progress } = run.current;
    if (state === "moving") {
      tween.pause();
      setKept(progress.p);
      return setState("cut");
    }
    if (state === "done") {
      setKept(0);
      tween.restart();
    } else tween.play();
    setState("moving");
  };

  const [button, words] = {
    ready: ["Send the film", "A film of 3.50 GB, from the phone to the laptop."],
    moving: ["Cut the connection", "On its way. Go on, cut it."],
    cut: ["Reconnect", `Waiting to resume. The laptop keeps the ${gigabytes(kept)} it has.`],
    done: ["Send it again", kept ? "All there. It carried on from where you cut it." : "All there. You didn’t cut it, though."],
  }[state];

  return (
    <section className={`resume ${state}`} ref={root}>
      <div className="resume-words">
        <h2>Walk out of range. It waits.</h2>
        <p>
          When the connection drops, Hopdrop keeps what has arrived and tries again for ten minutes. After that, send the
          same files once more and it carries on from there.
        </p>
        <div className="needs-js">
          <motion.button type="button" className="button" whileTap={{ scale: 0.95 }} onClick={press}>
            {button}
          </motion.button>
          <p role="status" className="demo-status">
            {words}
          </p>
        </div>
      </div>
      <div className="demo" aria-hidden="true">
        <svg viewBox="0 0 720 350" className="arch">
          <path className="way" d={ARCH} />
          <path className="done-line" d={ARCH} pathLength="1" strokeDasharray="1 1" strokeDashoffset="1" />
          <circle className="arch-dot" cx={spot(0)[0]} cy={spot(0)[1]} r="25" />
        </svg>
        <div className="demo-count">
          <span className="percent">0%</span>
          <span>
            <span className="amount">{gigabytes(0)}</span> of {gigabytes(1)}
          </span>
        </div>
        <div className="demo-devices">
          <Device kind="phone" />
          <Device kind="laptop" dot={state === "done"} />
        </div>
      </div>
    </section>
  );
}
