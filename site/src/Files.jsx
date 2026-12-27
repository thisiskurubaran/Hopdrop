// The files that travel through the page, drawn with flat shapes.
const PHOTO = (
  <>
    <rect width="120" height="120" fill="#BFD0FF" />
    <circle cx="84" cy="38" r="17" fill="#FFC53D" />
    <path d="M0 88L34 48 62 80 76 66 120 104V120H0z" fill="#2746E8" />
    <path d="M0 104Q30 84 62 98T120 94V120H0z" fill="#10163A" />
  </>
);

const FILM = (
  <>
    <rect width="120" height="120" fill="#10163A" />
    {[12, 36, 60, 84].map((x) => (
      <g key={x} fill="#4E63C9">
        <rect x={x} y="10" width="14" height="10" rx="3" />
        <rect x={x} y="100" width="14" height="10" rx="3" />
      </g>
    ))}
    <rect y="30" width="120" height="60" fill="#2746E8" />
    <path d="M50 44.5v31a3 3 0 0 0 4.6 2.5l24-15.500a3 3 0 0 0 0-5l-24-15.500a3 3 0 0 0-4.600 2.500z" fill="#FFC53D" />
  </>
);

const FOLDER = (
  <>
    <rect width="120" height="120" fill="#FFE9B0" />
    <path d="M20 38a8 8 0 0 1 8-8h20l10 10h34a8 8 0 0 1 8 8v40H20z" fill="#C98A00" />
    <rect x="30" y="38" width="56" height="40" rx="4" fill="#fff" />
    <path d="M20 54h80v32a8 8 0 0 1-8 8H28a8 8 0 0 1-8-8z" fill="#FFC53D" />
  </>
);

const NOTE = (
  <>
    <rect width="120" height="120" fill="#DCE4FF" />
    <path d="M30 20h42l20 20v54a7 7 0 0 1-7 7H30a7 7 0 0 1-7-7V27a7 7 0 0 1 7-7z" fill="#fff" />
    <path d="M72 20l20 20H79a7 7 0 0 1-7-7z" fill="#8EA2FA" />
    <g fill="#10163A">
      <rect x="35" y="52" width="42" height="6" rx="3" />
      <rect x="35" y="66" width="46" height="6" rx="3" />
      <rect x="35" y="80" width="26" height="6" rx="3" fill="#2746E8" />
    </g>
  </>
);

export const FILES = [
  { id: "photo", name: "Beach.jpg", size: "4.2 MB", art: PHOTO },
  { id: "film", name: "Birthday.mov", size: "1.8 GB", art: FILM },
  { id: "folder", name: "Tax papers", size: "26 files", art: FOLDER },
  { id: "note", name: "Packing list", size: "Text", art: NOTE },
];

export const Art = ({ id, className = "art" }) => (
  <svg className={className} viewBox="0 0 120 120" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
    {FILES.find((f) => f.id === id).art}
  </svg>
);

/** The rings that the apps show while they look around. */
export const Rings = () => (
  <div className="rings" aria-hidden="true">
    <i />
    <i />
    <i />
  </div>
);
