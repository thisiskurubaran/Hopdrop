import { useEffect, useRef } from "react";
import { gsap } from "./hop.js";
import { Art } from "./Files.jsx";

const WORDS = "No account. No ads. No tracking. Just your files, going to the device you picked.".split(" ");

/** One sentence, very large, that fills with color while it is read. */
export function Pledge() {
  const text = useRef(null);
  useEffect(() => {
    const media = gsap.matchMedia();
    media.add("(prefers-reduced-motion: no-preference)", () => {
      gsap.from(text.current.querySelectorAll(".word"), {
        color: "#c6d1fb", ease: "none", stagger: 0.5, duration: 1,
        scrollTrigger: { trigger: text.current, start: "top 78%", end: "bottom 52%", scrub: 0.3 },
      });
    });
    return () => media.revert();
  }, []);
  return (
    <section className="promise">
      <p ref={text}>
        {WORDS.map((word, i) => (
          <span key={i}>
            <span className={`word${i > 5 ? " loud" : ""}`}>{word}</span>{" "}
          </span>
        ))}
      </p>
    </section>
  );
}

const BELT = [["photo", "Photos"], ["folder", "Folders"], ["note", "Text"], ["film", "Videos"], ["folder", "Files"], ["note", "Links"]];

/** A belt of things to send. It only moves while the page is scrolled. */
export function Belt() {
  const root = useRef(null);
  useEffect(() => {
    const media = gsap.matchMedia();
    media.add("(prefers-reduced-motion: no-preference)", () => {
      gsap.fromTo(root.current.firstChild, { xPercent: 0 }, {
        xPercent: -32, ease: "none",
        scrollTrigger: { trigger: root.current, start: "top bottom", end: "bottom top", scrub: 0.7 },
      });
    });
    return () => media.revert();
  }, []);
  return (
    <div className="belt" ref={root} aria-hidden="true">
      <div>
        {[...BELT, ...BELT].map(([id, word], i) => (
          <span key={i}><Art id={id} />{word}</span>
        ))}
      </div>
    </div>
  );
}
