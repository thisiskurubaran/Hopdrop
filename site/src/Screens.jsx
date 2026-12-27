const SCREENS = [
  ["send", "Pick what and who", "Everything you can send, and the devices nearby, on one screen.", "The Send screen: six kinds of things to send, and four devices nearby"],
  ["choose", "Or choose files first", "Then tap a device, show a code or share a web link.", "Two chosen items, with the devices nearby below"],
  ["moving", "Watch it hop", "How far, how fast, and how long it still takes.", "A film on its way to a laptop, 61 percent done"],
  ["receive", "Find what arrived", "A tap opens it. One switch stops others from sending to you.", "The Receive screen, with a list of what arrived"],
];

/** Pictures of the real app, with made-up devices and files. */
export default function Screens() {
  return (
    <section className="screens" id="android">
      <div className="screens-head">
        <h2>The new Android app</h2>
        <p>Dark or light, in any main color and 33 languages. These are its real screens, with made-up devices and files.</p>
      </div>
      <ol tabIndex={0} aria-label="Screens of the Android app">
        {SCREENS.map(([file, title, text, alt]) => (
          <li key={file}>
            <img src={`${import.meta.env.BASE_URL}screens/${file}.webp`} width="720" height="1600" loading="lazy" alt={alt} />
            <h3>{title}</h3>
            <p>{text}</p>
          </li>
        ))}
      </ol>
    </section>
  );
}
