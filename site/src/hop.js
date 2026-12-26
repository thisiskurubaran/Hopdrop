// The one movement of this page: from here to there in an arch, like the logo's.
import { gsap } from "gsap";
import { MotionPathPlugin } from "gsap/MotionPathPlugin";
import { ScrollTrigger } from "gsap/ScrollTrigger";

gsap.registerPlugin(MotionPathPlugin, ScrollTrigger);
export { gsap, ScrollTrigger };

/** The four points of a curve from a to b that rises above both. */
export function arch(a, b, rise) {
  const top = Math.min(a.y, b.y) - rise * 1.33;
  const lean = (b.x - a.x) * 0.12;
  return [a, { x: a.x + lean, y: top }, { x: b.x - lean, y: top }, b];
}

export const asPath = ([a, b, c, d]) => `M${a.x} ${a.y}C${b.x} ${b.y} ${c.x} ${c.y} ${d.x} ${d.y}`;

export const CALM = "(prefers-reduced-motion: reduce)";
