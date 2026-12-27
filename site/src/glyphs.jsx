// Small pictures on a grid of 24 x 24 points. Each gives the color of a point:
// 0 nothing, 1 blue, 2 white, 3 amber.
const box = (x, y, l, t, r, b) => (x >= l && x <= r && y >= t && y <= b ? (x === l || x === r || y === t || y === b ? 2 : 1) : 0);

export const GLYPHS = {
  photo: (x, y) => {
    if (!box(x, y, 1, 3, 22, 20)) return 0;
    if (box(x, y, 1, 3, 22, 20) === 2) return 2;
    if (Math.hypot(x - 16.5, y - 7.5) < 2.4) return 3;
    return y > 20 - Math.max(9 - Math.abs(x - 8) * 1.15, 6 - Math.abs(x - 17) * 1.1) ? 1 : 0;
  },
  video: (x, y) => {
    if (!box(x, y, 1, 3, 22, 20)) return 0;
    if (box(x, y, 1, 3, 22, 20) === 2) return 2;
    if (x === 4 || x === 19) return y % 3 === 2 ? 1 : 0;
    return x >= 9 && Math.abs(y - 11.5) < (17 - x) * 0.62 ? 3 : 0;
  },
  folder: (x, y) => {
    if (x < 1 || x > 22 || y > 20 || y < 4) return 0;
    if (y < 7) return x < 10 && (y === 4 || x === 1 || x === 9) ? 2 : 0;
    if (x === 1 || x === 22 || y === 20 || y === 7) return 2;
    return y >= 10 ? (y === 10 ? 3 : (x + y) % 2 ? 1 : 0) : 0;
  },
  text: (x, y) => {
    if (x < 3 || x > 20 || y < 1 || y > 22 || x - y > 15) return 0;
    if (x === 3 || y === 22 || (x === 20 && y > 4) || (y === 1 && x < 16) || x - y === 15) return 2;
    if (x < 6 || x > 17) return 0;
    return y === 8 || y === 12 ? 1 : y === 16 && x < 13 ? 3 : 0;
  },
  link: (x, y) => {
    const far = Math.hypot(x - 11.5, y - 11.5);
    if (far > 11.3) return 0;
    if (far > 10.2) return 2;
    if (y === 11 || Math.abs(Math.hypot((x - 11.5) * 2.1, y - 11.5) - 10.6) < 1) return 1;
    return Math.hypot(x - 17, y - 6) < 2 ? 3 : 0;
  },
  near: (x, y) => {
    const far = Math.hypot(x - 11.5, y - 11.5);
    if (Math.hypot(x - 18.5, y - 4.5) < 2.2) return 3;
    if (far < 2.2) return 2;
    return Math.abs(far - 6) < 0.5 || Math.abs(far - 10.6) < 0.5 ? 1 : 0;
  },
  yes: (x, y) => {
    const tick = x < 10 ? y - x - 5.5 : y + x - 24.5;
    if (x > 5 && x < 18 && y > 6 && Math.abs(tick) < 1.2) return 3;
    return Math.abs(Math.hypot(x - 11.5, y - 11.5) - 10.6) < 0.6 ? 2 : 0;
  },
  hop: (x, y) => {
    if (Math.hypot(x - 17, y - 5.5) < 1.9) return 3;
    if (y >= 13) return (x < 6 && x > 0 && y < 23 && box(x, y, 1, 13, 5, 22) === 2) || (x > 12 && y < 21 && box(x, y, 13, 14, 22, 20) === 2) || (y === 22 && x > 11) ? 2 : 0;
    return y < 12 && Math.abs(Math.hypot((x - 10) * 1.15, y - 12) - 9.6) < 0.6 ? 1 : 0;
  },
};

/** The points of a picture as [x, y, color], from -1 to 1 with y upwards. */
export function points(name) {
  const list = [];
  for (let y = 0; y < 24; y++)
    for (let x = 0; x < 24; x++) {
      const color = GLYPHS[name](x, y);
      if (color) list.push([(x - 11.5) / 12, (11.5 - y) / 12, color]);
    }
  return list;
}

const CLASS = ["off", "blue", "white", "amber"];
export const Glyph = ({ name, all = false }) => (
  <svg className="glyph" viewBox="0 0 24 24" aria-hidden="true">
    {Array.from({ length: 576 }, (_, i) => {
      const [x, y] = [i % 24, Math.floor(i / 24)];
      const color = GLYPHS[name](x, y);
      return color || all ? <circle key={i} className={CLASS[color]} cx={x + 0.5} cy={y + 0.5} r={color ? 0.36 : 0.13} /> : null;
    })}
  </svg>
);
