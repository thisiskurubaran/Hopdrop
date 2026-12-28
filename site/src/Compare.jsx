import { useState } from "react";

// Checked against LocalSend's release notes, documents, code and security reports on the date below.
// [topic, Hopdrop, LocalSend, who is ahead: "h", "l" or nothing when both are level]
const FEATURES = [
  ["Between different networks", "Yes, with a code or a paired device", "No, same local network only", "h"],
  ["After a dropped connection", "Carries on where it stopped", "Can’t carry on yet", "h"],
  ["App stores", "Coming soon", "Apple, Google Play, F-Droid and more", "l"],
  ["Windows and Linux", "Early Windows app, Linux command line only", "Full apps for both", "l"],
  ["Oldest iPhone and Mac systems", "iOS 18, macOS 15", "iOS 13, macOS 11", "l"],
  ["Languages", "33", "More than 50", "l"],
  ["Track record", "Version 0.1.1, new", "Years of everyday use", "l"],
  ["Files, folders, photos and text", "Yes", "Yes"],
  ["Several devices at once", "Yes", "Yes"],
  ["Web link with a PIN", "Yes", "Yes"],
  ["Accept only some files", "Yes", "Yes"],
  ["Price and account", "Free, open source, no account", "Free, open source, no account"],
];

const SECURITY = [
  ["Encryption between apps", "Always on, can’t be turned off", "On, but can be turned off", "h"],
  ["Damaged or changed files", "Every file is checked when it arrives", "Checked only if the sender turns it on", "h"],
  ["What outside servers can see", "Your device ID and IP address, never your files. Nothing with “Local network only” on", "Nothing, because it uses none", "l"],
  ["Looked at by others", "Not yet", "10 published security reports, all fixed", "l"],
  ["Asks before receiving", "Yes, unless you turn it off", "Yes, unless you turn it off"],
  ["Knowing a device again", "By its key", "By its certificate, for favorites"],
  ["Making sure it’s the right one", "Scan the code on its screen", "Compare symbols on both screens"],
  ["Guessing a PIN", "Blocked for a minute after 5 wrong tries", "Blocked after 3 wrong tries"],
  ["Web links", "Encryption is optional", "Encryption is optional"],
];

const ALL = [...FEATURES, ...SECURITY];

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

const Table = ({ title, rows }) => (
  <table>
    <caption>{title}<span className="sr">: Hopdrop and LocalSend side by side. The app that is ahead is marked.</span></caption>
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
);

export default function Compare() {
  const [view, setView] = useState("all");
  const test = VIEWS.find(([id]) => id === view)[2];
  const pick = (rows) => rows.filter((row) => test(row[3]));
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
            {label} <small>{ALL.filter((row) => match(row[3])).length}</small>
          </button>
        ))}
      </div>
      <Table title="Features" rows={pick(FEATURES)} />
      <Table title="Security" rows={pick(SECURITY)} />
      <p className="compare-note">
        <i aria-hidden="true" /> marks who is ahead. Checked on December 27, 2026 against LocalSend 1.19.2, using{" "}
        <a href="https://github.com/localsend/localsend">its public code</a> and{" "}
        <a href="https://github.com/localsend/localsend/security/advisories">security reports</a>. LocalSend is a separate project and has
        no part in Hopdrop.
      </p>
    </section>
  );
}
