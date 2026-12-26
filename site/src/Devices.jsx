// The same devices that the apps draw, so the site and the apps look related.
// The colors come from the CSS variables --metal, --screen, --frame and --mark.
// `dot` is whether the device has the file: the dot completes its logo.
const Mark = ({ x, y, size, dot }) => (
  <g transform={`translate(${x} ${y}) scale(${size / 656}) translate(-513 -512)`}>
    <g fill="none" stroke="var(--mark)" strokeWidth="112" strokeLinecap="round">
      <path d="M342 240V784" />
      <path d="M342 560a160 160 0 0 1 320 0" />
    </g>
    <circle className="mark-dot" cx="662" cy="762" r="78" fill="#FFC53D" opacity={dot ? 1 : 0} />
  </g>
);

const SHAPES = {
  phone: { box: [70, 132], screen: [2.5, 2.5, 65, 127, 15] },
  tablet: { box: [120, 160], screen: [2.5, 2.5, 115, 155, 14] },
  laptop: { box: [220, 134], screen: [22.5, 2.5, 175, 119, 10], base: [0, 122, 220, 12, 6] },
  desktop: { box: [190, 169], screen: [2.5, 2.5, 185, 124, 10], stand: true },
};

export function Device({ kind, dot = true }) {
  const { box, screen, base, stand } = SHAPES[kind];
  const [x, y, w, h, r] = screen;
  return (
    <svg className={`device ${kind}`} viewBox={`0 0 ${box[0]} ${box[1]}`} width={box[0]} height={box[1]} aria-hidden="true">
      {stand && <path d="M84 127h22v32h26a5 5 0 0 1 0 10H58a5 5 0 0 1 0-10h26z" fill="var(--metal)" />}
      <rect x={x} y={y} width={w} height={h} rx={r} fill="var(--screen)" stroke="var(--frame)" strokeWidth="5" />
      <Mark x={x + w / 2} y={y + h / 2} size={Math.min(w, h) * 0.5} dot={dot} />
      {base && <rect x={base[0]} y={base[1]} width={base[2]} height={base[3]} rx={base[4]} fill="var(--metal)" />}
    </svg>
  );
}
