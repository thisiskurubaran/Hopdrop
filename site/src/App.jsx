import Hero from "./Hero.jsx";
import { Belt, Pledge } from "./Loud.jsx";
import How from "./How.jsx";
import Resume from "./Resume.jsx";
import { Privacy, Source, Things, Where } from "./Rest.jsx";

export default function App() {
  return (
    <main id="main">
      <Hero />
      <Pledge />
      <How />
      <Resume />
      <Belt />
      <Things />
      <Privacy />
      <Where />
      <Source />
    </main>
  );
}
