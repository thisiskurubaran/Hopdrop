import { useEffect, useRef } from "react";
import { gsap } from "./hop.js";
import { Rings } from "./Files.jsx";

const STEPS = [
  ["send", "Choose what to send", "Files, a folder, photos, some text, or what you just copied. Mix them if you like.", "The Send screen, with buttons for files, photos, a folder, text, the clipboard and apps"],
  ["choose", "Tap a device", "Devices nearby that are open to receiving show up by themselves. Pick one, or send to several at once.", "The Send to screen, with a laptop, a tablet, a desktop and a phone nearby"],
  ["receive", "The other side says yes", "Unless you choose otherwise, nothing lands without a question first. They can take all of it, or only some files.", "The Receive screen, which says: You’re always asked before anything is received"],
  ["moving", "It hops across", "Straight from one device to the other when there’s a direct way. Every file is checked when it arrives.", "The Sending screen, with a film at 61 percent on its way to a laptop"],
];

// One phone in the middle of the screen. Each step spreads out from it as a circle.
export default function How() {
  const root = useRef(null);

  useEffect(() => {
    const media = gsap.matchMedia();
    // Without these the steps stay a plain list of cards.
    media.add("(min-height: 560px) and (prefers-reduced-motion: no-preference)", () => {
      const list = root.current.querySelector("ol");
      const steps = [...list.querySelectorAll(".step")];
      root.current.classList.add("staged");
      const line = gsap.timeline({
        defaults: { ease: "none" },
        scrollTrigger: { trigger: list, start: "top top", end: "bottom bottom", scrub: 0.35 },
      });
      line.to({}, { duration: 0.25 });
      for (const step of steps.slice(1)) {
        line
          .fromTo(step, { "--open": 0 }, { "--open": 1, duration: 1, ease: "power1.in" })
          .from(step.querySelectorAll("h3, p"), { y: 90, duration: 0.7, ease: "power2.out", stagger: 0.08 }, "<0.3")
          .from(step.querySelectorAll(".rings i"), { scale: 0.5, duration: 0.9, stagger: 0.05, ease: "power2.out" }, "<-0.1")
          .to({}, { duration: 0.45 });
      }
      return () => root.current?.classList.remove("staged");
    });
    return () => media.revert();
  }, []);

  return (
    <section className="how" id="how" ref={root}>
      <h2>From your hand to theirs</h2>
      <ol>
        {STEPS.map(([image, title, text, alt]) => (
          <li key={image}>
            <div className={`step step-${image}`}>
              <h3>{title}</h3>
              <p>{text}</p>
              <div className="view">
                <Rings />
                <div className="handset">
                  <img src={`${import.meta.env.BASE_URL}screens/${image}.webp`} width="720" height="1280" loading="lazy" alt={alt} />
                </div>
              </div>
            </div>
          </li>
        ))}
      </ol>
    </section>
  );
}
