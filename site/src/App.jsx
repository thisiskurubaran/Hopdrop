import Hero from "./Hero.jsx";
import Compare from "./Compare.jsx";
import { Pledge } from "./Loud.jsx";
import How from "./How.jsx";
import Inside from "./Inside.jsx";
import Resume from "./Resume.jsx";
import Roadmap from "./Roadmap.jsx";
import Screens from "./Screens.jsx";
import Source from "./Source.jsx";
import { Privacy, Things, Where } from "./Rest.jsx";

export default function App() {
  return (
    <main id="main">
      <Hero />
      <Pledge />
      <How />
      <Resume />
      <Screens />
      <Things />
      <Compare />
      <Inside />
      <Privacy />
      <Where />
      <Roadmap />
      <Source />
    </main>
  );
}
