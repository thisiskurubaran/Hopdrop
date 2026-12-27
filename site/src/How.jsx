import { useEffect, useRef } from "react";
import { gsap } from "./hop.js";
import { Glyph } from "./glyphs.jsx";

const STEPS = [
  ["photo", "Choose what to send", "Files, a folder, photos, some text, or what you just copied. Mix them if you like."],
  ["near", "Tap a device", "Devices nearby that are open to receiving show up by themselves. Pick one, or send to several at once."],
  ["yes", "The other side says yes", "Unless you choose otherwise, nothing lands without a question first. They can take all of it, or only some files."],
  ["hop", "It hops across", "Straight from one device to the other when there’s a direct way. Every file is checked when it arrives."],
];

// One picture in the middle of the screen. Each step spreads out from it as a circle.
export default function How() {
  const root = useRef(null);

  useEffect(() => {
    const media = gsap.matchMedia();
    // Without these the steps stay a plain list.
    media.add("(min-height: 560px) and (prefers-reduced-motion: no-preference)", () => {
      const list = root.current.querySelector("ol");
      const steps = [...list.querySelectorAll(".step")];
      root.current.classList.add("staged");
      const line = gsap.timeline({
        defaults: { ease: "none" },
        scrollTrigger: { trigger: list, start: "top top", end: "bottom bottom", scrub: 0.35 },
      });
      line.to({}, { duration: 0.25 });
      for (const step of steps.slice(1))
        line
          .fromTo(step, { "--open": 0 }, { "--open": 1, duration: 1, ease: "power1.in" })
          .from(step.querySelectorAll("h3, p"), { y: 60, duration: 0.7, ease: "power2.out", stagger: 0.08 }, "<0.3")
          .to({}, { duration: 0.45 });
      return () => root.current?.classList.remove("staged");
    });
    return () => media.revert();
  }, []);

  return (
    <section className="how" id="how" ref={root}>
      <h2 className="sr">How it works</h2>
      <ol>
        {STEPS.map(([glyph, title, text]) => (
          <li key={glyph}>
            <div className="step">
              <div className="orbits" aria-hidden="true"><i /><i /><i className="edge" /></div>
              <h3>{title}</h3>
              <p>{text}</p>
              <Glyph name={glyph} all />
            </div>
          </li>
        ))}
      </ol>
    </section>
  );
}
