import { useState } from "react";

// Checked against LocalSend's release notes, documents and open requests on the date below.
// [topic, Hopdrop, LocalSend, who is ahead: "h", "l" or nothing when both are level]
const ROWS = [
  ["Between different networks", "Yes, with a code or a paired device", "No, same local network only", "h"],
  ["After a dropped connection", "Carries on where it stopped", "Can’t carry on yet", "h"],
  ["Checking files on arrival", "Every file sent between apps", "Optional", "h"],
  ["Encryption between apps", "Always on", "On, but can be turned off", "h"],
  ["Outside servers", "Used to connect, unless you choose “Local network only”", "None", "l"],
  ["App stores", "Coming soon", "Apple, Google Play, F-Droid and more", "l"],
  ["Windows and Linux", "Windows not run yet, Linux command line only", "Full apps for both", "l"],
  ["Oldest iPhone and Mac systems", "iOS 18, macOS 15", "iOS 13, macOS 11", "l"],
  ["Languages", "33, translated by machine", "More than 50", "l"],
  ["Track record", "Version 0.1, new", "Years of everyday use", "l"],
  ["Files, folders, photos and text", "Yes", "Yes"],
  ["Several devices at once", "Yes", "Yes"],
  ["Web link with a PIN", "Yes", "Yes"],
  ["Accept only some files", "Yes", "Yes"],
  ["Price and account", "Free, open source, no account", "Free, open source, no account"],
];

const VIEWS = [
  ["all", "Everything", () => true],
  ["h", "Hopdrop leads", (ahead) => ahead === "h"],
  ["l", "LocalSend leads", (ahead) => ahead === "l"],
  ["same", "Level", (ahead) => !ahead],
];

const Cell = ({ name, ahead, children }) => (
  <td className={ahead ? "ahead" : undefined}>
    <span className="who" aria-hidden="true">{name}</span>
    {children}
    {ahead && <span className="sr"> (ahead)</span>}
  </td>
);

export default function Compare() {
  const [view, setView] = useState("all");
  const test = VIEWS.find(([id]) => id === view)[2];
  const rows = ROWS.filter((row) => test(row[3]));
  return (
    <section className="compare" id="compare">
      <div className="compare-head">
        <h2>Hopdrop or LocalSend?</h2>
        <p>
          LocalSend is the app most people know for this, and it’s a good one. If you want something finished today, use
          it. Hopdrop is for when the other device is on another network, or the connection keeps dropping.
        </p>
      </div>
      <div className="views needs-js" role="group" aria-label="Which rows to show">
        {VIEWS.map(([id, label, match]) => (
          <button type="button" key={id} aria-pressed={view === id} onClick={() => setView(id)}>
            {label} <small>{ROWS.filter((row) => match(row[3])).length}</small>
          </button>
        ))}
      </div>
      <table>
        <caption className="sr">Hopdrop and LocalSend side by side. The app that is ahead is marked.</caption>
        <thead>
          <tr><td /><th scope="col">Hopdrop</th><th scope="col">LocalSend</th></tr>
        </thead>
        <tbody>
          {rows.map(([topic, hopdrop, localsend, ahead]) => (
            <tr key={topic}>
              <th scope="row">{topic}</th>
              <Cell name="Hopdrop" ahead={ahead === "h"}>{hopdrop}</Cell>
              <Cell name="LocalSend" ahead={ahead === "l"}>{localsend}</Cell>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="compare-note">
        <i aria-hidden="true" /> marks who is ahead. Checked on December 27, 2026 against LocalSend 1.19.2, using{" "}
        <a href="https://github.com/localsend/localsend">its public repository</a>. LocalSend is a separate project and has
        no part in Hopdrop.
      </p>
    </section>
  );
}
