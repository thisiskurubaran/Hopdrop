import Hero from "./Hero.jsx";
import Compare from "./Compare.jsx";
import How from "./How.jsx";
import Inside from "./Inside.jsx";
import Resume from "./Resume.jsx";
import Roadmap from "./Roadmap.jsx";
import Screens from "./Screens.jsx";
import Source from "./Source.jsx";
import { Privacy, Things } from "./Rest.jsx";

export default function App() {
  return (
    <main id="main">
      <Hero />
      <How />
      <Resume />
      <Screens />
      <Things />
      <Compare />
      <Inside />
      <Privacy />
      <Roadmap />
      <Source />
    </main>
  );
}
