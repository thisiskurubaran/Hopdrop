import { useEffect, useRef } from "react";
import { gsap } from "./hop.js";
import { Rings } from "./Files.jsx";

const STEPS = [
  ["send", "Choose what to send", "Files, a folder, photos, some text, or what you just copied. Mix them if you like.", "The Send screen, with buttons for files, photos, a folder, text, the clipboard and apps"],
  ["choose", "Tap a device", "Devices nearby that are open to receiving show up by themselves. Pick one, or send to several at once.", "The Send to screen, with a laptop, a tablet, a desktop and a phone nearby"],
  ["receive", "The other side says yes", "Unless you choose otherwise, nothing lands without a question first. They can take all of it, or only some files.", "The Receive screen, which says: You’re always asked before anything is received"],
  ["moving", "It hops across", "Straight from one device to the other when there’s a direct way. Every file is checked when it arrives.", "The Sending screen, with a film at 61 percent on its way to a laptop"],
];

// Four panels that slide over each other like a stack of cards.
export default function How() {
  const root = useRef(null);

  useEffect(() => {
    const media = gsap.matchMedia();
    const cards = [...root.current.querySelectorAll(".step")];
    media.add("(prefers-reduced-motion: no-preference)", () => {
      for (const card of cards) {
        gsap.from(card.querySelector(".handset"), {
          yPercent: 26, ease: "none",
          scrollTrigger: { trigger: card.parentElement, start: "top bottom", end: "top 12%", scrub: 0.4 },
        });
        gsap.from(card.querySelectorAll(".rings i"), {
          scale: 0.55, ease: "none", stagger: 0.12,
          scrollTrigger: { trigger: card.parentElement, start: "top 90%", end: "top 5%", scrub: 0.6 },
        });
      }
    });
    media.add("(min-width: 800px) and (min-height: 600px) and (prefers-reduced-motion: no-preference)", () => {
      cards.slice(0, -1).forEach((card, i) =>
        gsap.to(card, {
          scale: 0.92 + i * 0.01, ease: "none",
          scrollTrigger: { trigger: cards[i + 1].parentElement, start: "top bottom", end: "top 10%", scrub: true },
        }),
      );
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
              <div className="say">
                <h3>{title}</h3>
                <p>{text}</p>
              </div>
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
