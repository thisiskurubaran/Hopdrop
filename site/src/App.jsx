import Hero from "./Hero.jsx";
import Compare from "./Compare.jsx";
import { Pledge } from "./Loud.jsx";
import How from "./How.jsx";
import Resume from "./Resume.jsx";
import Source from "./Source.jsx";
import { Privacy, Things, Where } from "./Rest.jsx";

export default function App() {
  return (
    <main id="main">
      <Hero />
      <Pledge />
      <How />
      <Resume />
      <Things />
      <Compare />
      <Privacy />
      <Where />
      <Source />
    </main>
  );
}
