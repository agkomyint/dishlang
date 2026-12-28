import TempChart from "./components/TempChart";
import TasteBars from "./components/TasteBars";
import { DEMAND } from "@/lib/data";

const CAPABILITIES = [
  {
    tag: "Units",
    title: "Every number carries a dimension",
    body: "A temperature cannot be added to a mass. heat(pan, power: 20 °C) does not compile, because the checker knows Power is not Temperature.",
    note: "Rejected before anything is cooked.",
  },
  {
    tag: "Safety",
    title: "USDA limits are type rules",
    body: "Poultry must reach 74 °C. Ground meat 71 °C. Eggs 71 °C. Whole cuts 63 °C plus a three-minute rest. Serving below is a build failure.",
    note: "Source: USDA FSIS, in the checker.",
  },
  {
    tag: "Chemistry",
    title: "Incompatibilities, not folklore",
    body: "Bromelain in fresh pineapple digests gelatin, so the jelly never sets. Heat the fruit above 70 °C and the enzyme denatures — the conflict disappears.",
    note: "Shrimp + vitamin C is a myth and is not encoded.",
  },
  {
    tag: "Appliances",
    title: "Vessels declare what they can do",
    body: "A pan conducts. An oven holds a temperature. A pot holds water. You cannot sear in an oven, and the checker says so before you try.",
    note: "The capability list is the device contract.",
  },
  {
    tag: "Publishing",
    title: "One file, six outputs",
    body: "The same recipe becomes terminal instructions, a simulation timeline, a taste profile, a publishable page, and a purchase order.",
    note: "The .dish file is the source of truth.",
  },
  {
    tag: "Scale",
    title: "Demand derived from intent",
    body: "Multiply the recipe by covers and you get a bill of materials, not a forecast. Every inventory system guesses from history; this one knows.",
    note: "dish plan soup.dish --covers 120",
  },
];

export default function Home() {
  return (
    <main className="page">
      <nav className="nav">
        <span className="mark">DISH</span>
        <span className="links">
          <a href="#capabilities">Capabilities</a>
          <a href="#limits">Limits</a>
          <a href="https://github.com/agkomyint/dishlang">Source</a>
        </span>
      </nav>

      {/* ------------------------------------------------------------ hero */}
      <header className="hero">
        <p className="eyebrow">A language for executable recipes</p>
        <h1>
          A recipe that states its intent can be <em>checked</em> before it is cooked.
        </h1>
        <p className="lede">
          Dish compiles recipes. It type-checks units, enforces USDA safe temperatures,
          simulates heat and moisture, and renders the same file as a page, a timeline, or a
          purchase order.
        </p>
        <div className="actions">
          <a className="btn" href="https://github.com/agkomyint/dishlang">
            Read the source
          </a>
          <a
            className="btn ghost"
            href="https://github.com/agkomyint/dishlang/blob/main/docs/language.md"
          >
            Language reference
          </a>
        </div>
      </header>

      {/* ---------------------------------------------------------- check */}
      <section id="check">
        <div className="sec-head">
          <div className="sec-num">01</div>
          <div>
            <h2>The whole idea in one command</h2>
            <p className="sec-sub">
              A chicken thigh, written properly. Change the 74 to 60 and the recipe stops
              compiling.
            </p>
          </div>
        </div>
        <div className="body">
          <div />
          <div className="chart-wrap">
            <pre>
              <span className="c"># roast-chicken.dish</span>
              {"\n"}
              <span className="k">recipe</span> RoastChicken {"{"}
              {"\n"}  <span className="k">serves</span> 4{"\n"}
              {"\n"}  <span className="k">ingredient</span> chicken: <span className="t">Poultry</span> ={" "}
              <span className="n">900</span> g{"\n"}  <span className="k">ingredient</span> oven:{" "}
              <span className="t">Vessel</span> [temperature_control]{"\n"}
              {"\n"}  <span className="k">step</span> roast {"{"}
              {"\n"}    hold_at(oven, at: <span className="n">200</span> °C, for:{" "}
              <span className="n">45</span> min){"\n"}    wait(until: <span className="n">74</span>{" "}
              °C){"\n"}  {"}"}
              {"\n"}
              {"\n"}  <span className="k">serve</span> chicken{"\n"}
              {"}"}
            </pre>
            <pre>
              <span className="dim">$ dish check unsafe-chicken.dish</span>
              {"\n"}
              <span className="e">
                error (line 5): `chicken` (Poultry) must reach 74 °C,{"\n"}
                but this recipe only guarantees 60 °C — USDA: poultry{"\n"}
                165 °F / 74 °C, all parts. Add `wait(until: 74 °C)`.
              </span>
            </pre>
          </div>
        </div>
      </section>

      {/* --------------------------------------------------- capabilities */}
      <section id="capabilities">
        <div className="sec-head">
          <div className="sec-num">02</div>
          <div>
            <h2>What it actually does</h2>
            <p className="sec-sub">
              Six checks and outputs, all running today. Each one fails loudly rather than
              guessing.
            </p>
          </div>
        </div>
        <div className="body">
          <div />
          <div className="grid">
            {CAPABILITIES.map((c) => (
              <article className="card" key={c.tag}>
                <h3>{c.tag}</h3>
                <p>
                  <strong>{c.title}.</strong> {c.body}
                </p>
                <p>{c.note}</p>
              </article>
            ))}
          </div>
        </div>
      </section>

      {/* ------------------------------------------------------ physics */}
      <section id="physics">
        <div className="sec-head">
          <div className="sec-num">03</div>
          <div>
            <h2>The physics is a solver, not a placeholder</h2>
            <p className="sec-sub">
              A one-dimensional conduction model: twelve nodes from surface to core, Fourier
              heat flow between them, evaporation above 100 °C, Maillard accumulation above
              140 °C. Thickness follows from mass, so a roast heats slower than a cutlet.
            </p>
          </div>
        </div>
        <div className="body">
          <div />
          <div className="chart-wrap">
            <TempChart />
            <div className="chart-cap">
              <div className="legend">
                <span>
                  <i style={{ background: "var(--faint)" }} /> pan
                </span>
                <span>
                  <i style={{ background: "var(--ember)" }} /> surface
                </span>
                <span>
                  <i style={{ background: "var(--blue)" }} /> core
                </span>
              </div>
              <span>core 57.2 °C at 340 s · browning 0.31</span>
            </div>
          </div>
        </div>
      </section>

      {/* -------------------------------------------------------- taste */}
      <section id="taste">
        <div className="sec-head">
          <div className="sec-num">04</div>
          <div>
            <h2>It computes a taste profile</h2>
            <p className="sec-sub">
              You cannot derive flavour from physics. But nine numbers can be computed from
              state the simulation already tracks, and then asserted on. Tenderness is three
              proteins: myosin at 40–52 °C, collagen above 70 °C over hours, actin above 73 °C.
            </p>
          </div>
        </div>
        <div className="body">
          <div />
          <div className="chart-wrap">
            <div className="chart-frame">
              <TasteBars />
              <div className="chart-cap">
                <span>sear-steak.dish · verdict: balanced</span>
                <span>proxies, not perception</span>
              </div>
            </div>
            <pre>
              <span className="dim">$ dish test sear-steak.dish</span>
              {"\n"}
              <span className="o">pass</span>  juiciness   at_least 0.70   actual 0.83
              {"\n"}
              <span className="o">pass</span>  tenderness  at_least 0.60   actual 0.70
              {"\n"}
              <span className="o">pass</span>  saltiness   at_least 0.60   actual 0.84
              {"\n"}
              <span className="dim">all expectations met.</span>
            </pre>
          </div>
        </div>
      </section>

      {/* ------------------------------------------------------- outputs */}
      <section id="outputs">
        <div className="sec-head">
          <div className="sec-num">05</div>
          <div>
            <h2>One file, six outputs</h2>
            <p className="sec-sub">
              The .dish file is the source of truth. Everything else is a rendering of it, so
              the published page and the tested recipe cannot drift apart.
            </p>
          </div>
        </div>
        <div className="body">
          <div />
          <div className="chart-wrap">
            <pre>
              <span className="dim">$</span> dish check  soup.dish{"                 "}
              <span className="c"># units, safety, conflicts, appliances</span>
              {"\n"}
              <span className="dim">$</span> dish test   soup.dish{"                 "}
              <span className="c"># run the sim, check the assertions</span>
              {"\n"}
              <span className="dim">$</span> dish run    soup.dish --driver print{" "}
              <span className="c"># numbered instructions</span>
              {"\n"}
              <span className="dim">$</span> dish run    soup.dish --driver sim{"   "}
              <span className="c"># timeline + taste profile</span>
              {"\n"}
              <span className="dim">$</span> dish render soup.dish --format html{" "}
              <span className="c"># a publishable page</span>
              {"\n"}
              <span className="dim">$</span> dish plan   soup.dish --covers 120{"  "}
              <span className="c"># a purchase order</span>
            </pre>
          </div>
        </div>
      </section>

      {/* -------------------------------------------------------- demand */}
      <section id="demand">
        <div className="sec-head">
          <div className="sec-num">06</div>
          <div>
            <h2>Demand derived from intent</h2>
            <p className="sec-sub">
              Every inventory system in hospitality forecasts from history — last week you
              used X, so this week probably X. Dish knows what the recipe is made of. That is
              a bill of materials, not a guess.
            </p>
          </div>
        </div>
        <div className="body">
          <div />
          <div className="chart-wrap">
            <pre>
              <span className="dim">$ dish plan tomato-soup.dish jollof-rice.dish greek-salad.dish --covers 120</span>
              {"\n\n"}
              {"  "}item{"                     "}quantity{"\n"}
              {"  "}--------------------{" "}------------{"\n"}
              {DEMAND.map((d) => (
                <span key={d.item}>
                  {"  "}
                  {d.item.padEnd(20, " ")}
                  {" "}
                  {d.qty.padStart(12, " ")}
                  {"\n"}
                </span>
              ))}
              {"\n"}
              <span className="dim">  7 line(s) to procure.</span>
            </pre>
            <p className="quote">
              No other system in a small kitchen has that number, because no other system
              knows what the recipe is made of.
            </p>
          </div>
        </div>
      </section>

      {/* -------------------------------------------------------- limits */}
      <section id="limits">
        <div className="sec-head">
          <div className="sec-num">07</div>
          <div>
            <h2>What it does not do</h2>
            <p className="sec-sub">
              Listed here so nobody trusts it further than it deserves. A wrong checker is
              worse than no checker.
            </p>
          </div>
        </div>
        <div className="body">
          <div />
          <div className="limits">
            <ul>
              <li>
                <b>It cannot taste.</b> Flavour, seasoning balance and texture are not
                derivable from heat and moisture. The nine numbers are proxies.
              </li>
              <li>
                <b>The physics is uncalibrated.</b> Literature properties, an empirical shape
                factor, and no thermocouple has ever touched this model.
              </li>
              <li>
                <b>Peak temperature only for safety.</b> Real pasteurisation is
                time-at-temperature, so sous-vide is modelled conservatively and wrongly.
              </li>
            </ul>
            <ul>
              <li>
                <b>No sub-recipes yet.</b> Cooking is linear, so composition would be inlining
                with parameters — no recursion, no returns.
              </li>
              <li>
                <b>No cooling rule at scale.</b> The FDA two-stage cooling curve is not
                modelled, which is the first thing that breaks in a 200 L batch.
              </li>
              <li>
                <b>Home cooks will not author this.</b> The value is verification and
                publishing; it needs an import path before anyone who is not a programmer
                writes a .dish file.
              </li>
            </ul>
          </div>
        </div>
      </section>

      <footer>
        <span>Dish · v0.1 · 26 tests</span>
        <span>
          <a href="https://github.com/agkomyint/dishlang">github.com/agkomyint/dishlang</a>
        </span>
      </footer>
    </main>
  );
}
