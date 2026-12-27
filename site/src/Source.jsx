import { useEffect, useRef } from "react";
import { CALM } from "./hop.js";
import { noise, space, whileSeen } from "./space.js";
import { REPO } from "./parts.js";

/** The logo as points: 1 for the "h", 3 for the dot. Measured in the logo's own units. */
export function logo(x, y) {
  if (Math.hypot(x - 662, y - 762) < 80) return 3;
  const stem = Math.hypot(x - 342, y - Math.min(784, Math.max(240, y))) < 57;
  const bow = y <= 560 ? Math.abs(Math.hypot(x - 502, y - 560) - 160) < 57 : Math.hypot(x - 662, y - 560) < 57;
  return stem || bow ? 2 : 0;
}

const POINTS = [];
for (const z of [-0.34, 0, 0.34])
  for (let y = 180; y <= 850; y += 21)
    for (let x = 270; x <= 750; x += 21) {
      const color = logo(x, y);
      if (color) POINTS.push([(x - 510) / 170, (512 - y) / 170, z, z === 0.34 ? color : color === 3 ? 3 : 1]);
    }

/** The logo in space. It comes apart as the page ends, and wherever the pointer goes. */
export default function Source() {
  const canvas = useRef(null);
  useEffect(() => {
    const node = canvas.current;
    const calm = matchMedia(CALM).matches;
    const world = space(node);
    const { view } = world;
    const loose = new Float32Array(POINTS.length);
    let [clock, mouse, look] = [0, null, 0];

    const draw = (step) => {
      clock += step;
      const box = node.getBoundingClientRect();
      const apart = calm ? 0 : Math.min(1, Math.max(0, (20 - box.top) / (box.height * 0.5)));
      look += ((mouse ? mouse[0] / view.width - 0.5 : 0) - look) * Math.min(1, step * 3);
      view.yaw = -0.45 + look * 0.9 + Math.sin(clock * 0.4) * 0.12;
      view.pitch = 0.12;
      world.start();
      POINTS.forEach(([x, y, z, color], i) => {
        let near = 0;
        if (mouse) near = Math.max(0, 1 - Math.hypot(view.x + x * view.unit - mouse[0], view.y - y * view.unit - mouse[1]) / 130);
        loose[i] += (near - loose[i]) * Math.min(1, step * (near > loose[i] ? 9 : 1.6));
        const far = apart * apart * 0.95 + loose[i] * 0.9;
        world.put(
          x + (noise(i) - 0.5) * far * 2.6,
          y + (noise(i + 300) - 0.5) * far * 2.6,
          z * (1 + apart * 4) + (noise(i + 600) - 0.5) * far * 3,
          color, 0.03,
        );
      });
      world.draw();
    };
    const fit = () => {
      world.fit();
      [view.x, view.y] = [view.width / 2, view.height / 2];
      view.unit = Math.min(view.width / 4.6, view.height / 5.4);
      draw(0);
    };
    const size = new ResizeObserver(fit);
    size.observe(node);
    const move = (event) => {
      const box = node.getBoundingClientRect();
      mouse = [event.clientX - box.left, event.clientY - box.top];
    };
    const leave = () => (mouse = null);
    let stop;
    if (!calm) {
      node.addEventListener("pointermove", move);
      node.addEventListener("pointerleave", leave);
      stop = whileSeen(node, draw);
    }
    return () => {
      size.disconnect();
      stop?.();
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerleave", leave);
    };
  }, []);
  return (
    <section className="source">
      <canvas ref={canvas} aria-hidden="true" />
      <div>
        <h2>Take it apart</h2>
        <p>
          All of Hopdrop is on GitHub under the MIT license: the Rust core, the apps and this page. Read it, build it,
          change it, or tell us what broke. For now the code is on the branch <code>v0.1</code>.
        </p>
        <p className="source-links">
          <a className="button" href={REPO}>Open the repository</a>
          <a href={`${REPO}/issues`}>Report a problem</a>
        </p>
      </div>
    </section>
  );
}
