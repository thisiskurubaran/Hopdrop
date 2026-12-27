import { useEffect, useRef } from "react";
import { gsap } from "./hop.js";

const WORDS = "No account. No ads. No tracking. Just your files, going to the device you picked.".split(" ");

/** One sentence, very large, that fills with color while it is read. */
export function Pledge() {
  const text = useRef(null);
  useEffect(() => {
    const media = gsap.matchMedia();
    media.add("(prefers-reduced-motion: no-preference)", () => {
      gsap.from(text.current.querySelectorAll(".word"), {
        color: "#2b3463", ease: "none", stagger: 0.5, duration: 1,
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
