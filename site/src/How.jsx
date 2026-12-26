import { useEffect, useRef } from "react";
import { Device } from "./Devices.jsx";
import { arch, gsap } from "./hop.js";

const STEPS = [
  ["send", "Choose what to send", "Files, a folder, photos, some text, or what you just copied. Mix them if you like.", "The Send screen, with buttons for files, photos, a folder, text, the clipboard and apps"],
  ["choose", "Tap a device", "Devices on your network that are open to receiving show up by themselves. Pick one, or several.", "The Send to screen, with a laptop, a tablet, a desktop and a phone nearby"],
  ["receive", "The other side says yes", "Unless you choose otherwise, nothing lands without a question first. They can take all of it, or only some files.", "The Receive screen, which says: You’re always asked before anything is received"],
  ["moving", "It hops across", "Straight from one device to the other when there’s a direct way. Every file is checked when it arrives.", "The Sending screen, with a film at 61 percent on its way to a laptop"],
];

export default function How() {
  const section = useRef(null);

  useEffect(() => {
    const root = section.current;
    const view = root.querySelector(".how-view");
    const walk = root.querySelector(".walk");
    const rider = root.querySelector(".rider");
    const stops = [...root.querySelectorAll(".shot, .arrival svg")];

    /** Hops from phone to phone. Each takes `flying` of its share of the way. */
    const ride = (timeline, flying, rise) => {
      const box = walk.getBoundingClientRect();
      const tops = stops.filter((stop) => stop.getClientRects().length).map((stop) => {
        const r = stop.getBoundingClientRect();
        return { x: r.left - box.left + r.width / 2, y: r.top - box.top };
      });
      const spots = tops.map((t) => ({ x: t.x - tops[0].x, y: t.y - tops[0].y }));
      spots.slice(1).forEach((to, i) => {
        const path = arch(spots[i], to, rise);
        timeline.to(rider, { motionPath: { path, type: "cubic" }, duration: flying, ease: "sine.inOut" }, i + (1 - flying) / 2);
      });
      timeline.to({}, { duration: 0.01 }, spots.length - 1);
      return spots.length - 1;
    };

    const build = () => {
      const media = gsap.matchMedia();
      media.add("(min-width: 900px) and (min-height: 600px) and (prefers-reduced-motion: no-preference)", () => {
        root.classList.add("pinned");
        const way = () => walk.scrollWidth - root.clientWidth;
        const timeline = gsap.timeline({
          defaults: { ease: "none" },
          scrollTrigger: { trigger: view, pin: true, start: "top top", end: () => `+=${way()}`, scrub: 0.5, refreshPriority: 1 },
          onUpdate: () => root.classList.toggle("arrived", timeline.progress() > 0.97),
        });
        const hops = ride(timeline, 0.7, 34);
        timeline.to(walk, { x: () => -way(), duration: Math.min(hops, STEPS.length - 0.6) }, 0);
        return () => root.classList.remove("pinned");
      });
      media.add("(max-width: 899px) and (prefers-reduced-motion: no-preference)", () => {
        const timeline = gsap.timeline({
          scrollTrigger: { trigger: walk, start: "top 45%", end: "bottom 95%", scrub: 0.5, refreshPriority: 1 },
        });
        ride(timeline, 0.8, 40);
      });
      return media;
    };

    let media = build();
    let width = innerWidth;
    let height = innerHeight;
    let wait;
    const resized = () => {
      // Phones change only the height when their address bar slides away.
      if (innerWidth === width && (width < 900 || innerHeight === height)) return;
      [width, height] = [innerWidth, innerHeight];
      clearTimeout(wait);
      wait = setTimeout(() => {
        media.revert();
        media = build();
      }, 150);
    };
    addEventListener("resize", resized);
    return () => {
      removeEventListener("resize", resized);
      clearTimeout(wait);
      media.revert();
    };
  }, []);

  return (
    <section className="how" id="how" ref={section}>
      <div className="how-view">
        <h2>How a file gets across</h2>
        <div className="walk">
          <ol>
            {STEPS.map(([image, title, text, alt], i) => (
              <li key={image}>
                <div className="shot">
                  <img src={`${import.meta.env.BASE_URL}screens/${image}.webp`} width="720" height="1280" loading="lazy" alt={alt} />
                </div>
                <div className="say">
                  <h3>{title}</h3>
                  <p>{text}</p>
                </div>
                {i === STEPS.length - 1 && (
                  <div className="arrival">
                    <Device kind="laptop" />
                  </div>
                )}
              </li>
            ))}
          </ol>
          <div className="rider" aria-hidden="true" />
        </div>
      </div>
    </section>
  );
}
