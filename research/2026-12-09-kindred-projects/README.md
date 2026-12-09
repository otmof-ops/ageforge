# Kindred projects: what else is built like Ageforge, and what to take from it

A survey of the projects that can be set beside Ageforge. It started from two named projects, The Bibites and Planetary
Life, and widened to every family of project that shares something with it: 401 projects in twelve families, 225 of them
read in depth. "Checked" means each project's entry was read again against the sources it cites: 131 entries stood as
written, 261 were corrected and 9 were not checked. None was dropped. Of the 361 ideas collected, 40 became candidates.
24 of them were judged twice: once against the code (what already exists, what it would cost, whether it changes worlds)
and once by a second reading that argued against it. The other 16 are ranked on their description alone. Not checked:
those 16 candidates, the 9 unchecked entries, the wildlife-migration issue in item 10, 25 projects that were named but
never researched, and anything a closed or unreleased game claims beyond its own pages. A project's name links to the
family file that holds its primary sources. Where a direct address was recorded, the link goes there instead.

## 1. The short version

1. **One house on 41 of 49 thrones is invisible to Ageforge's own measures.** `core/src/metrics.rs` (lines 105-110)
   counts thrones by how a house began, so neither metrics.json, the calibration book nor `ageforge stats` can see the
   outcome. Every long-running game in the [dynasty and strategy family](04-dynasty-and-strategy.md) fights the same
   late snowball, and the [historical record](06-history-as-science.md) shows that concentration of power is real but
   brief. The first change is a yardstick: throne share by dynasty root, weighted by people and towns, with a tally of
   how each crown was won.
2. **What drives it is not yet measured.** The 41-of-49 result comes from one 617-year world, where the effective sample
   is one lineage, and nobody has checked whether the pattern recurs on the 12-seed panel. Four rules could feed the
   leading house; the provenance tally will show which:
   - a newborn takes the house of whichever parent has more prestige (dynasty.rs:320-322);
   - partition heirs keep their house;
   - pool() sorts candidates by prestige;
   - claim_score adds prestige with no cap.

   PORT.md:2011 already blames partition, and the chronicles show the dominant house also gaining thrones by other
   routes. A cap per house in the manner of [Civilization VII's Settlement Limit](04-dynasty-and-strategy.md) was
   rejected. crown() already folds a second crown into the first realm, and that realm then pays its own limits.
3. **A dead language-model seat can look healthy, or disappear without a word.** claude_agent.py answers most failures
   (a missing package, API errors, refusals, unreadable output) with empty orders, and agents.rs:442 resets the miss
   count on any answer. A missing key instead crashes the program on an uncaught TypeError at the first turn (the "no
   credentials" branch at line 349 never fires), and the seat is paused silently after three restarts. Which path the
   original incident took has not been established. [Tank Royale, AIWolf and CivRealm](08-arenas-and-environments.md)
   all make a failed agent loud. Two fixes cover the two paths without touching replay: fatal exits and an error field
   for the empty-orders path, and a stderr line in headless runs for the silent-pause path.
4. **Among history generators and life sims, none replays every outside act.** Ageforge replays god acts and seat orders
   byte for byte. Lockstep RTS engines ([Factorio, Supreme Commander, Age of Empires](11-engineering.md)) do the same
   for player inputs, and Ageforge borrows their checks. The closest generator, [Veridian
   Contraption](03-history-generators.md), promises byte-identical save and load, and [The Bibites](01-the-bibites.md)
   is not deterministic at all. Off one platform, though, the promise is unproven. Core makes 108 calls in 33 files to
   the ten methods it uses whose precision Rust leaves unspecified (exp, ln, ln_1p, powf, powi, sin, cos, atan2, hypot
   and to_degrees; see section 8), its tests run only on ubuntu-24.04, and [Rust's
   documentation](https://doc.rust-lang.org/std/primitive.f64.html) says those results vary by platform and version.
5. **Measure before changing rules.** 13 of the 24 judged candidates were refuted as written, mostly by code facts the
   proposals had missed:
   - the opinion explainer already exists twice;
   - the map round trip and the indexed PNG export are already built in the world-settings pull request
     ([#102](https://github.com/otmof-ops/ageforge/pull/102), rules 45);
   - phase_times is already skipped by the snapshot;
   - mind_on_reign runs once, at coronation, not every year.
6. **The world-settings record is settled the way the settings family learnt to settle it.** Every long-lived game in
   the [settings family](10-settings-and-maps.md) was hurt at some point by a record that named presets, reset bad
   values or let a default drift. The world-settings pull request (rules 45) takes the lessons:
   - a plain world writes no settings, and its snapshot tag is byte-identical to before, so existing worlds still open;
   - an unknown key or value is refused, never reset, and a preset is stored as its values, never by its name;
   - no setting changes after the founding (a run that names other settings does not resume the world), while the
     whole-life limits are read every year from their fixed value;
   - the settings and the checksum of a drawn land are bound into the snapshot tag;
   - the record holds only the values that differ from the plain world's, so a default is part of the rules and changing
     one needs a rules bump;
   - a test holds a literal record of all eighteen settings, so a renamed key fails there before it locks a world out.

   What remains is player-facing: a shareable setup code in [Factorio's](10-settings-and-maps.md) shape and the number
   shown beside every word.
7. **A seat handed to an heir keeps the dead parent's context.** Two plain bugs: the immersive system prompt still opens
   "You are" with the dead parent's name (claude_agent.py:172, 339), and told_back carries the parent's outcomes forward
   (agents.rs:388). Whether the private journal crosses the death is a design choice (decision 6): for non-immersive
   seats, carrying it over is the intended dynasty play. Every game in the [living-worlds
   family](12-living-worlds-and-lives.md) that passes play down a line decides on purpose what crosses the death.
8. **Story sifting depends on the record more than on the wording.** Every working sifter in the [narrative
   family](05-narrative-and-sifting.md) runs over structured events with actors and causes. Ageforge already keeps typed
   tables (war_log, battles_fought, calamity_log, dungeon_log and others), but its chronicle lines carry only a coarse
   kind tag and are not linked to them. The fix is an annotation written beside each line, not prose rendered from
   records, and it waits until something is scheduled to read it.
9. **Climate reaches harvests but not wildlife, and it cannot be changed during a run.** In the world-settings pull
   request the Weather word (mild, normal, harsh) sets how hard the weather swings and how often a mountain erupts,
   fixed at the founding for the world's whole life (`eruption_pct`, `weather_pct`). The player cannot steer the long
   climate trend or act on the climate during a run. The planet games ([Planetary Life, SimEarth, The
   Sapling](02-artificial-life.md)) couple climate to life and hand the player climate controls. Two god acts (start an
   age, set off an eruption) and one "Climate: stable, normal, restless" setting are cheap and safe for replay, but they
   do not make climate reach wildlife. Wildlife responding through tolerances would, and it changes every world (Later).
10. **Possible issue, not judged: wildlife migration treats every coast as a sink.** In ecology.rs, line 216 sets every
    region a species cannot live in to zero, and line 218 averages those zeros into the neighbours, so stock can leak at
    every coastline, at the map's edge or not. The edge wrap at line 204 is deliberate ("the map wraps, as np.roll") and
    keeps parity with the Python original that reference_check.py compares against; since the generator and the import
    both force a sea rim, the wrap mostly links sea to sea. This turned up during the comparison with [ecology
    models](09-economy-ecology-disease.md) and has not been checked against a run. Any fix changes every world and needs
    a rules bump, so it sits in Next, to be judged with `stats --spread`.
11. **A latent bug turned up while ranking.** duke_opinion (titles.rs:459-477) draws op_bias, and a charter raises it by
    15 (line 646), but nothing ever reads it, so charters never calm dukes. The fix changes outcomes and belongs in the
    balance batch.

## 2. The two named projects

### The Bibites

[The Bibites](01-the-bibites.md) is an artificial-life sandbox that has been public for nine years and has been in Steam
Early Access since 4 March 2025 (95% positive of 230 reviews when read).
- **Creatures.** Each carries a neural network grown from a near-empty NEAT-like graph. Networks are inherited with
  mutation, and only survival selects them; there is no fitness function.
- **Tracking.** Species are detected automatically and followed with lineage trees, and statistics are compressed
  logarithmically so long runs stay readable.
- **The player** watches, edits and spawns.
- **Recent versions.** 0.6.2 (June 2025) added Steam Workshop sharing and measures speciation by relative weight
  distance. 0.6.3 (February 2026) added settings animators: one curve multiplies many settings around their own bases,
  which is how the game makes seasons.

It does four things Ageforge does not: brains whose structure evolves, automatic species with lineage views, settings
that change during a run, and shared creatures and scenarios. The one thing it cannot do is replay. It "is not
deterministic", and its second official tournament (December 2026) published per-minute autosaves rather than seeds.

Little transfers now. Lineage and species views wait until worlds keep many independent houses; settings animators wait
on decision 4. Its maker removed viruses as "broken, unpopular, and boring", one data point for keeping systems readable
in the books, not a rule. Two other lessons from its history: speed must not change outcomes, and a fixed set of senses
becomes the ceiling on what creatures can learn.

What to take:
- **Not doctrine schools.** The proposal to group house minds into schools by Mlp::distance was refuted: each house has
  exactly one mind, so a dominant house is a dominant doctrine by construction. Throne share by doctrine lineage root
  ships inside the concentration rows, which rest on the [history family's](06-history-as-science.md) work (Gavrilets,
  Turchin).
- **Settings animators, not ranked.** Piecewise-linear curves stored in the world record would fit Ageforge, but only if
  settings are allowed to change mid-history. That depends on decision 4 (section 7).
- **Deterministic tournaments for seats.** Replay makes these possible in Ageforge, where The Bibites cannot have them.
  This is the seat benchmark in Later.
- **Not heritable mutation rates.** No published source confirms that the Bibites rate genes mutate themselves.

Besides replay, Ageforge is ahead in four ways. explain.rs says in words how far a doctrine has drifted and why a mind
leans as it does, where [The Bibites](01-the-bibites.md) shows node diagrams and a compare view. Ageforge runs networks
that learn (ambition minds, guilds) beside networks that are only inherited. It sets each world's numbers beside
pre-modern ranges, where The Bibites has statistics panels with no outside reference. And DRIFT_PULL keeps doctrines
from spreading without limit, with no fitness function.

### Planetary Life

[Planetary Life](02-artificial-life.md) (Sotenbox) entered Early Access on 15 August 2025 (per its Steam page; see
section 8), covering the stages from cell to creature.
- **The player** sets planetary levers directly (volcanism, rainfall, atmosphere), builds organisms from cells, and acts
  as a god whose powers include destruction.
- **Life** answers the climate through tolerance ranges.
- **Civilisation** is in progress: a Civilizations update has had six devlogs (October 2025 to August 2026) but has not
  reached Early Access.
- **No record, replay or calibration** has been published ([economy and ecology family](09-economy-ecology-disease.md)).

What it does that Ageforge does not: the player can change the climate during a run, and wildlife responds to it.
Ageforge's climate has geography, warm and cold ages, eruptions and regional sensitivities, and in the world-settings
pull request its weather swing and eruption frequency can be set at the founding, but the climate cannot be changed
mid-run and it reaches only harvests.

Where Ageforge is ahead:
- Reviewers complain that Planetary Life's "predators just eat everything to extinction" ([02](02-artificial-life.md)).
  Ageforge caps any prey's yearly loss at two-fifths of its population.
- Its civilisation devlogs describe production with a one-way link to nature. Ageforge couples land and wildlife both
  ways.
- Its civilisation layer is unreleased and far thinner than Ageforge's realms.

What to take: two climate god acts (Next), a climate-drift setting (Next), and wildlife that responds to climate through
tolerances, one of the cheapest borrowings the [artificial-life family](02-artificial-life.md) names (Later, not judged;
it changes every world).

## 3. Where Ageforge stands

**What nothing else surveyed does:**
- Among history generators and life sims, it alone replays every outside act, god acts and seat orders included, byte
  for byte, and proves it with `verify`. Lockstep RTS engines ([Factorio, Supreme Commander, Age of
  Empires](11-engineering.md)) do the same for player inputs, and Ageforge borrows their checks.
- It writes a calibration report against pre-modern history for every world, with minimum sample sizes, and a test pools
  twelve seeded worlds, weighted by sample, and holds them inside the demographic bands.
- House policy evolves as inherited networks under selection, with many lineages in one shared world. [Sims and Digital
  Red Queen](02-artificial-life.md) list that setup as future work, and [JaxLife](02-artificial-life.md), the nearest
  match, has no replay or calibration.
- Any JSON-lines program, a language model included, can take a seat, with an immersive view, a private journal and
  passage to an heir.
- Rule changes are judged against chaotic drift with nudged worlds (`stats --spread`). [Stellaris](11-engineering.md)
  says differences between versions prevent it from comparing runs directly.
- Works of art record real events and keep their own history of copies and loss.

**What others do that Ageforge lacks:**
- chronicle lines linked to typed records ([Dwarf Fortress, Felt](03-history-generators.md)); Ageforge's typed tables
  exist but no line points to them;
- a brake on one house across realms ([EU4 coalitions, CK3 House Unity, Imperator's disloyal-power
  share](04-dynasty-and-strategy.md)); a single realm already has domain and vassal limits, overstretch autonomy and
  frays at moments of weakness;
- rivers ([03](03-history-generators.md)); moisture already travels along westerly and easterly bands with a mountain
  rain shadow;
- loud seat failure, a per-seat ledger and seeded scenarios ([08](08-arenas-and-environments.md));
- keyed random streams for each system, and proof that replay holds across platforms ([11](11-engineering.md)); the
  minds already draw from their own stream, and each townsperson has a keyed generator;
- a shareable setup code ([10](10-settings-and-maps.md));
- climate that reaches wildlife and can be changed during a run ([02](02-artificial-life.md));
- seat choices drawn from the situation rather than a fixed menu (38 acts at 3 a year), and a verdict on a reign
  ([12](12-living-worlds-and-lives.md));
- rewind and branching timelines ([khalidibnwalid map-generator](03-history-generators.md)).

| Family | Closest projects | Shares | Ageforge lacks |
|---|---|---|---|
| [The Bibites](01-the-bibites.md) | The Bibites, ALIEN, ASAL | Inherited networks changed by mutation and selected by survival; a god player; long-run statistics | Species and lineage views; settings that change during a run |
| [Artificial life and planets](02-artificial-life.md) | WorldBox, Planetary Life, Thrive, JaxLife | God sandbox; climate; networks inherited with noise and never learnt | Climate reaching wildlife; climate changed during a run; confirming a new breed before announcing it |
| [History generators](03-history-generators.md) | Veridian Contraption, khalidibnwalid map-generator, Fantasy Map Simulator, Dwarf Fortress | Rust, terminal and a determinism gate (Veridian); yearly history with dynasties, vassals and a chronicle | Chronicle lines linked to typed events; rivers; rewind; omens; heightmap import |
| [Dynasty and strategy](04-dynasty-and-strategy.md) | Crusader Kings III, Old World, Imperator: Rome, Dynasty Chronicles | Traits, houses, regencies, factions, plots; a yearly action budget | Brakes on one house across realms; regent as a separate actor; revolt by share of power; heir choice |
| [Narrative and sifting](05-narrative-and-sifting.md) | Chroniqueur, Ledger of Ages, Talk of the Town, Caves of Qud | A long-run chronicle read for stories | Explicit cause links; open threads; arcs; an end-of-run story |
| [History as science](06-history-as-science.md) | Turchin et al. 2013, Gavrilets et al. 2010, SOCSIM, Artificial Anasazi | Polities on a map scored against history; seeded kin microsimulation | Largest polity's share over time; ablation discipline; kin counts |
| [Model agents](07-model-agents.md) | Vox Deorum and CivBench, Concordia, CivAgent, Project Sid | A model leans a ruler over rule-driven play; the engine checks legality | Seat health; cost ledger; commitment tracking; consolidated memory; baselines |
| [Arenas](08-arenas-and-environments.md) | Neural MMO, CivRealm, Concordia, AI Diplomacy | Outside agents in a persistent world through a language interface | Ready handshake; seat scores; sandboxing; scenarios |
| [Economy, ecology, disease](09-economy-ecology-disease.md) | Planetary Life, Majesty, Black & White, Victoria 3 | Heroes drawn by bounties; class-driven markets on a network | Climate to wildlife; prices that see the coin stock; jobs chosen by profit; player bounties |
| [Settings and maps](10-settings-and-maps.md) | Azgaar's FMG, Freeciv, Cataclysm: DDA, Age of Wonders 4 | Image-to-terrain import; typed settings with bounds and a change class | Setup code; numbers beside words; key alias table; a layer for starting seats |
| [Engineering](11-engineering.md) | Crusader Kings III, Stellaris, Veloren rtsim, Dwarf Fortress | Commoners held as aggregates; fixed-seed speed method; Rust id-indexed tables | Keyed per-system random streams; cross-platform proof; published phase timings; a divergence locator |
| [Living worlds](12-living-worlds-and-lives.md) | The Scroll of Taiwu, DF adventure mode, Bannerlord, King of Dragon Pass | One person in a world that runs without them; play passing down a line | Deliberate inheritance; local rumour that ages; choices drawn from the situation; a verdict on a reign |

## 4. The field, family by family

**[The Bibites](01-the-bibites.md).** Nine years in public with inherited, mutated networks selected only by survival.
Its maker's account: viruses were removed as unreadable and unpopular, speed must not change outcomes, and a fixed set
of senses becomes the ceiling. Its display and settings tools could transfer later; its lack of replay is where Ageforge
leads.

**[Artificial life, evolution and planet sandboxes](02-artificial-life.md).** Evolving populations converge on one
winner unless something resists it: Gene Pool's dominant pool, Sims's lasting leads, NEAT's need for speciation, DRQ's
behavioural attractor. The family's answer is to measure diversity before rebalancing. The planet games couple climate
to life and give the player climate controls.

**[World and history generators](03-history-generators.md).** The simulation is the easier half; the projects that last
rebuild how history is stored and read. Dwarf Fortress, FMG and GodWright moved to typed events with ids, collections
and causes. Every simulator that ran long enough had to damp a runaway process after release.

**[Dynasty, grand strategy and character simulators](04-dynasty-and-strategy.md).** All of them fight a late-game
snowball, and their makers admit the brakes are soft. The brakes come in three kinds: external (coalitions), internal
(CK3 House Unity, EU5 complacency) and structural (Civilization VII's Settlement Limit). Ageforge has none that acts on
one house across realms. CK3 treats the regent as a separate actor beside a "ceremonial liege".

**[Emergent narrative, story sifting and social simulation](05-narrative-and-sifting.md).** Sifting depends on a
structured record. Rarity works as a ranker within one pattern (Select the Unexpected matched raters 84% of the time)
and fails across a whole world (Chroniqueur returned long, meaningless chains). Language models narrate well and select
badly.

**[Historical dynamics and calibration data](06-history-as-science.md).** Hegemonies happen, dynastic peaks split within
a generation, and most polities last a few centuries. One aggregate fit proves little; ablation, null models and several
patterns at several scales locate a cause. Succession is at the centre of instability in nearly every model and dataset.

**[Language-model societies and players](07-model-agents.md).** A seated model fails without anyone noticing. It drifts
towards agreeable sameness, and its results swing on the harness, the prompt wording and the base model. The projects
that cope put legality in the engine, consolidate memory on a schedule, log every error and its cost, and measure
process over repeated seeded runs.

**[Programmable-agent arenas and learning environments](08-arenas-and-environments.md).** The hard part of seating an
outside program is everything around the decision: a start-up budget separate from the turn budget, failures that are
reported, and short scored scenarios over many seeds. Single scores mislead; Melting Pot's winner was reportedly
hard-coded.

**[Economy, ecology, climate and disease](09-economy-ecology-disease.md).** Markets, food webs and plague stay
believable only when sources, sinks and damping match how agents behave. Ultima Online's money pool emptied under
hoarding, and 15 of the 16 coldest early summers followed eruptions. Ageforge already conserves coin, damps prices and
routes sickness along each year's trade.

**[World settings and player-made maps](10-settings-and-maps.md).** Projects that let players set up or draw a world
converge. They tag each setting with when it acts, store presets as overrides, show the number beside the word, and
admit that a seed alone does not reproduce a world. Imports force a sea edge and keep start positions as a separate
layer.

**[Engineering large reproducible simulations](11-engineering.md).** Long simulations stay fast by changing what they
represent (Stellaris pop groups, CK3 cutting forgettable characters) more than by tuning code. Where they use threads,
they read in parallel and write in a fixed order. Shared random state and transcendental maths are what break
reproducibility.

**[Living worlds entered as one person](12-living-worlds-and-lives.md).** These games put one person or one line into a
world that runs without them. News reaches the person as local rumour that ages (Daggerfall), what passes to an heir is
decided on purpose (Bannerlord, Guild 1410, Taiwu), and each turn offers a few situational choices from a large pool
(King of Dragon Pass).

## 5. What to take

Where the reading against the code and the reading against the proposal gave different efforts, both are shown: the
trimmed shape first, then the proposal as written.

### Now

| Change | From | Where it lands | Effort | Changes default worlds? | Why |
|---|---|---|---|---|---|
| Throne concentration by dynasty root, weighted by people and towns, with a tally of how each crown was won, plus the extended Reign fields (house, lineage, accession age, regency flag, kept-throne) | [Gavrilets et al. 2010, Turchin et al. 2013, Capetian and Habsburg peaks, Cliopatria](06-history-as-science.md); [Galimulator](03-history-generators.md) | metrics.rs beside HouseTable; state.rs crown(); people.rs Reign; books.rs bands; stats.rs | M | No; the save format may change (see Why) | It is the yardstick every balance fix needs. Galton-Watson figures are dropped because they are degenerate under primogeniture. Save format to be chosen: either snapshot fields marked "(since N = default)", with a "counted since year Y" line in calibration.md for worlds opened from older snapshots, or no new state, rebuilt from reigns and chronicle routes, which undercounts long worlds because clear_realm_place drops the reigns of reused realm slots |
| Settings record: a plain world writes no settings and keeps a byte-identical snapshot tag; no setting changes after founding; the record holds the values that differ, bound into the snapshot tag; a literal record pinned by a test | [Freeciv, OpenTTD, RimWorld, Cataclysm: DDA, AoW4](10-settings-and-maps.md) | settings.rs; session.rs base()/read_snapshot(); meta.json | S | No | Done in the world-settings pull request (item 6). The format is fixed when it merges: a later rename needs an alias for the old key, and a changed default needs a rules bump |
| Seat start-up: fatal exits, an error field, a ready message that does not block | [Battlesnake, Halite, AIWolf](08-arenas-and-environments.md); [Inspect AI](11-engineering.md); [AI Diplomacy, Vending-Bench](07-model-agents.md) | claude_agent.py; agents.rs start/consult and line 442; PROTOCOL.md | S | No | Covers the empty-orders path (a missing package, API errors, refusals). Before the PR, reproduce the original incident from its seat log, or recreate both cases (package missing, key missing), and say which path it took. Transient 5xx and 529 errors are logged, not counted as misses; PROTOCOL stays at 1. Each path gets its own test |
| Headless seat reporting: stderr on each failure, one line per seat at the end, opt-in `--fail-on-seat-error` | [CivRealm, Neural MMO, AIWolf](08-arenas-and-environments.md); [Inspect AI](11-engineering.md) | agents.rs Tally; session.rs advance(); main.rs | S trimmed / M as proposed | No | Covers the silent-pause path: a missing key crashes the program, which is restarted three times and paused with nothing on stdout, stderr or the exit code. "The years go on" stays the default |
| Heir handover bug fixes: the immersive system prompt no longer names the dead parent, and told_back no longer carries the parent's outcomes | [Thousand Year Old Vampire](05-narrative-and-sifting.md); [WarAgent, Generative Agents](07-model-agents.md); [Romancing SaGa 2](04-dynasty-and-strategy.md) | agents.rs after_year; claude_agent.py; PROTOCOL.md | S | No | Plain bugs, for the bug batch. Whether the journal is tagged per person and split at a death is decision 6 |
| Regency rows: child accessions, regency length, how minorities end, tyranny split by source, using the extended Reign fields | [CK3 regencies](04-dynasty-and-strategy.md); [English and Scottish regnal lists, Kokkonen and Sundell 2014](06-history-as-science.md) | books.rs beside the murder rows; a per-source counter on Reign | S (fix M) | No (the later fix does); the counter is either a snapshot field or runtime-only and lost on reopen | Charging the regent was refuted: tyranny is read in about 25 places and the child's own traits decide the acts |
| `ageforge run --profile`: per-decade phase times in profile.json, labelled as wall time | [Stellaris DD #410, Factorio CLI, CK3 By God Alone DD #6](11-engineering.md) | engine.rs run_years; main.rs; session.rs | S | No | The speed fixes need it, and the collector already exists. Three phases are not timed yet |
| Cross-platform probe: golden test built for musl; verify names the first year and field that differ; the README's promise qualified ("on the same platform and toolchain") until stage 2 lands | [Rust f64 docs](https://doc.rust-lang.org/std/primitive.f64.html); [Dawson, OpenTTD, Age of Empires](11-engineering.md) | ci.yml; ci-local.sh; snapshot.rs field digests; verify; README.md | S (stage 2 M) | Stage 1 no; stage 2 yes | The README promises bit-for-bit worlds with no platform qualifier. A passing musl probe is not evidence of portability: it can prove a difference, not its absence on macOS, Windows or arm64. Stage 2 lands as its own commit and passes a speed gate: the budget.rs yardstick and the 640 by 360 run time, before and after |
| One opinion walker in core | [Versu, Façade](05-narrative-and-sifting.md); [RimWorld](04-dynasty-and-strategy.md) | opinion.rs; sheet.rs:472; books.rs:909 | S | No | Two copies already drift: the books copy lacks the views term and covers the gap with a residual line |
| Diagonal-only land contacts in the map import report, plus a soft-brush hint above an off-palette threshold | [Paradox map modding, Azgaar's FMG, OpenTTD](10-settings-and-maps.md) | landfile.rs report() | S | No | Done in the world-settings pull request: each such contact splits a painted landmass, so `map check` counts them and names the first, and says what leaves stray colours past one pixel in fifty |
| Bound the length of a seat's output lines (not judged) | [Halite, Screeps](08-arenas-and-environments.md) | agents.rs line reader; voice.rs | S | No | BufReader::lines has no bound, a robustness risk to the game process, which may be mid-write when it is hit |

### Next

| Change | From | Where it lands | Effort | Changes default worlds? | Why |
|---|---|---|---|---|---|
| Recorded ablation switches (partition keeps the house, house at birth by prestige, prestige in pool and claims, marriages, plots, breakaways) over a 12-seed panel | [Turchin et al. 2013, Janssen 2009, pattern-oriented modelling](06-history-as-science.md); [Digital Red Queen](02-artificial-life.md) | dynasty.rs; titles.rs partition; minds.rs; stats.rs `--spread` | M | No (off by default and recorded) | Only if the throne-share pattern recurs in at least most of the 12-seed panel, and only for the channels the tally implicates. Paired seeds diverge within decades, so read distributions, not twins |
| A narrowed fix for the rich-get-richer rules | [CK3 DD #147, House Unity](04-dynasty-and-strategy.md); [Hull 2001, Wang 2018](06-history-as-science.md) | dynasty.rs births, claim_score, pool; titles.rs grant_duchies; state.rs:768 | M | Yes, with a rules bump | A log or a cap changes nothing where pool() sorts. It lands as its own commit, judged with `stats --spread` against the commit before it. Accept the fix when the top house's share falls across 12 seeds and the demographic test still passes |
| Per-seat turn ledger | [Inspect AI](11-engineering.md); [AI Diplomacy, Vox Deorum](07-model-agents.md); [Kaggle Game Arena, AIWolf, Halite](08-arenas-and-environments.md) | agents.rs; ui/agents_tab.rs; claude_agent.py; PROTOCOL.md | S-M trimmed / M as proposed | No | Without the handshake, the original incident would be logged as "answered" |
| A family fallback before a seat goes empty | [Guild 1410, Bannerlord, Medieval Dynasty](12-living-worlds-and-lives.md); [Romancing SaGa 2](04-dynasty-and-strategy.md) | agents.rs heir_of; agency.rs take | S trimmed / M as proposed | No | heir_of stops at children, and take can steal a person another seat plays |
| Settings form: the default beside each value, a changed-only filter, reset per group, word steps with their numbers | [Factorio, Oxygen Not Included, OpenTTD, Don't Starve Together, RimWorld](10-settings-and-maps.md) | settings.rs; ui/new_world.rs | S-M trimmed / M as proposed | No | Most of the form already exists. Trait slots and the time estimate are dropped |
| A climate-drift word; possibly plague and speciation dials | [The Sapling, Thrive, SimEarth](02-artificial-life.md); [EU5](04-dynasty-and-strategy.md); [Fantasy Map Simulator](03-history-generators.md) | settings.rs; climate.rs; ecology.rs speciate; disease.rs | S-M trimmed / M as proposed | No under the defaults (share(100) = 1.0) | Eruptions, weather, monsters off and the realm cap already exist in the world-settings pull request. Political switches would protect hegemonies |
| Two climate god acts: start an age, set off an eruption | [Planetary Life, SimEarth, The Sapling, Biosphere Simulator](02-artificial-life.md) | climate.rs push_age, erupt; godmode.rs; god.rs | S trimmed / M as proposed | No unless the act is taken | The eruption must offset `volc *= 0.5`. The age push is a nudge to a random walk and should be labelled as one |
| Wildlife migration at coasts (possible issue, not judged) | [Ecology models](09-economy-ecology-disease.md) | ecology.rs migration (lines 204-218) | Not estimated | Yes, with a rules bump | Line 216 zeroes unsuitable regions and line 218 averages the zeros in, so stock may leak at every coast. The edge wrap is deliberate parity with the Python original. Judge any fix with `stats --spread` |

### Later

| Change | From | Where it lands | Effort | Changes default worlds? | Why |
|---|---|---|---|---|---|
| A structured annotation beside each chronicle line, starting with a log_lead byte | [Dwarf Fortress, WorldBox](03-history-generators.md); [Felt, James Ryan, Kismet](05-narrative-and-sifting.md) | state.rs say, log_kind; memory.rs; snapshot.rs; news.rs; pages.rs | L | No (save format bump) | Wait until a reader is scheduled; reference_check.py stays prose-based |
| Shadow minds, only if doctrine proves causal | [Polyworld, Bedau and Packard, Avida](02-artificial-life.md) | minds.rs | M | No | With one lineage on 41 thrones, the effective sample is one. The per-reign record ships in the Now rows |
| Doctrine fingerprints on a fixed panel of situations | [The Bibites](01-the-bibites.md); [biosim4, NEAT](02-artificial-life.md) | minds.rs; mind.rs Mlp::distance; books.rs | M | No (must never call ensure_mind) | Only once worlds keep 30 or more independent houses |
| Wildlife responds to climate through tolerance ranges (not judged) | [Planetary Life, Thrive](02-artificial-life.md) | ecology.rs; climate.rs | Not estimated | Yes, with a rules bump | Closes the gap in item 9; the climate god acts and drift word do not |
| Named ages, deferred | [Dwarf Fortress](03-history-generators.md) | core say() at year end; session.rs | M | Yes if written through say() | Would turn the 41-of-49 defect into lore |
| Contain seat programs (not judged) | [Halite, Screeps](08-arenas-and-environments.md) | agents.rs spawn_command; voice.rs | M | No | The risk is current: the README already invites any JSON-lines program, and a seat program runs as the player's own user, so it can read credential files directly. Clearing its environment closes little; only real containment helps (bubblewrap, a container, rlimits). A security review should rank it higher than this tier |
| Rival houses push back (not judged) | [Old World](04-dynasty-and-strategy.md) | opinion.rs; titles.rs factions | M | Yes | Only if the ablations show missing counter-pressure |
| Realm survival, tenure and exit rows (not judged) | [Cliopatria](06-history-as-science.md) | books.rs calibration | M | No | Check Cliopatria's licence first |
| One band distance per world and a sweep over presets (not judged) | [Thiele et al. 2014](06-history-as-science.md) | stats.rs; metrics.json | M | No | Useful once the bands and presets exist |
| Richer seat turns: ledger, trends, results of past orders (not judged) | [The Sumerian Game, Hamurabi](12-living-worlds-and-lives.md) | agents.rs ruler_view; immersion.rs | M | No | After the ledger, so its effect can be measured |
| Seat benchmark: scenarios, baselines, scorecards (not judged) | [CivRealm, Melting Pot, AIWolf](08-arenas-and-environments.md) | tools/agents; game/tests | L | No | Depends on failure reporting, the ledger, contained seats and an intents field for commitments |
| Branch a world at any year (not judged) | [AI Diplomacy](07-model-agents.md); [khalidibnwalid map-generator](03-history-generators.md) | session.rs | M | No | Replay makes it feasible |
| Story-sifting patterns (not judged) | [Felt, Winnow](05-narrative-and-sifting.md) | game/src | M | No | The structured record's first reader |
| Arcs as collections with their own pages (not judged) | [Dwarf Fortress](03-history-generators.md) | books.rs; pages.rs | M | No | Needs the structured record |
| Fold and rank repeated entries (not judged) | [Select the Unexpected](05-narrative-and-sifting.md) | news.rs; session.rs | M | No | Ranking wants typed events |
| Seat memory on a budget (not judged) | [EconAgent, AI Village, Generative Agents](07-model-agents.md) | agents.rs; immersion.rs; tools/agents | M | No | 6 turns and 8 journal entries, with no consolidation |
| Economy calibration rows (not judged) | [EVE Online reports](09-economy-ecology-disease.md) | books.rs calibration | M | No | Read-only, but no known weak spot is economic |
| Structured world export (not judged) | [DFHack exportlegends](https://docs.dfhack.org/en/stable/docs/tools/exportlegends.html) | main.rs | M | No | Most valuable once ids exist |
| GEDCOM 7 and people CSV (not judged) | [GEDCOM 7, CK2GED](11-engineering.md) | main.rs | M | No | Self-contained; a niche audience |
| Travelling rumours for immersive seats (not judged) | [Daggerfall](12-living-worlds-and-lives.md) | immersion.rs | M | Unknown | Needs structured events |
| Named constant overrides, then Morris screening (not judged) | [krABMaga, SALib, ten Broeke et al.](06-history-as-science.md) | about 376 constants in core | L | No | The ablations answer the immediate question far more cheaply |

### Not taking

- **A soft cap on crowns per house** ([Civilization VII, Birthright](04-dynasty-and-strategy.md)). No ruler holds two
  realms, because unite_crowns absorbs the second crown, and a cap per house would punish a family name across unrelated
  polities.
- **Random-stream alignment for map import, as proposed.** It is already built in the world-settings pull request. The
  one gap is told, not hidden: a land grown under `landmasses` or `island_chains`, which also move the seed's draws,
  founds a sibling world when it is given back, `map export` says so, and a test holds both halves (section 7, decision
  11).
- **Indexed PNG export with a frozen palette.** Already built. An optional .gpl palette file can ride along.
- **Trait slots in the style of Age of Wonders 4** ([10](10-settings-and-maps.md)). They would be a second source of
  truth, and AoW4's traits are content, not bundles of numbers.
- **Switches that turn off breakaways, risings or wars, and a global war dial.** These are the mechanisms that break up
  a hegemony, and the dial would blur doctrine and seat choices.
- **Galton-Watson extinction figures.** Degenerate under primogeniture.
- **NEAT clustering with a self-adjusting threshold, and MODES metrics.** The threshold reports its own target, and
  about nine distinct minds is noise.
- **Refusals, a strict mode or a debug PNG for imports.** They contradict the documented choice to forgive soft brushes,
  and a 200-cell floor would refuse every 16 by 16 map.
- **Regional wet or dry runs and warmth shifts as god acts.** pn decays within a year or two, and base temperature is
  read only at setup.
- **A seconds-per-century estimate and validators that depend on land.** Land cells depend on the seed.
- **A 1,000-year cost guard, for now.** memory::HORIZON is 1000, so nothing is forgotten before that year.
- **Heritable mutation rates.** The Bibites precedent is unconfirmed.
- **Ideas resting on Victoria 3's 2022 route-and-tariff trade.** [Replaced by a World
  Market](09-economy-ecology-disease.md).
- **Re-adding a PyO3 extension.** It pays only with a concrete learning use ([08](08-arenas-and-environments.md)).
- **Rendering prose from structured records.** Every one of 401 say sites would have to be reproduced byte for byte.

## 6. What it means for the work in flight

### World settings and player-made maps

The world-settings pull request (rules 45) already carries what this survey asked of it: the record contract of item 6,
the count of corner-only land contacts and the soft-brush hint in the import report, and the word from `map export`
about lands grown under `landmasses` or `island_chains` (decision 11). The key alias table waits until a rename actually
happens. The coast behaviour of wildlife migration is a separate, rules-changing question (Next), not tied to the
landmass settings. Once the pull request has merged, add the thin form layer, the climate-drift word and possibly the
plague and speciation dials. Leave political switches until the balance fix and the concentration rows have both landed.
A setup code in [Factorio's](10-settings-and-maps.md) shape (version first, CRC last) and a layer for starting seats
([Unciv, Freeciv](10-settings-and-maps.md)) are the next player-facing gaps.

### The one-house problem and calibration

The order is fixed by evidence:
1. Concentration rows and the crowning-provenance tally, which change no outcome.
2. Before any ablation switch is built, run the existing 12-seed panel with the new rows and report how often one house
   passes a third of thrones. The 41-of-49 reading rests on one world.
3. Ablation switches for the channels the tally implicates, over 12 seeds plus the 640 by 360 world, only if the pattern
   recurs in at least most of the panel.
4. The rules-changing fixes as separate commits, each judged with `stats --spread` against the commit before it: first
   the pure-Rust maths change, if chosen (expected effect on concentration: none, only drift), then the op_bias fix,
   then the succession fix, holding only what the ablations implicate. They can share one release and one RULES_VERSION,
   but each needs its own before-and-after reading, or a fall in the top house's share cannot be traced to its cause.

The regency rows ship now, and any change to who acts during a regency waits until they show where the tyranny comes
from. The [history family](06-history-as-science.md) supplies anchors (Capetian and Habsburg peaks, Cliopatria), but
whether the band is a design target or a sourced range is a decision.

### Agents at the table

The sequence is: reproduce the original incident from its seat log (or recreate both the missing-package and missing-key
cases), then fatal exits and an error field, then loud headless reporting, then a turn ledger, then a benchmark. The two
handover bugs belong in the bug batch. Seat results should be measured across seeds, prompts and models against no-seat
and random baselines, because the [model-agents family](07-model-agents.md) shows that results swing on wording and on
the base model. Of the process measures used by [CivBench](07-model-agents.md), refusals can be computed from Ageforge's
record; commitments need an intents field (see the CivBench idea in [07](07-model-agents.md)), and cost needs the turn
ledger, since token counts reach only the seat log on stderr. The benchmark depends on both. Seat programs run as the
player's own user, and the README already invites any JSON-lines program, so the risk is current: only real containment
(bubblewrap, a container, rlimits) helps, and it needs a security review. Bounding line reads is a small robustness fix
for now.

### Speed and testing

Publish the per-phase timings first. Parallel work comes after, in the shape CK3 and Factorio use (propose in parallel,
apply in order), as described in the [engineering family](11-engineering.md). The musl probe costs one CI step, but it
can only prove a difference: agreement says nothing about macOS, Windows or arm64. Stage 2 is judged on speed as well as
replay, because a pure-Rust maths library may be slower than the platform's while speed fixes are in flight: the
budget.rs yardstick and the 640 by 360 run time, before and after. Keyed random streams per system ([Realms of Ruin,
Random123](11-engineering.md)) would stop one system's extra draw from reshuffling the world, but they are not ranked
here. Three testing ideas from [TigerBeetle, Factorio and cargo-fuzz](11-engineering.md) are in the engineering file:
reopening a world every year, swarm-weighted god acts, and fuzzing the snapshot and record loaders.

## 7. Decisions to make

1. What counts as acceptable concentration: a design target (the Capetian and Habsburg peaks) or a sourced historical
   band. The rows can ship with the verdict left blank until then.
2. Whether a newborn taking the higher-prestige parent's house (dynasty.rs:320-322) is intended flavour or a defect. The
   provenance tally will show how much it contributes.
3. Whether a headless run with a dead seat keeps the documented "years go on" contract, with an opt-in
   `--fail-on-seat-error` (recommended), or fails by default.
4. Whether any setting may ever change mid-history, as a dated act in the record, or all settings stay founding-only.
5. Whether to promise bit-identical worlds across platforms. The pure-Rust maths change re-pins every world. It lands as
   its own commit, judged before the balance changes, even if they share one release and one rules version.
6. Whether a seat's private journal crosses a death. For non-immersive seats, carrying it over is the intended dynasty
   play. For immersive seats, the proposal is to tag entries per person and split the parent's off; letting an heir read
   a forebear's journal breaks the "yours alone" promise, so if it is allowed it should be an opt-in per seat.
7. Whether a seat left with no heir gets a newcomer who inherits nothing, or simply ends.
8. Whether to offer sandbox switches that turn off breakaways, risings or wars, which would worsen hegemony, and whether
   trait slots with real content behind them are wanted.
9. Whether named ages should exist at all, and if so only after the balance fix.
10. Whether the seat protocol stays at 1 with additive fields (recommended) or moves to 2.
11. Whether a land grown under `landmasses` or `island_chains` should found the same world when it is given back. Today
    it founds a sibling world and `map export` says so (the cheap answer). An exact round trip would keep those two
    settings in a drawn world's record for their draws alone, at the price of a setting that shapes nothing and still
    changes the world.

## 8. Limits of this research

- **No code was run.** Every Ageforge number comes from one earlier run kept in research/, and "confirmed" means
  confirmed by reading the code.
- **Two trees.** Main moved from rules 40 to rules 44 while the survey ran, and the world-settings branch is at
  rules 45. Line numbers on this page are from that branch; the family files cite lines from the tree each was read
  against, and some will have moved. metrics.rs:105-110, dynasty.rs:320-322, titles.rs:459-477 and 646, and
  ecology.rs:204-218 sit at other lines on main; agents.rs:442 and claude_agent.py:172 and 339 are the same in both
  trees. Other citations were not checked against main.
- **Checking.** 9 project entries were not checked against their sources. 261 of the 392 checked entries (about
  two-thirds) needed correcting, and the family files carry the corrected text. The 16 unjudged candidates and the 9
  unchecked entries probably carry errors at a similar rate.
- **"Ahead" rests on absence.** The "ahead" and "nothing else does" claims rest on pages read, not on tests: only 225 of
  401 projects were read in depth, and closed games publish little.
- **Counting the maths calls.** A search of `core/src` on the world-settings branch (comment lines left out) finds 108
  calls in 33 files to the ten methods core uses that Rust's documentation marks as of unspecified precision: exp, ln,
  ln_1p, powf, powi, sin, cos, atan2, hypot and to_degrees. `sqrt` is not among them. A clippy disallowed-methods dry
  run would give one count anyone can repeat, and stage 2's size depends on it.
- **Not judged.** 16 candidates were ranked on description alone. Their effort and effect on worlds are estimates. The
  wildlife-migration issue (item 10) was never judged against the code.
- **Not confirmed:**
  - that the Bibites rate genes mutate themselves;
  - how Dwarf Fortress's slowdown and history pruning work;
  - when Victoria 3's World Market rework shipped (search results only);
  - the 2025 paper "Stories from the Bottom Up", which could not be read;
  - the Sir Brante sequel's release (Wikipedia only);
  - the dates of ALIEN's MCP server and CLI;
  - Planetary Life's Early Access launch, seen in one reading only in search snippets and in another on the Steam page;
  - CivAgent, which is dormant and whose record is unchecked;
  - Project Sid, which released no code and whose religion result was seeded;
  - CAREB-MAS, of which only the abstract was read.
- **Thin coverage:**
  - The search stopped short for economy-model successors to EconAgent, for Majesty, and for ORBIS and the
    balance-of-power literature. Finding nothing there is not evidence that nothing changed.
  - Searches for Galton-Watson follow-ups were brief.
  - The CBDB site returned 403, so its releases were seen only in search summaries.
  - One Age of Wonders 4 release-notes page did not render, and its trait exclusions come from a third-party guide.
- **Unreleased projects.** Ledger of Ages, Planetary Life's civilisation stage and Wayward Realms are described from
  store pages and devlogs only.
- **Code facts** come from the trees as read. The one-house finding rests on a single 617-year world, where the
  effective sample is one lineage.
- **Named but not researched (25):** World History Engine; CK2 Generator; Korotayev, Malkov and Khaltourina; Battle
  Brothers; the dynastic cycle and the Mandate of Heaven; The Living Atlas; Crown & Courtiers; Feodika; Paralives;
  Darwin Godel Machine; DSGBench; VideoGameBench; ARC-AGI-3; WorldSim; Epoch: Alternate History; Histories and Heroes;
  Shadow Empire; Ruinarch; Gleba; Anno 117: Pax Romana; Evolution Survival; CultGame; the proof-engine crate; Fantasy
  World and History Generator; Dynamic Dynasties. (Hamurabi, Elin and Santa Paravia en Fiumaccio were researched under
  other families and are cited above.)

## Files

- [01-the-bibites.md](01-the-bibites.md): The Bibites, ALIEN and ASAL, and what their tools mean for house doctrines.
- [02-artificial-life.md](02-artificial-life.md): artificial life, evolution and planet sandboxes, including Planetary
  Life.
- [03-history-generators.md](03-history-generators.md): world and history generators, from Dwarf Fortress to Veridian
  Contraption.
- [04-dynasty-and-strategy.md](04-dynasty-and-strategy.md): dynasty, grand strategy and character simulators, and their
  brakes on snowballing.
- [05-narrative-and-sifting.md](05-narrative-and-sifting.md): emergent narrative, story sifting and social simulation.
- [06-history-as-science.md](06-history-as-science.md): cliodynamics, agent-based social models and calibration
  datasets.
- [07-model-agents.md](07-model-agents.md): language-model societies and seated players.
- [08-arenas-and-environments.md](08-arenas-and-environments.md): agent arenas and learning environments.
- [09-economy-ecology-disease.md](09-economy-ecology-disease.md): economy, ecology, climate and disease models.
- [10-settings-and-maps.md](10-settings-and-maps.md): world settings and player-made maps.
- [11-engineering.md](11-engineering.md): engineering large reproducible simulations.
- [12-living-worlds-and-lives.md](12-living-worlds-and-lives.md): living worlds entered as one person, and life
  simulators.
