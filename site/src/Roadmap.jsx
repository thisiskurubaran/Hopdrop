import { useEffect, useRef } from "react";
import { gsap } from "./hop.js";

// [when, version, features, security]
const PLANS = [
  ["January 2027", "0.1", ["Release on Google Play and the App Store"], []],
  ["January to March 2027", "0.2", [
    "Find nearby devices on iPhone and iPad (needs Apple’s permission)",
    "Mac download that opens without a warning",
    "Look at photos and files before accepting",
  ], [
    "Keep the device’s secret key in the system’s protected storage",
    "Compare a short code on both screens to be sure it’s the right device",
    "Block a device",
  ]],
  ["April to June 2027", "0.3", [
    "Tested Windows app with an installer",
    "Several transfers at once",
    "Send again to the same device with one tap",
    "Home screen widget and Quick Settings tile",
  ], [
    "Lock the app with a fingerprint, face or PIN",
    "Web links that close after a set time or number of downloads",
    "Automatic checks for known security holes in the parts Hopdrop uses",
  ]],
  ["July to September 2027", "0.4", [
    "Receive on a phone while Hopdrop is closed",
    "Continue browser uploads that were cut off",
    "Choose a folder for each device or file type",
  ], ["Check browser uploads for damage, as transfers between apps already are"]],
  ["October to December 2027", "1.0", [
    "Translations checked by native speakers",
    "Shared clipboard between your own devices",
  ], ["Security review by an outside expert, with the results published"]],
  ["No date yet", null, ["Keep a folder in sync between your own devices", "Send to a group of devices you saved"], []],
];

const Plans = ({ title, list }) => list.length > 0 && (
  <div>
    <h4>{title}</h4>
    <ul>{list.map((plan) => <li key={plan}>{plan}</li>)}</ul>
  </div>
);

/** The drop hops from version to version while the page is scrolled. */
export default function Roadmap() {
  const root = useRef(null);
  useEffect(() => {
    const media = gsap.matchMedia();
    media.add("(prefers-reduced-motion: no-preference)", () => {
      const list = root.current;
      const drop = list.querySelector(".drop");
      const trail = list.querySelector(".trail");
      const steps = [...list.querySelectorAll(".plan")];
      list.classList.add("moves");
      const hop = (self) => {
        // Measured each time, because the text can wrap differently.
        const stops = steps.map((step) => step.offsetTop);
        const y = self.progress * stops.at(-1);
        const i = Math.max(0, stops.findLastIndex((stop) => stop <= y + 1));
        const long = (stops[i + 1] ?? stops[i]) - stops[i];
        const t = long ? (y - stops[i]) / long : 0;
        gsap.set(drop, { y, x: Math.sin(Math.min(1, t) * Math.PI) * Math.min(34, list.clientWidth * 0.03) });
        gsap.set(trail, { scaleY: (y + 25) / list.clientHeight });
        steps.forEach((step, at) => step.classList.toggle("reached", at <= i));
      };
      gsap.timeline({
        scrollTrigger: { trigger: list, start: "top 55%", end: "bottom 65%", onUpdate: hop, onRefresh: hop },
      });
      return () => {
        list.classList.remove("moves");
        steps.forEach((step) => step.classList.remove("reached"));
      };
    });
    return () => media.revert();
  }, []);
  return (
    <section className="roadmap" id="roadmap">
      <div className="roadmap-head">
        <h2>What comes next</h2>
        <p>The plan for 2027, with new features and more security. Plans can change, and so can the dates.</p>
      </div>
      <div className="plans" ref={root}>
        <i className="trail" aria-hidden="true" />
        <i className="drop" aria-hidden="true" />
        <ol>
          {PLANS.map(([when, version, features, security]) => (
            <li className="plan" key={when}>
              <div className="plan-when">
                <h3>{version ?? "Exploring"}</h3>
                <p>{when}</p>
              </div>
              <Plans title="Features" list={features} />
              <Plans title="Security" list={security} />
            </li>
          ))}
        </ol>
      </div>
    </section>
  );
}
