import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { arch, CALM, gsap } from "./hop.js";
import { Device } from "./Devices.jsx";
import { Art, FILES, Rings } from "./Files.jsx";
import { REPO } from "./parts.js";

const Logo = () => (
  <svg className="tile-logo" viewBox="0 0 1024 1024" aria-hidden="true">
    <rect width="1024" height="1024" rx="230" fill="#2746E8" />
    <g fill="none" stroke="#fff" strokeWidth="112" strokeLinecap="round">
      <path d="M342 240V784" />
      <path d="M342 560a160 160 0 0 1 320 0" />
    </g>
    <circle cx="662" cy="762" r="78" fill="#FFC53D" />
  </svg>
);

const Row = ({ file }) => (
  <motion.li layout initial={{ scale: 0.86 }} animate={{ scale: 1 }} transition={{ type: "spring", stiffness: 420, damping: 30 }}>
    <Art id={file.id} />
    <div>
      <b>{file.name}</b>
      <span>From Anna’s iPhone · {file.size}</span>
    </div>
  </motion.li>
);

export default function Hero() {
  const [got, setGot] = useState(["note"]);
  const [state, setState] = useState("ready"); // or "sending", "arrived"
  const [last, setLast] = useState(null);
  const [touched, setTouched] = useState(false);
  const [over, setOver] = useState(false);
  const scene = useRef(null);
  const flight = useRef(null);
  const quiet = useRef(false);
  const dragged = useRef(false);

  const find = (name) => scene.current.querySelector(name);

  /** Fly a file from the phone, or from where it was dropped, onto the laptop. */
  const send = (id) => {
    flight.current?.progress(1);
    const landed = () => {
      setGot((list) => [id, ...list.filter((other) => other !== id)].slice(0, 3));
      setState("arrived");
    };
    setLast(id);
    if (matchMedia(CALM).matches) return landed();
    setState("sending");
    const box = scene.current.getBoundingClientRect();
    const middle = (element) => {
      const r = element.getBoundingClientRect();
      return { x: r.left - box.left + r.width / 2, y: r.top - box.top + r.height / 2, w: r.width };
    };
    const from = middle(find(`[data-file=${id}] .art`));
    const to = middle(find(".landing"));
    const courier = find(`.courier-${id}`);
    const scale = from.w / courier.offsetWidth;
    const path = arch(from, to, Math.max(30, Math.min(90, Math.abs(to.x - from.x) * 0.2)));
    flight.current = gsap
      .timeline()
      .set(courier, { xPercent: -50, yPercent: -50, x: from.x, y: from.y, scale, rotation: 0, autoAlpha: 1 })
      .to(courier, { motionPath: { path, type: "cubic" }, duration: 0.95, ease: "power1.inOut" })
      .to(courier, { scale: scale * 1.18, rotation: 9, duration: 0.45, ease: "sine.out" }, 0)
      .to(courier, { scale: to.w / courier.offsetWidth, rotation: 0, duration: 0.5, ease: "sine.in" }, 0.45)
      .call(landed)
      .set(courier, { autoAlpha: 0 }, "+=0.04")
      .fromTo(find(".mac"), { y: 0 }, { y: "0.5em", duration: 0.09, yoyo: true, repeat: 1, ease: "sine.out" }, "<");
  };

  const press = (id) => {
    quiet.current = true;
    setTouched(true);
    send(id);
  };

  // Three files go by themselves to show the idea. Then it is the visitor's turn.
  useEffect(() => {
    if (matchMedia(CALM).matches) return;
    const queue = ["photo", "film", "folder"];
    const timer = setInterval(() => {
      if (quiet.current || !queue.length) return clearInterval(timer);
      if (document.visibilityState === "visible") send(queue.shift());
    }, 2300);
    const rings = gsap.to(scene.current.querySelectorAll(".rings i"), {
      scale: 1.05, duration: 2.6, ease: "sine.inOut", stagger: { each: 0.35, repeat: 3, yoyo: true },
    });
    // The laptop turns a little towards the pointer.
    const hero = scene.current.parentElement;
    const turnX = gsap.quickTo(find(".mac"), "rotationX", { duration: 0.7, ease: "power2.out" });
    const turnY = gsap.quickTo(find(".mac"), "rotationY", { duration: 0.7, ease: "power2.out" });
    const lean = (event) => {
      if (event.pointerType !== "mouse" || event.buttons) return;
      turnY((event.clientX / innerWidth - 0.5) * 9);
      turnX((0.5 - event.clientY / innerHeight) * 6);
    };
    hero.addEventListener("pointermove", lean);
    return () => {
      clearInterval(timer);
      hero.removeEventListener("pointermove", lean);
      rings.kill();
      flight.current?.kill();
    };
  }, []);

  const onLaptop = (event) => {
    const r = find(".mac").getBoundingClientRect();
    const [x, y] = [event.clientX, event.clientY];
    return x > r.left && x < r.right && y > r.top && y < r.bottom;
  };

  const name = FILES.find((f) => f.id === last)?.name;
  const words = { ready: "Tap a file to send it", sending: `Sending ${name}…`, arrived: `${name} arrived` }[state];

  return (
    <section className="hero">
      <div className="hero-words">
        <h1>
          <span className="line">
            <span>
              Send it{" "}
              <motion.i
                className="chip" aria-hidden="true" key={last ?? "photo"}
                initial={last ? { scale: 0.4, rotate: -30 } : false} animate={{ scale: 1, rotate: -7 }}
                transition={{ type: "spring", stiffness: 380, damping: 17 }}
              >
                <Art id={last ?? "photo"} />
              </motion.i>{" "}
              to the
            </span>
          </span>{" "}
          <span className="line">
            <span>
              device <i className="chip chip-device" aria-hidden="true"><Device kind="laptop" dot={state === "arrived"} /></i> next to
              you<i className="stop">.</i>
            </span>
          </span>
        </h1>
        <div className="hero-side">
          <p>
            Files, folders, photos and text, straight from one phone, tablet or computer to another. Free, open source,
            and no account.
          </p>
          <div className="hero-act">
            <a className="button" href={REPO}>Get the source</a>
            <span className="small">Coming soon to Google Play and the App Store.</span>
          </div>
        </div>
      </div>

      <div className="scene" ref={scene}>
        <Rings />
        <div className={`mac${over ? " over" : ""}`}>
          <div className="lid">
            <div className="window">
              <div className="sidebar" aria-hidden="true">
                <div className="lights"><i /><i /><i /></div>
                <span>Send</span>
                <span className="on">Receive</span>
                <span>Settings</span>
              </div>
              <div className="inbox">
                <div className="me" aria-hidden="true">
                  <div className="me-art"><Rings /><Logo /></div>
                  <div>
                    <b>Anna’s MacBook Air</b>
                    <span><i className="live" />Visible to nearby devices</span>
                  </div>
                  <i className="switch" />
                </div>
                <h2 className="inbox-title">Received</h2>
                <ul>
                  <li className="landing" aria-hidden="true" />
                  <AnimatePresence initial={false}>
                    {got.map((id) => <Row key={id} file={FILES.find((f) => f.id === id)} />)}
                  </AnimatePresence>
                </ul>
              </div>
            </div>
          </div>
          <div className="base" />
        </div>

        <div className="handheld">
          <div className="island" />
          <p className="phone-title" aria-hidden="true">Send</p>
          <div className="tiles">
            {FILES.map(({ id, name: file }) => (
              <motion.button
                type="button"
                key={id}
                data-file={id}
                aria-label={`Send ${file} to the laptop`}
                drag
                dragSnapToOrigin
                dragElastic={1}
                dragMomentum={false}
                whileHover={{ y: -3 }}
                whileTap={{ scale: 0.95 }}
                whileDrag={{ scale: 1.1, zIndex: 9 }}
                onPointerDown={() => (dragged.current = false)}
                onDragStart={() => {
                  dragged.current = true;
                  quiet.current = true;
                }}
                onDrag={(event) => setOver(onLaptop(event))}
                onDragEnd={(event) => {
                  setOver(false);
                  if (onLaptop(event)) press(id);
                }}
                onClick={() => dragged.current || press(id)}
              >
                <Art id={id} />
                <span>{file}</span>
              </motion.button>
            ))}
          </div>
          <div className="target">
            <Device kind="laptop" dot={state === "arrived"} />
            <b>Anna’s MacBook Air</b>
            <span className={`target-state ${state}`} role="status" aria-live={touched ? "polite" : "off"}>{words}</span>
          </div>
        </div>

        {FILES.map(({ id }) => (
          <div className={`courier courier-${id}`} key={id} aria-hidden="true"><Art id={id} /></div>
        ))}
      </div>
    </section>
  );
}
