import Hero from "./Hero.jsx";
import How from "./How.jsx";
import Resume from "./Resume.jsx";
import { Privacy, Source, Things, Where } from "./Rest.jsx";

export default function App() {
  return (
    <main id="main">
      <Hero />
      <How />
      <Resume />
      <Things />
      <Privacy />
      <Where />
      <Source />
    </main>
  );
}
