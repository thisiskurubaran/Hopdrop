// Draws points in space on a flat canvas: farther ones are smaller, nothing is blurred.
const COLORS = ["#222b57", "#3f5cff", "#f2f4ff", "#ffc53d", "#33407f"];

export function space(canvas) {
  const pen = canvas.getContext("2d");
  const view = { width: 0, height: 0, unit: 100, x: 0, y: 0, yaw: 0, pitch: 0.2, far: 11 };
  let piles = COLORS.map(() => []);

  /** Puts one point into the next picture. */
  const put = (x, y, z, color, size) => {
    const [sy, cy, sp, cp] = view.turn;
    const x1 = x * cy + z * sy;
    const z1 = z * cy - x * sy;
    const y2 = y * cp - z1 * sp;
    const depth = view.far - (z1 * cp + y * sp);
    if (depth < 1) return;
    const scale = (view.unit * view.far) / depth;
    piles[color].push(view.x + x1 * scale, view.y - y2 * scale, Math.max(0.55, size * scale));
  };

  return {
    view,
    put,
    start() {
      view.turn = [Math.sin(view.yaw), Math.cos(view.yaw), Math.sin(view.pitch), Math.cos(view.pitch)];
      piles = COLORS.map(() => []);
    },
    draw() {
      pen.clearRect(0, 0, view.width, view.height);
      for (const color of [0, 4, 1, 2, 3]) {
        const list = piles[color];
        pen.fillStyle = COLORS[color];
        pen.beginPath();
        for (let i = 0; i < list.length; i += 3) {
          const [x, y, r] = [list[i], list[i + 1], list[i + 2]];
          if (r < 1) pen.rect(x - r, y - r, 2 * r, 2 * r);
          else {
            pen.moveTo(x + r, y);
            pen.arc(x, y, r, 0, 6.3);
          }
        }
        pen.fill();
      }
    },
    fit() {
      const sharp = Math.min(devicePixelRatio, 2);
      [view.width, view.height] = [canvas.clientWidth, canvas.clientHeight];
      [canvas.width, canvas.height] = [view.width * sharp, view.height * sharp];
      pen.setTransform(sharp, 0, 0, sharp, 0, 0);
    },
  };
}

/** Calls `draw(seconds)` for every picture while the element is on the screen. */
export function whileSeen(element, draw) {
  let [frame, last] = [0, 0];
  const tick = (now) => {
    draw(Math.min(0.05, (now - last) / 1000 || 0.016), now / 1000);
    last = now;
    frame = requestAnimationFrame(tick);
  };
  const watch = new IntersectionObserver(([entry]) => {
    cancelAnimationFrame(frame);
    if (entry.isIntersecting) frame = requestAnimationFrame(tick);
  });
  watch.observe(element);
  return () => {
    watch.disconnect();
    cancelAnimationFrame(frame);
  };
}

/** The same "random" number between 0 and 1 for the same i. */
export const noise = (i) => {
  const n = Math.sin(i * 127.1 + 11.7) * 43758.5453;
  return n - Math.floor(n);
};

export const ease = (t) => (t < 0 ? 0 : t > 1 ? 1 : t * t * (3 - 2 * t));
