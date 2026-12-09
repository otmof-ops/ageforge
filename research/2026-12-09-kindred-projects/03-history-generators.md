# World and history generators

This family covers games and tools that generate a world and then give it a past. Some simulate centuries of events
before or during play (Dwarf Fortress, Fantasy Map Simulator, Another Map Simulator, a 2026 browser generator by
khalidibnwalid). Some draw a plausible history after the fact (Caves of Qud, Azgaar's Chronicle). Others generate only
what a history would sit on: terrain, rivers, cultures and names (mapgen4, Martin O'Leary's generators, Azgaar's map
generator). Ageforge belongs here on every count. It grows terrain and climate from a seed, places peoples and realms,
runs history year by year and writes the result into books. Within the family, projects differ in three ways: how much
of the past is simulated, how it is stored, and how a reader finds their way through it.

## The projects

Planetary Life, one of the two projects the survey started from, is a planet sandbox and is covered in
[02-artificial-life.md](02-artificial-life.md), not here. The deep entries below start with the projects nearest to
Ageforge as a whole.

### Dwarf Fortress

Bay 12 Games (Tarn and Zach Adams), with the Steam edition published by Kitfox Games. 2006 to now. Active: the latest
release is 53.17 (9 Nov 2026, a rebuilt fortress-mode audio system) ([Bay 12](https://www.bay12games.com/dwarves/)).

Dwarf Fortress generates terrain, civilisations, figures, sites and centuries of events before play starts. Legends mode
browses that history, and an XML export feeds outside readers.

- **Typed events, not prose.** `world_history` holds a vector of typed events that point at figure, site and entity ids.
  Event collections sit alongside them: an `all` list, 18 lists indexed by collection type (war, battle and so on), and
  a list of collections still running. There are also role indexes such as `hf_artists` and `live_megabeasts`
  ([df.history.xml](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml)).
- **Causes as (kind, id) pairs.** An intrigue record keyed by event id carries a reason, a circumstance, and either
  negotiation rolls or a corruption record with `succeeded` and `misread_target` flags. A reader can say why something
  happened by following ids. A comment marks these records "can be culled"
  ([df.history.xml](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml)).
- **Cheap high-volume events.** Relationship events are kept out of the main list, in fixed blocks of 1,024 entries
  stored as parallel arrays
  ([df.history.xml](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml)).
- **Ages named by measurement.** Each `history_era` has a type (ThreePowers, Myth, Legends, Race, Civilization,
  Emptiness) and a determiners record. That record counts living powers and megabeasts and the civilised and mundane
  beings per race, so an age is named for whoever dominates the world. The thresholds are not in the structure file
  ([df.history.xml](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml)).
- **Export bundle.** DFHack's exportlegends adds `legends_plus.xml`, population totals, `world_history.txt` and
  `world_map.csv`, which has one row per tile with biome, elevation, savagery, volcanism, rivers and roads ([DFHack
  docs](https://docs.dfhack.org/en/stable/docs/tools/exportlegends.html)).

**Lessons.** The release notes keep fixing the readers rather than the simulation:

- "Fixed crash in legends caused by missing works of art" (52.05, [Kitfox
  devlog](https://kitfoxgames.itch.io/dwarf-fortress/devlog/1063532/siege-update-preview-mod-jam-patch-5205)).
- "Fixed broken xml export for historical negotiation events" (53.16, [Bay 12](https://www.bay12games.com/dwarves/)).
- "Updated historical nicknames in more places so that legends mode has them" (52.03, [Bay
  12](https://www.bay12games.com/dwarves/)). Text copied into several places goes stale.

In 2008 Tarn Adams put the method as "Create actors with motivations, and let them go" ([Game
Developer](https://www.gamedeveloper.com/design/interview-the-making-of-dwarf-fortress)). Myth and Magic was announced
on 26 Aug 2026 for November ([Kitfox press
release](https://www.gamespress.com/A-new-major-update-to-celebrate-Dwarf-Fortress-20th-anniversary)), with magic "tied
to the cosmology, history, and rules of every newly created world" ([Game &
Guide](https://www.gamenguide.com/articles/108900/20260828/dwarf-fortress-myth-magic-update-adds-procedural-sorcery-enchantments-magical-research.htm)).
It had not shipped as of Bay 12's 1 Dec 2026 report.

**Where it meets Ageforge.** Ageforge keeps its history as prose: `log: Vec<(i64, bool, String)>` with a parallel
`log_kind` (core/src/state.rs lines 131 to 133). Pages find a person's lines by matching names in the text. Ageforge has
no ids in the log, no collections and no named ages.

### Veridian Contraption

Conflict Simulations LLC. 2026 (v0.3 on 10 Mar, Adventure Mode v1.1.0 on 6 Aug, v1.1.1 posted 14 Oct). Sold on itch.io
for Windows and macOS. The itch tag reads "In development" although the text says full release, and a Steam release is
planned ([itch.io](https://conflict-simulations-llc.itch.io/veridian-contraption)). A browser demo is on the
[developer's page](https://lerugray.github.io/conflict-simulations-llc/veridian-contraption).

An autonomous ASCII world simulator written in Rust for the terminal. It narrates more than 196 event types in five
prose registers, and the player is a "Patron" who nudges the world ([developer
page](https://lerugray.github.io/conflict-simulations-llc/veridian-contraption)).

- **Determinism.** Save and load are byte-identical, backed by a 25,000-tick determinism gate in the tests. Saves are
  written atomically with a three-deep backup chain, and a crash log records the seed and tick ([developer
  page](https://lerugray.github.io/conflict-simulations-llc/veridian-contraption)).
- **Foreshadowing from a counter.** The R'lyeh proximity counter runs from 0 to 100%. After tick 2000 it grows by
  maritime_affinity × cosmological_density × 0.0005 per 100 ticks. Coastal cults raise the growth by 50%, Deep One Cults
  by 150% and the Conspiratorial Age by 50%. Omens fire at 25, 50 and 75%, and cleric warding or a levy assault on the
  lair pushes the counter back. Off-map forces are announced in three tiers, and their arrival pauses the game
  ([v0.6](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1457989/v06-released),
  [v0.7](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1462284/v07-released)).
- **War and revolt.** Each war has a stake from 1 to 5 and ends when casualties exceed political will. Campaign strain
  builds up to a culminating point that forces withdrawal. Revolts pass through six phases and start only from a
  persecuted crisis cult plus a famine or population collapse at its home
  ([v0.8](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1466542/v08-released)).
- **Adventure Mode.** The player can take one living agent in the running world. Death is permanent and leaves an
  epitaph
  ([v1.1.0](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1618910/110-adventure-mode-is-here),
  [v1.1.1](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1706765/111-the-wild-telegraphs-its-packs)).

**Lessons.**

- v0.4 saves stopped loading in v0.6, and from v0.7 new fields take serde defaults
  ([v0.6](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1457989/v06-released),
  [v0.7](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1462284/v07-released)).
- The cosmic prose templates were "defined but never called" until v0.8
  ([v0.8](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1466542/v08-released)).
- Levy upkeep was cut about 30% so that "wars no longer cause instant famine when a settlement musters" ([v0.3
  devlog](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1453986/v03-updates)).
- Auto-pause on the Eschaton was turned off by default
  ([v0.6](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1457989/v06-released)).

**Where it meets Ageforge.** This is the closest architectural peer: Rust, a terminal, a seed, tested determinism,
generated reports and a mode for playing one person. Ageforge goes further on two counts. It replays the whole record of
outside acts, where Veridian only promises save and load. Its seats also take programs, where Veridian's adventurer is
keyboard-only. Ageforge has nothing like the counter-driven omens.

### khalidibnwalid map-generator

khalidibnwalid (GitHub). Created 4 Mar 2026, last pushed 26 Nov 2026. Active, with no licence declared, so the code can
be studied but not reused ([GitHub](https://github.com/khalidibnwalid/map-generator)).

A TypeScript and WebGL2 world generator with tectonic continents, climate, rivers, nations, trade, and a year-by-year
history mode that has a filterable chronicle, rewind and branching timelines. Its rules are compact and published in
[Simulation.ts](https://raw.githubusercontent.com/khalidibnwalid/map-generator/main/src/game/sim/Simulation.ts):

- **Strength.** strength = sqrt(pop/800 + land×2) × gov × (0.7 + 0.4×cohesion) × (1 + min(0.6, wealth/4000)) / (1 +
  0.3×max(0, wars−1)).
- **War.** The base yearly war chance between bordering nations is 0.022 for rivals and 0.0025 for friends. The win
  chance is clamped between 0.06 and 0.94, and momentum carries over as 0.55×mom ± 0.45.
- **Capitulation.** A side capitulates with more than 60% of its land held, more than 30% held with its capital lost, or
  no land left.
- **Civil war.** Civil war is likelier at low cohesion. The breakaway is the largest connected minority-culture region
  if it reaches 30 cells and 12% of the land.
- **Vassals.** A vassal stronger than 0.45 of its overlord rebels at 4% a year.

The world file
([WorldFile.ts](https://raw.githubusercontent.com/khalidibnwalid/map-generator/main/src/game/WorldFile.ts)) is gzipped
JSON at version 3. Terrain is regenerated from the seed. Edits are stored as per-category snapshots and history as
diff-packed yearly frames, and the writer picks the lowest version that can hold the content.

**Lessons.** The README says "a .world file is just the seed plus your edits", but the file stores snapshots and diffs,
not a replayable list of acts. Rivers and fortresses slow invaders through path costs (+7 per river, +4 per castle), not
through a battle model. Empty land is settled at a flat 25% per frontier cell per year
([Simulation.ts](https://raw.githubusercontent.com/khalidibnwalid/map-generator/main/src/game/sim/Simulation.ts)).

**Where it meets Ageforge.** In intent this is the closest open project from 2026. Ageforge grows towns from food and
carrying capacity rather than at a flat rate. Because Ageforge's record already replays, rewind and branch would be
cheap to offer.

### Fantasy Map Simulator

The Stranger, who posts as "Zero". Early Access since 4 Sep 2024, planned to last one to two years, and updated to
Nov 2026. Rated Very Positive (88% of 1,209 English reviews)
([Steam](https://store.steampowered.com/app/3035500/Fantasy_Map_Simulator)). The dates below are those in each post's
own text, which run one day behind the feed's UTC timestamps. All mechanisms come from the [Steam news
feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0).

- **Families drive civil wars.** A civil war needs "at least 10 provinces" and "at least 36 months since last civil
  war", and is likelier when a country is corrupt. Rebels draw support from provinces by family influence, and the loser
  is annexed. There were five types in Sept 2025. Since War V2 (17 Jul 2026) there are four (succession, overthrow,
  reform, independence), with family rebellion handled separately. The December 2025 rebalance raised the odds of family
  purges and made family rebellions shorter and rarer.
- **War V2.** A war needs a casus belli and a goal. The monthly war score is 50% occupation, 30% progress on the goal
  and 20% casualty exchange. Exhaustion has four parts. Truces between the same pair grow to 3, 6, 9 and 12 years over
  repeated wars.
- **Capital-fall crisis.** An enemy holding the original capital for a month opens a crisis, which retaking the capital
  cancels. Otherwise severity decides whether the state fractures into civil war. A state already losing an annexation
  war suffers "decapitation annexation" instead.
- **Vassals.** Vassals pay 30% of income as tribute. Their obedience period went from 5 years (Dec 2024) to 12 years
  (Jul 2026), and a vassal near about 85% of its overlord's strength "always revolts".
- **Corruption and the core.** Corruption rises over time and faster under overpopulation, and "the farther from the
  core area, the higher the probability of rebellion".
- **Offices.** Offices have bounded effects: national income ±12%, and a governor ±8% on output and ±15% on rebellion.

**Lessons.**

- Outcome-shaping numbers became settings. The AI Global Config (12 Feb 2026) sets minimum intervals for rebellions,
  civil wars and new wars, plus switches for diplomacy, rebellions, vassals and alliances.
- An outcome-changing rule was gated per save: "Existing saves keep their original war system: old saves still load as
  V1", and new worlds default to V2.
- Long runs produced their own bugs: a crash after year 10,000, a memory leak from stored historical borders, and rebel
  wars that spawned endless armies.
- Players later asked for a continent count, Azgaar import and a tech-tree toggle, with no reply visible
  ([discussion](https://steamcommunity.com/app/3035500/discussions/0/4697909557444273436)).

**Where it meets Ageforge.** Ageforge's truces are fixed at 30 or 15 years (core/src/war.rs lines 664, 715, 1209). Its
tributaries pay 15% of their gold and break free at 5% a year once their army power passes 90% of the overlord's, with
no grace period (`tributaries_year`, lines 864 to 881).

### Another Map Simulator

Overdramatic Games. 2026. Early Access since 26 Nov 2026, estimated at 12 to 18 months, with patches 0.5.1 to 0.5.5
posted up to 4 Dec ([Steam](https://store.steampowered.com/app/4424970)). The mechanisms come from the [Steam news
feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0).

A grand-strategy sandbox on Voronoi provinces. Nations run budgets, trade, armies and war over centuries, and everything
goes into chronicles, a World Ledger and a History Replay timelapse. The god panel is called "Divine Actions" on the
store page and "God Actions" in the patches.

- **Generation.** A tectonic pass raises mountain spines with passes of one or two provinces. Wind carries moisture
  inland with rain shadows, and a 16-biome Whittaker matrix assigns biomes. River provinces get +25% starting
  population. The options include presets, a geography-only "Start Empty", a Tribal Start on a six-tier ladder, and
  Sandbox switches for AI diplomacy, movement and war declarations.
- **Importers.** The geographic importer reads exact biome colours, relief maps or greyscale heightmaps. The political
  importer splits non-contiguous areas of one colour, attaches islands to their mainland, and uses "chromatic voting"
  plus four passes of neighbour healing so that text and border lines do not become one-pixel nations. Export Mode B
  writes templates that can be imported again. The developer calls both importers "a rough version".
- **Ledger.** Extinct nations keep their final tier, year of collapse, peak territory, peak population and cause of
  downfall. Each war records victor, treaty and casualties. From 0.5.4 the timelapse stores each year's historical
  names. "Watch Replay" links replay a battle with the exact troop counts that fought (Devlog #5).
- **Succession and reform.** A monarch who dies without an heir while married to two rival powers sets off a War of
  Succession (Devlog #5). In 0.5.5, a bankrupt or unstable autocracy whose burghers make up 22% or more of the
  population can be pushed into a Constitutional Charter. Refugee waves move up to 65% of the displaced into peaceful
  neighbouring provinces.

**Lessons.** Performance forced aggregation: armies of up to 10,000 (0.5.2), and a 7-day micro-sliced loop with border
recalculation reported 200 times faster (0.5.1). The store page says the AI "will never be perfect". None of the posts
mentions determinism.

**Where it meets Ageforge.** Ageforge's land file holds terrain only, with no political layer (game/src/landfile.rs). It
writes a map every century but has no view for scrubbing through them.

### Galimulator

Snoddasmannen, developer and publisher. itch.io 3.8 in June 2017, Steam on 16 Mar 2018. The last Steam news item is the
5.0.2 hotfix (5 Sep 2023). Very Positive (91% of 476 reviews) ([Steam](https://store.steampowered.com/app/808100/)).

A watch-first galaxy sandbox in which empires rise, fall and are replaced.

- **States.** A third-party modding API lists eight empire states: EXPANDING, FORTIFYING, DEGENERATING, RIOTING,
  TRANSCENDING, ALL_WILL_BE_ASHES, BLOOD_PURGE and CRUSADING
  ([RegistryKeys.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/registry/RegistryKeys.java)).
  The transition odds are not published.
- **Factions.** Version 4.3 replaced random rebellions with factions "which rise up in space before forming their own
  empires" ([news feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=808100&count=30&maxlength=0)). A
  faction has a host, a name, a star count and an alive flag, and each star points to its faction. `rebel()` creates an
  empire from the faction's stars
  ([Faction.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/empire/Faction.java)).
  Empires record a parent UID, which keeps a lineage
  ([ActiveEmpire.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/empire/ActiveEmpire.java)).
- **People.** Prestige feeds merit, and merit wins better jobs. Dead people are garbage-collected unless they are
  flagged "followed"
  ([DynastyMember.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/empire/people/DynastyMember.java)).
- **Levers that unfreeze a map.** Sleeper Service "to bring back long gone empires" (4.8), Gift of Balance "wipes out
  half of everything" (4.7), and switches to disable ALL WILL BE ASHES and conspiracies (4.2) ([news
  feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=808100&count=30&maxlength=1500)).

**Lessons** (all from the [news
feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=808100&count=30&maxlength=0)):

- Saves broke at 4.3, 4.5, 4.6, 4.7 and 4.8. The 4.8 release then promised that every later galaxy would load in all
  future versions.
- The 5.0 multithreading rewrite "ended up in a giant mess of multi-threading and reentrancy issues". The part it kept
  was separating the interface from the simulation. The 5.0 beta post (Jan 2023) warned that large galaxies may run at
  about "1 tick / second".
- In a May 2020 thread a player asked for one-way decline. The developer "was experimenting" with it, and no later note
  mentions it ([itch.io thread](https://itch.io/t/802901/one-way-evolution)).

**Where it meets Ageforge.** Ageforge made the same move in rules 31, replacing a yearly fray roll with factions
(core/src/war.rs lines 38 to 45).

### GodWright

JaceDev (developer) and IronStack LLC (publisher). Released 26 Jul 2026 on Steam for Windows and Linux. v3.0.0 came on
19 Oct and a demo on 29 Oct ([Steam](https://store.steampowered.com/app/4884560/)). The mechanisms come from the [news
feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4884560&count=15&maxlength=3000) unless marked.

A pixel-art god game with eight technology ages. World Eras grew from four to ten in v1.3.0.

- **World Laws.** Laws switch war, ageing, hunger, reproduction, wildlife, technology and disasters on or off, and each
  saved world keeps its own ([Steam](https://store.steampowered.com/app/4884560/)).
- **Chronicle.** Events are grouped into War, Reign, Dynasty, Disaster and Invasion stories. Records can be searched by
  text, day range, kingdom, settlement, figure or player action. Capacity rose from 256 to 1,024 entries, and pruning
  spares major and bookmarked events (v1.3.1).
- **Watchlist.** For each critical alert on a watched subject, the player chooses to continue, slow to 1x or pause
  (v1.3.1).
- **Standing with the god.** Villages track belief, love and fear of the god, and "Terror without love turns to heresy"
  (v2.0.0).
- **Previews and receipts.** The cursor previews a power's footprint and likely deaths before casting, and a receipt
  reports the casualties after (v3.0.0).

**Lessons.** v1.3.2 made a failed save leave the last valid one intact. v1.0.1 removed population ceilings so that
housing and food bound growth instead. Performance is reported plainly: about 20,000 entities went from about 49 to 84
FPS at 8x, and the post says this does not establish 120 FPS.

**Where it meets Ageforge.** The world settings (in the world-settings pull request,
[#102](https://github.com/otmof-ops/ageforge/pull/102), rules 45) keep only values that differ from the defaults and
refuse unknown keys (core/src/settings.rs in the settings work), but have no switches for whole systems. Ageforge's god
acts return one line, with no receipt.

### WorldBox: God Simulator

Maxim Karpenko (Mixamko). Steam Early Access since 2 Dec 2021
([Steam](https://store.steampowered.com/app/1206560/WorldBox__God_Simulator/)). Steam is on 0.51.2 (12 Sep 2025) and
mobile on 0.51.4 (25 May 2026). All mechanisms and lessons below are from the
[changelog](https://superworldbox.com/changelog).

A pixel god-game sandbox that grew a history layer in 2025:

- 0.50.5 added past kings and leaders lists, put disasters into the history log, and added graphs on 50,000 and
  100,000-year scales.
- 0.50.6 changed the history filter buttons and added reign lengths.
- 0.51.0 reads "when changing unit names, update their historic entries", and city and kingdom renames update history
  too.

Cultures, religions, languages and clans are objects that split.

**Lessons.** Splitting was damped twice in 2025. In 0.50.5, "meta splits only happen if meta existed for a long time and
origin meta has a lot of people", and 0.50.6 made split plots rarer. The history layer came after the game's original
pitch of "Kingdoms will fight with each other"
([Steam](https://store.steampowered.com/app/1206560/WorldBox__God_Simulator/)).

**Where it meets Ageforge.** Ageforge bakes names into its log text, so a rename leaves past lines unchanged. It has no
long-range graphs.

### Soulash 2

Artur Smiarowski (WizardsOfTheCode). Early Access since 4 Dec 2023. v0.10.7 came on 5 Dec 2026, and 1.0 is planned for
Q1 2027 ([Steam](https://store.steampowered.com/app/2399160/Soulash_2/)).

A "settlement-focused history simulation" runs before and during play.

- NPC states "wage wars for profit", and a wars tab shows "simulated battle reports"
  ([v0.8.14](https://wizardsofthecode.itch.io/soulash-2/devlog/838101/soulash-2-v0814-battle-reports)).
- Artefacts are crafted from tier-5 materials. When destroyed they are marked lost, not deleted, and can be inherited,
  found or claimed ([v0.9.15](https://itch.io/devlog/1183829/soulash-2-v0915-impossible-artifacts.amp)).
- A World Events system sits on top of the history simulation
  ([devlog](https://wizardsofthecode.itch.io/soulash-2/devlog)).

**Lessons.** Hotfix v0.9.16.1 changed the "precipitation algorithm in world generation", which changes what a seed
produces. Map Filters were added "to declutter the world map"
([devlog](https://wizardsofthecode.itch.io/soulash-2/devlog)).

**Where it meets Ageforge.** Ageforge already has works and heirlooms that are lost and found. It has no per-war report.

### Caves of Qud

Freehold Games (Jason Grinblat, C. Brian Bucklew). The history system shipped on 23 Dec 2016 and is described in an FDG
2017 paper ([paper](https://pcgworkshop.com/archive/grinblat2017subverting.pdf)). The game's current release status was
not checked.

Caves of Qud generates five sultans per world. Each has a domain (10 at the time) and about twelve events drawn from a
pool of 19, and each event emits a "gospel".

- **Causes after the event.** The event is chosen first and its cause is filled in from the sultan's state. "Challenge
  sultan" falls back to the sultan's domain. "Sieges a city" may invent a value: it adds frogs to the allied factions,
  then cites "the persecution of frogs".
- **Voice.** A Tracery-like grammar keyed by domain carries the game's voice, drawn from over 40,000 words of
  handwritten text.
- **History met in the world.** Gospels reach the player through shrines, paintings and engravings, and items named in
  events are placed where the story left them.

**Lessons.** The paper calls its evidence on coherence less definitive, partly because the journal (5 May 2017) had only
just been added. The makers kept a six-year-old crowned sultan because it made "a powerful narrative impression". Their
future work lists "multiple, conflicting gospels from different perspectives"
([paper](https://pcgworkshop.com/archive/grinblat2017subverting.pdf)).

**Where it meets Ageforge.** Ageforge does the opposite. `subject_for` in core/src/works.rs draws each work from real
events, so its accounts are true by construction. It has no accounts with a bias.

### Veloren

The open-source Veloren community, with rtsim mainly by zesterer. 2018 to now. The rtsim2 merge request was opened in
Aug 2022 and last edited in Apr 2023 ([MR !3517](https://gitlab.com/veloren/veloren/-/merge_requests/3517)). Active: the
latest blog post is from 7 Nov 2026 ([blog](https://veloren.net/blog/)).

A voxel RPG in Rust with no generated past.

- **Sites and roads.** The default world gets 48 civilisations. Each settlement links to up to 4 neighbours within 400
  chunks, and a new road is accepted only if its A* cost is under one third of the existing route
  ([civ/mod.rs](https://gitlab.com/veloren/veloren/-/raw/master/world/src/civ/mod.rs)).
- **rtsim.** It behaves "more like a simple relational database with a large body of business logic sitting on top of
  it", and distant entities tick less often. The header recommends damping or clamping run-away processes, with a hard
  cap on faction hostility as its example. This is a rule of thumb, not a documented mechanism
  ([rtsim/lib.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/lib.rs)).
- **Saves.** `CURRENT_VERSION` (11) "should only be incremented when we wish to perform a hard purge"
  ([data/mod.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/data/mod.rs)).

**Lesson.** On quests drawn from rtsim, "the devil will be in the details ... particularly with avoiding loose ends
being scattered about" ([devblog 245](https://veloren.net/blog/devblog-245/)).

### Felt and Winnow

Max Kreminski, Melanie Dickinson and Noah Wardrip-Fruin. ICIDS 2019
([paper](https://mkremins.github.io/publications/Felt_SimpleStorySifter)).

Felt is a query language for "story sifting". Events are entities in an immutable Datalog database. Patterns bind
variables across events that need not be adjacent; for example, two betrayals by the same impulsive character with no
other act between them. A `whyNot` helper shows which clause stops a match. Four interns learnt it in a day and wrote 85
actions in a week. Its premise is that simulations produce "a profusion of events, many of which are relatively
uninteresting as narrative building blocks". [Winnow](https://github.com/mkremins/winnow) (AIIDE 2021) adds incremental
sifting, including partial matches of sequences not yet complete.

**Where it meets Ageforge.** Ageforge selects what to tell with a fixed major or minor flag per entry. The 617-year
sample world has 20,356 chronicle lines.

### Ultima Ratio Regum

Mark R. Johnson. 2011 to now, first released 9 Jul 2012, for Windows 10 x64. Version 0.11 slipped from Q4 2026 to Q1
2027, and its quest generation was declared complete on 7 Dec 2026 ([game
page](https://www.markrjohnsongames.com/games/ultima-ratio-regum/), [update
#71](https://www.markrjohnsongames.com/2026/12/07/ultima-ratio-regum-0-11-update-71-were-back-quest-generation-for-0-11-completed/)).

URR is a roguelike mystery that hides clues in generated cultures.

- **Thread first.** "Make the thread first, then make (a) clue(s) for each step." A symbol appears on a map only if the
  area's name or its civilisation's traits match it ([update
  #69](https://www.markrjohnsongames.com/2026/10/27/ultima-ratio-regum-0-11-update-69-quest-generation-architecture/)).
- **Forced generation.** When a clue describes a building not yet generated, `force_a_local_map` builds it and records
  what must spawn there, so the world agrees with the clue when the player arrives ([update
  #71](https://www.markrjohnsongames.com/2026/12/07/ultima-ratio-regum-0-11-update-71-were-back-quest-generation-for-0-11-completed/)).
- **Measured failure.** Each sub-generator's failure rate is measured over 1,000 runs. The civilisation rhyme failed
  about 30 times in 1,000 and the location rhyme about 150, and backups bring both to zero. Random wilderness tiles
  still fail about 800 times in 1,000 and are not used. A 20,000-iteration stress test ran without a crash ([update
  #71](https://www.markrjohnsongames.com/2026/12/07/ultima-ratio-regum-0-11-update-71-were-back-quest-generation-for-0-11-completed/)).

**Where it meets Ageforge.** Ageforge's works already record real events with their provenance. URR's paintings are
still listed as planned.

### Azgaar's Fantasy Map Generator (FMG)

Max Haniyeu (Azgaar). The repository was created on 16 Mar 2017 and last pushed on 7 Dec 2026. The changelog reaches
1.161.0 (3 Dec 2026). The licence is MIT plus an added derivative-works clause, which the GitHub API reports as "Other"
([GitHub](https://github.com/Azgaar/Fantasy-Map-Generator),
[LICENSE](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/LICENSE)).

This is the hobby standard for map generation. The formulas below come from the v1.99 tag and may have changed since.

- **State expansion.** A multi-source Dijkstra grows states with step cost p + 10 + cellCost/expansionism. Same-culture
  cells cost −9 and others 100, hills 300 and mountains 2,200. A neutral cutoff leaves some land unclaimed
  ([burgs-and-states.js](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/v1.99/modules/burgs-and-states.js)).
- **Culture types.** These change what land is cheap. In the current culture expansion, Highland pays 3,000 below height
  44, 200 from 44 to 61 and nothing above ([Culture
  types](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Culture-types)).
- **Routes.** Routes triangulate the towns, keep the Urquhart graph and path each edge. The land step uses `dist2(...)`,
  which is squared distance going by the helper's name (the definition was not checked). That is multiplied by a height
  factor, by 1 on an existing route or 2 otherwise, and by 1 through a town or 3 otherwise. Later passes reuse earlier
  roads
  ([routes-generator.js](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/v1.99/modules/routes-generator.js)).
- **Names.** Since 1.160.0 the default is meaning-based: the generator reads the place and expresses a concept through
  the culture's name base
  ([Names](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Names.md)).
- **Heightmap templates.** A template is a list of steps such as `Hill n:1 h:90-100 x:65-75 y:47-53`, plus Strait, Mask,
  Invert, Add, Multiply and Smooth. There are 14 presets ([template
  editor](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Heightmap-template-editor.md)).

**Lessons.**

- The Chronicle replaced the free-text Relations history with structured events exportable as CSV. A new map gets "about
  three past wars for every five states (twenty at most)"
  ([Chronicle](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Chronicle.md)).
- The economy is "a snapshot of one typical day, not a running simulation"
  ([Economy](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Economy.md)).
- The JSON and GeoJSON exports "are for other tools such as GIS and cannot be loaded back" ([Data
  import](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Data-import.md)).
- Since 1.156.0, maps load from their stored data rather than the stored SVG
  ([Changelog](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Changelog.md)).

**Where it meets Ageforge.** Ageforge has no rivers (no match for "river" in core/src). Its roads are straight links,
and its town names are syllable pairs with no meaning.

### Red Blob Games mapgen4

Amit Patel. Made in 2018, with changes in April 2023 and 2025. The project page says "Finished, source code available,
but the project is mostly inactive" ([page](https://www.redblobgames.com/maps/mapgen4/)), and the repository is
Apache-2.0 ([API](https://api.github.com/repos/redblobgames/mapgen4)).

Mapgen4 is a paint-the-mountains generator
([map.ts](https://raw.githubusercontent.com/redblobgames/mapgen4/master/map.ts)).

- **Rainfall.** Regions are sorted once by their projection on the wind. Each takes the humidity of its upwind
  neighbours, gains humidity by evaporation over sea, and rains out the excess above 1 − elevation. One pass gives rain
  shadows.
- **Drainage.** A priority flood from the ocean gives every land triangle a downslope path, and flow is weighted by
  moisture squared.

**Lessons.** The author needed a speedup of about 1000 times (from 30 s to a 30 ms target) and reached it in 2018. In
2025 he went back to the slower mapgen2 code to experiment with towns and roads, which was "so much easier". He quotes
his own 2019 tweet about "pushing myself into a local minima" ([De-optimizing
mapgen4](https://www.redblobgames.com/blog/2025-04-22-de-optimizing-mapgen4/)).

**Where it meets Ageforge.** Ageforge has the rain half already: `Climate::setup` (core/src/climate.rs) carries moisture
along each row, from the west in the high latitudes and from the east in the low, recharges it over sea and rains it out
on hills and mountains, so the land beyond a range is drier. The terrain does not follow it: forest, desert and swamp
are placed from an independent noise field (`shape` in core/src/geography.rs), so a desert can lie on the wet side of a
range. Nothing drains, and there are no rivers.

### Martin O'Leary's terrain and naming-language generators

Martin O'Leary (mewo2). The terrain repository was created in August 2016
([API](https://api.github.com/repos/mewo2/terrain)). His explanatory notes returned 404, so everything here comes from
the code.

- **Terrain** ([terrain.js](https://raw.githubusercontent.com/mewo2/terrain/master/terrain.js)). Planchon-Darboux sink
  filling makes every cell drain, and flux accumulates downhill. Rivers are cells whose flux passes 0.01 × the land
  share, so the threshold adapts to the amount of land. Cities score sqrt(flux), so rivers attract them. Crossing water
  costs 100 × sqrt(flux) in the territory pass, so borders follow rivers.
- **Naming** ([language.js](https://raw.githubusercontent.com/mewo2/naming-language/master/language.js)). Phoneme sets
  are shuffled and picked with a squared bias, so each language has a characteristic sound. Keyed morpheme memory reuses
  the morpheme for a meaning such as "city" with probability about n/(n+1).

**Lessons.** `makeName` can loop forever when its constraints are too tight, so a port needs an iteration cap (source
file). [Dragons Abound](https://heredragonsabound.blogspot.com/2018/08/the-naming-of-places-part-11-regions.html) found
that the generator "creates the occasional tongue-twister ("Tluntaim"?)".

### Dragons Abound

Scott Turner. A development blog, read for 2017 to 2019. The generator is not published
([blog](https://heredragonsabound.blogspot.com/)).

- **Generic terms by real frequency.** Generic terms for features are drawn by their frequency in a US place-name
  corpus: "creek" 182,794 and "brook" 17,379 for streams. The author considers using creek synonyms for shorter rivers
  ([regions post](https://heredragonsabound.blogspot.com/2018/08/the-naming-of-places-part-11-regions.html)).
- **Region names.** Region names use O'Leary's name generator plus a country suffix ([regions
  post](https://heredragonsabound.blogspot.com/2018/08/the-naming-of-places-part-11-regions.html)).
- **Self-review.** A review of finished maps catches labels crossing shorelines, features labelled but not drawn, and
  lakes that ignore terrain ([looking in
  mirror](https://heredragonsabound.blogspot.com/2019/08/looking-in-mirror.html)).

**Lesson.** The author both tunes and ignores bad maps, and "should probably work harder on the tuning". He would "just
turn lakes off altogether" until they are better ([looking in
mirror](https://heredragonsabound.blogspot.com/2019/08/looking-in-mirror.html)).

### Epitaph

Max Kreminski. The year is not confirmed; it began as a Fermi Paradox Jam entry
([GitHub](https://github.com/mkremins/epitaph)).

An idle game about dying alien civilisations. Its events are data
([events.cljs](https://raw.githubusercontent.com/mkremins/epitaph/master/src/epitaph/events.cljs)):

- `:prereqs` sets the events that must already have happened.
- `:event-chances` raises other events or excludes them with −1, so holy, fortress and trade cities exclude each other.
- `:set-vars` changes state.

`:skynet` requires `:artificial-intelligence`. The language code is "Heavily inspired by" O'Leary's post, "albeit with
some substantial tweaks and deviations" ([README](https://github.com/mkremins/epitaph)).

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Legends Viewer Next, Legends Browser 2 | Outside readers for Dwarf Fortress exports. Viewer Next streams large XML on .NET 10 and Vue 3. Browser 2 is a Go local server whose objects are pages with links to related objects | A community built readers once a structured export existed. Ageforge's only structured outputs are library.json and metrics.json | [Viewer Next](https://github.com/Kromtec/LegendsViewer-Next), [Browser 2](https://github.com/robertjanetzko/LegendsBrowser2) |
| Unexplored 2 | Ludomotion (Joris Dormans), published by Big Sugar, full PC release 27 May 2022. Places requested features on an 80-cell sketch graph first, then details it | "Requested features first, then fill" suits starting realms and ruins in the settings work. Dormans warns of rarity that "there literally is no simple slider to push up" | [Game Developer](https://www.gamedeveloper.com/design/generating-world-maps-for-unexplored-2), [RPG Site](https://www.rpgsite.net/news/12711-unexplored-2-the-wayfarers-legacy-launches-for-pc-on-may-27) |
| Microscope | Ben Robbins, 2011 to now. A tabletop game that builds a history out of order from bookends, periods, events and scenes | Named periods above events. Emily Short's second game followed one dynasty and banned magic, deus ex machina and sudden rule changes, which kept the tone consistent | [Lame Mage](https://www.lamemage.com/microscope/), [Emily Short](https://emshort.blog/2011/11/11/tabletop-storygames-microscope/) |
| How to Host a Dungeon, 2nd ed. | Tony Dowler. A solo game that draws a dungeon's history in layered ages. A free version is offered alongside the paid edition | Geological strata replaced dice-drop placement, which had clustered features in one corner | [itch.io](https://tonydowler.itch.io/how-to-host-a-dungeon-v2), [review](https://transitivegaming.blogspot.com/2020/04/how-to-host-second-edition-dungeon.html?m=0) |
| Worlds - History Simulator | DrTardigrade. A world and history simulator driven by event generators from mod files. Open source (MIT) and on hold since Oct 2022, for undisclosed reasons, after 0.3.4 | A data-driven event layer, unlike Ageforge's one Rust module per system | [event generators](https://drtardigrade.itch.io/worldhistorysim/devlog/125289/event-generators), [hiatus](https://drtardigrade.itch.io/worldhistorysim/devlog/442890/extended-hiatus) |
| Songs of Syx | A city-builder with a regional world map. In 2020 it kept no world history. Caravan tolls are spread along their route | Mostly tangential. Ageforge already has crown tolls and routed trade | [devlog](https://songsofsyx.itch.io/songs-of-syx/devlog/157425/the-world-and-beyond) |
| WorldEngine | Mindwerks. A Python generator using plates, rain shadow and Holdridge biomes, saving worlds as protobuf or HDF5 | Plates give "proper mountain chains". Ageforge's mountains are a quantile of a noise field | [GitHub](https://github.com/Mindwerks/worldengine) |
| Tectonics.js | davidson16807. 3D plate tectonics in the browser, CC-BY-4.0 | Heavier than a pre-modern history needs | [GitHub](https://github.com/davidson16807/tectonics.js) |
| Undiscovered Worlds | JonathanCR. A cubesphere planet generator that stores January and July climate and extrapolates the other months. Rivers carve the land beneath them | Two seasons is the most a yearly simulator could use | [blog](https://undiscoveredworlds.blogspot.com/) |
| Songs of the Eons | Demian and Calandiel. A planet and civilisation game. Devlogs ran Feb 2021 to Apr 2022, and active development has ceased | Chose a diagnostic climate model "better for a video game" over a circulation model, at the cost of underestimating inland deserts | [climate woes](https://demiansky.itch.io/songs-of-the-eons/devlog/312463/the-climate-woes), [itch.io](https://demiansky.itch.io/songs-of-the-eons) |
| watabou City Generator | watabou. Medieval city plans with a GeoJSON-flavoured JSON export whose coordinates sit "around zero" | A user pointed out that putting all buildings in one object "is not how GeoJSON works": a standard brings users who hold you to it | [devlog](https://watabou.itch.io/medieval-fantasy-city-generator/devlog/112574/073-bug-fixes-geojson-export) |
| Tracery | Kate Compton. A story grammar with modifiers and saved bindings, Apache-2.0 | A grammar for chronicle wording would have to draw from its own seeded stream | [GitHub](https://github.com/galaxykate/tracery) |
| Vulgar | A conlang generator with positional phoneme inventories (start, middle, end) and spelling kept apart from IPA | A cheap upgrade over two-slot syllable tables | [how it works](https://www.vulgarlang.com/how-it-works/) |
| The Annals of the Parrigues | Emily Short, 2015. A generated guidebook interleaved with a handwritten arc | Once-only handwritten pieces attached to the next generated subject give generated books a voice | [post](https://emshort.blog/2015/12/07/procjam-entries-nanogenmo-and-my-generated-generation-guidebook/) |
| World Simulator (WorldPlan) | emollick. A Python world and nation visualiser, MIT. It narrates through OpenAI only if a key is set and falls back to templates otherwise | The same split as Ageforge's voice program, with no stated check on the narration | [itch.io](https://emollick.itch.io/world-simulator) |
| Civilia | Bit Of Bitz. A Rust nation simulator. 2.2.0 makes the player god of one faith, who wins when half the world follows it. Real-Earth starts use CC BY 4.0 datasets | God mode with a resource, believers and a win condition. v2.0.0 came "after seven months of development" | [itch.io](https://bit-of-bitz.itch.io/civilia), [2.2.0](https://bit-of-bitz.itch.io/civilia/devlog/1807433/220-become-the-god-of-a-faith), [2.0.0](https://bit-of-bitz.itch.io/civilia/devlog/1699544/civilia-v200-is-out-now) |

## What holds across the family

- **History becomes structured records once readers matter.**
  - Dwarf Fortress stores typed events with ids, collections and causes
    ([df.history.xml](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml)).
  - FMG replaced free-text relations with structured events
    ([Chronicle](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Chronicle.md)).
  - GodWright groups events into stories
    ([news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4884560&count=15&maxlength=3000)).
  - Felt treats events as database entities ([paper](https://mkremins.github.io/publications/Felt_SimpleStorySifter)).

  When records point at things that get pruned, every reader has to handle the missing target. Dwarf Fortress's legends
  crashes show this.
- **The record layer arrives after the simulation, and the reader becomes a product.** WorldBox added past rulers, reign
  lengths, disasters in the history log and long-range graphs years after launch, and reworked its history filters
  ([changelog](https://superworldbox.com/changelog)). Fantasy Map Simulator added a World Lineage and statistics in Nov
  2026 ([news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0)). Another
  Map Simulator shipped battle replays and a History Replay at launch and filled out its World Ledger, including the
  extinct-nations archive, in patches within its first fortnight
  ([news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0)). Outside
  viewers grew up around Dwarf Fortress's export ([Viewer Next](https://github.com/Kromtec/LegendsViewer-Next)).
- **Run-away processes get damped, usually after release.**
  - WorldBox damped identity splits twice ([changelog](https://superworldbox.com/changelog)).
  - Fantasy Map Simulator shortened family rebellions and later added an 85% automatic vassal revolt
    ([news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0)).
  - Veloren's rtsim header recommends clamping
    ([lib.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/lib.rs)).
  - Veridian cut levy upkeep to stop instant famine
    ([v0.3](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1453986/v03-updates)).
- **Tuning numbers turn into world settings.** Fantasy Map Simulator's AI Global Config, GodWright's World Laws, Another
  Map Simulator's Sandbox switches, Galimulator's disable switches and Dwarf Fortress's growing generation options all
  show this (sources above).
- **Save compatibility is learnt by breaking it.** Galimulator broke saves at five releases, the last of which (4.8)
  promised that later galaxies would keep loading. Veridian broke v0.4 saves before adopting serde defaults. Veloren
  treats a version bump as a purge. Fantasy Map Simulator pins each save to its war system. Soulash 2 changed what seeds
  produce. Of the projects whose pages were checked for it, only Veridian claims determinism, and only for save and load
  (sources above).
- **Performance comes from coarser ticks and aggregation.** Veloren ticks distant entities less often. Veridian runs
  morale every 5 ticks. Another Map Simulator merges armies of up to 10,000. Galimulator's multithreading rewrite became
  "a giant mess" (sources above).
- **Water decides where people live and where borders run.** Towns are drawn to rivers in O'Leary's code, and crossing a
  river is costly in khalidibnwalid's (+7 per river) and Veridian's movement table. Another Map Simulator gives river
  provinces +25% starting population. Wind-carried rain with rain shadows appears in mapgen4, Another Map Simulator and
  WorldEngine (sources above).
- **Names that hang together come from structure, not syllable lists.** This holds for O'Leary's keyed morphemes, FMG's
  meaning-based names, Dragons Abound's corpus weights, Epitaph's per-civilisation languages and Vulgar's positional
  inventories (sources above).

## Where Ageforge stands

**Ahead of the family:**

- **Replay of every outside act.** Ageforge replays a world's record, including god acts, seat orders and voicings, byte
  for byte, and `verify` proves it (README lines 388 to 398 for determinism and the record, line 469 for `verify`). The
  family's best is Veridian's byte-identical save and load. Veloren purges on a version change, and Soulash 2's January
  2026 precipitation change altered seeds. Another Map Simulator, GodWright, Civilia, WorldPlan and Fantasy Map
  Simulator say nothing about determinism on the pages read.
- **Calibration against pre-modern history.** Calibration bands sit in game/src/books.rs, and a test keeps pooled worlds
  inside them. No project in the family publishes anything comparable.
- **Simulated depth.** History is simulated from the economy up:
  - Towns send settlers when their land fills, while khalidibnwalid settles at a flat 25% and FMG seeds about three past
    wars per five states.
  - Territory follows town population every year, where FMG and O'Leary assign it once.
  - Trade is recomputed yearly against sieges and closures, where FMG's economy is "a snapshot of one typical day".
  - Named individuals carry demography by people, where khalidibnwalid tracks only rulers and FMG tracks no one.
- **True works with provenance.** Ageforge's works record real events and keep a history of copies, plunder, loss and
  finding. Qud invents causes afterwards, Soulash 2 tracks artefacts only, and URR's paintings are still planned.
- **Long-lived story structures and bounded memory.** Curses of return are kept as long-lived records. Forgetting after
  1,000 years is a published rule, while Dwarf Fortress also culls but publishes no rule.
- **Seats and minds.** Program-driven seats over JSON lines pass to the heir. A voice program is checked against the
  reply's plan, with a fallback. The minds book explains what each network leans towards. No project here has program
  seats or explains its decision-makers.
- **Settings that cannot misread a world.** The world-settings pull request stores only non-default values, stores a
  preset's values rather than its name, and refuses unknown keys (core/src/settings.rs in the settings work, 8 presets).

**What the family has that Ageforge lacks:**

- Participant ids in the chronicle, event collections and named ages. Ageforge's log is (year, minor flag, text)
  (state.rs line 131).
- Rivers (no match in core/src), and terrain that follows the rain: the climate's rain is carried on the wind and leaves
  a rain shadow (climate.rs `setup`), but forest, desert and swamp are placed from independent noise (geography.rs
  `shape`).
- A structured export beyond library.json and metrics.json (the books.rs WRITTEN list).
- Per-people phonology and meaning-based place names.
- A ledger of fallen realms with peaks, per-war reports, a lineage view and long-range series.
- Alerts that stop a run, omens before rare threats, receipts for god acts, and switches for whole systems.
- Escalating truces and a grace period for tributaries (war.rs lines 664, 715, 864 to 881).
- A political layer for player-made maps (landfile.rs is terrain only).
- Any measure of the largest single house's share of thrones. metrics.rs counts thrones only by how a house began
  (`THRONES_KEYS`, line 34), which is how 41 of 49 could pass without a flag.

## Ideas from this family

Value runs from 1 (low) to 5 (high). Effort is S, M or L.

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Store participants as typed ids beside each chronicle line, so pages match by id, not by name | [Dwarf Fortress](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml), [Felt](https://mkremins.github.io/publications/Felt_SimpleStorySifter) | core/src/state.rs `log`; game/src/pages.rs `mentions`; game/src/session.rs | 5 | L | Save version bump. Forgetting must drop references consistently. Snapshot hashes move with the world unchanged |
| Event collections: wars, successions, risings and plagues as arcs with outcomes and their own pages | [Dwarf Fortress](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml), [Soulash 2](https://wizardsofthecode.itch.io/soulash-2/devlog/838101/soulash-2-v0814-battle-reports), [GodWright](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4884560&count=15&maxlength=3000) | state.rs, the war and succession modules, books.rs, pages.rs | 5 | M | Descriptive only if built from events already emitted. Easier after the ids |
| Fold same-kind entries within a year, with filters by kind | [WorldBox](https://superworldbox.com/changelog), [Soulash 2](https://wizardsofthecode.itch.io/soulash-2/devlog) | books.rs chronicle writer; session.rs event list | 4 | S | Rendering only. Search must still find folded names |
| Named ages computed from the world's state, such as one house's share of thrones or the number of realms | [Dwarf Fortress](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml), [Microscope](https://emshort.blog/2011/11/11/tabletop-storygames-microscope/) | books.rs `summary` and chronicle | 4 | S | Thresholds are invented. Must use only data that survives forgetting |
| A story-sifting pass that chooses headlines and notable arcs | [Felt](https://mkremins.github.io/publications/Felt_SimpleStorySifter), [Winnow](https://github.com/mkremins/winnow) | a read-only module in game/src; news.rs; summary | 4 | M | Needs the ids. Matches must be ordered stably |
| Alerts that stop a run between years for tracked people, houses, wars or a failed seat | [GodWright](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4884560&count=15&maxlength=3000), [Veridian](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1462284/v07-released) | session.rs run loop; agents.rs; `track` act | 4 | S | None for replay if it stops only between years. Answers the unnoticed failed agent |
| Rival houses press claims harder against a house holding many thrones or foreign to the realm | [Fantasy Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0) | core/src/titles.rs factions; dynasty.rs `claim_score` | 4 | M | Rules bump. FMS itself made family rebellions shorter and rarer in December 2025 |
| Rivers from priority flood or sink filling, with an adaptive threshold, feeding town sites, names, crossings and maps | [O'Leary](https://raw.githubusercontent.com/mewo2/terrain/master/terrain.js), [mapgen4](https://raw.githubusercontent.com/redblobgames/mapgen4/master/map.ts), [khalidibnwalid](https://raw.githubusercontent.com/khalidibnwalid/map-generator/main/src/game/sim/Simulation.ts) | geography.rs `make_world`; economy.rs `open_site`; map.rs | 5 | M | Rules bump, new golden hashes and recalibration. Draw no new values before existing geography draws |
| Terrain placed from the climate's own wind-carried rain in place of independent moisture noise | [mapgen4](https://raw.githubusercontent.com/redblobgames/mapgen4/master/map.ts), [WorldEngine](https://github.com/Mindwerks/worldengine) | geography.rs terrain rules, reading the rain pass of climate.rs `setup` | 4 | S | Rules bump. The rain pass already exists; the terrain would have to be placed after it. The sort needs a total order. Diagnostic models can underestimate inland deserts ([Songs of the Eons](https://demiansky.itch.io/songs-of-the-eons/devlog/312463/the-climate-woes)) |
| A heightmap template language for landmass and mountain settings and presets | [FMG](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Heightmap-template-editor.md) | geography.rs; settings.rs; new-world form | 4 | M | The default must reproduce today's worlds. Templates go into the record |
| Greyscale heightmap import beside colour-terrain PNGs | [Fantasy Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0), [Another Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0) | map import path; geography.rs; climate.rs | 3 | M | The file must be hashed into the record. Results may fall outside calibration |
| Per-people phonology with keyed morphemes, then meaning-based place names | [O'Leary](https://raw.githubusercontent.com/mewo2/naming-language/master/language.js), [FMG](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Names.md), [Vulgar](https://www.vulgarlang.com/how-it-works/), [Epitaph](https://github.com/mkremins/epitaph) | core/src/tables.rs; a new naming module | 4 | M | Use a separate seeded stream. Every name changes once. Cap iterations |
| A structured legends export (people, houses, realms, works, chronicle with ids) plus a per-cell map CSV | [DFHack](https://docs.dfhack.org/en/stable/docs/tools/exportlegends.html), [legends viewers](https://github.com/Kromtec/LegendsViewer-Next), [FMG](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Data-import.md) | books.rs beside `write_library_json` | 4 | M | A schema is a promise, so version it. Stream writes on large worlds |
| A realm timelapse from a compact yearly border record, or rebuilt offline by replay | [Another Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0) | session.rs century maps; map.rs; map tab | 4 | M | Read-only. Offline replay costs minutes on large worlds |
| A fallen-realms ledger with peaks and cause of fall, a realm lineage page and sampled series | [Another Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0), [Fantasy Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0) | state.rs Realm fields; books.rs `realms_book`; pages.rs | 3 | M | Save version bump. FMS leaked memory from stored history |
| A tributary obedience period and truces that escalate for repeat pairs | [Fantasy Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0) | war.rs `tributaries_year`, truce lines | 3 | S | Rules bump. The numbers are game-tuned, so check a medieval source first |
| A capital-fall crisis feeding the existing moment of weakness | [Fantasy Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0) | war.rs capital capture and `may_fray` | 3 | M | Rules bump. Do not count weakness twice |
| Switches for whole systems and minimum intervals between risings and wars, as settings | [GodWright](https://store.steampowered.com/app/4884560/), [Another Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0), [Fantasy Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0) | settings.rs `Limits`; war, disease and monster modules | 3 | M | Worlds leave the calibrated ranges. Defaults must stay bit-identical |
| God acts that restore a fallen realm or push one into decline | [Galimulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=808100&count=30&maxlength=1500) | core/src/godmode.rs next to `break_realm` | 3 | M | A new act name needs a parser and save version update |
| Counter-driven omens at 25, 50 and 75% of a threat's trigger | [Veridian](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1457989/v06-released) | a words-only module; news.rs; immersion.rs | 3 | M | Must draw no dice. Too many omens become noise |
| Accounts with a side, and works as what an immersive seat can know | [Caves of Qud](https://pcgworkshop.com/archive/grinblat2017subverting.pdf) | works.rs `subject_for`; immersion.rs | 3 | M | Any new draw needs a rules bump. Keep account and record distinct |
| Fork a world at any year | [khalidibnwalid](https://github.com/khalidibnwalid/map-generator) | session and record handling | 3 | S | Replay time grows with the year chosen |
| Terrain-aware roads on an Urquhart graph that reuse earlier roads | [FMG](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/v1.99/modules/routes-generator.js) | trade.rs `lie`; map.rs | 3 | M | Dijkstra cost on 230,000 cells. Rules bump. Check whether distance is squared |
| Culture-typed settlement costs per people | [FMG](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Culture-types), [O'Leary](https://raw.githubusercontent.com/mewo2/terrain/master/terrain.js) | economy.rs `open_site`; tables.rs | 3 | S | Rules bump. Keep a seeded jitter |
| A preset-by-seed sweep reporting founding failures and calibration as rates | [Ultima Ratio Regum](https://www.markrjohnsongames.com/2026/12/07/ultima-ratio-regum-0-11-update-71-were-back-quest-generation-for-0-11-completed/) | settings.rs presets; invariants.rs; calibration bands | 3 | S | Test time. Run the long version outside the default suite |
| A political layer for player maps, with realm export for re-import | [Another Map Simulator](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0) | game/src/landfile.rs; founding | 3 | L | Founding draws change. The record must carry the picture's hash |
| Receipts and previews for god acts | [GodWright](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4884560&count=15&maxlength=3000) | godmode.rs `god_say`; game/src/god.rs | 2 | S | Receipts must be a read-only diff. Previews must not touch the generator |

## Not confirmed

- **Planetary Life.** It has no entry in this family; see [02-artificial-life.md](02-artificial-life.md).
- **Ideas left out or narrowed because their premises were flagged.**
  - Rejection rules and a hostility cap in settings. Dwarf Fortress's 53.11 abort is error handling for a missing raw,
    not world rejection, and Veloren's cap is a guideline.
  - A throne-concentration measure credited to Galimulator and Fantasy Map Simulator. Neither game's pages say it treats
    dominance as a failure. The gap itself is real (see above).
  - Galimulator's "monster-rate slider" and "switches for each catastrophe", which no page shows.
  - The GeoJSON export idea's premises that FMG's .map is undocumented and that watabou's JSON is one-way. The export
    idea above rests on DFHack and FMG's Data-import page instead.
  - That WorldBox's history entries store object references, rather than only updating on rename. This is inference.
- **Dwarf Fortress.**
  - World-generation parameters and the Legends screens (the wiki returned 429).
  - The count of event types.
  - Engravings that refer to history.
- **Caves of Qud.**
  - Current release status and changes to the sultan system after 2017.
  - The village count of about 34 (5 static plus about 29 scattered), which is a sum of fan-wiki averages, not a primary
    source.
- **Veloren.** Its licence (needed before any reuse), and how unloaded NPCs advance.
- **WorldBox.** Whether log entries hold references.
- **Unconfirmed claims about other projects.**
  - Ultima Ratio Regum's per-world meaning of social signs rests on an encyclopaedia entry only. The game's price was
    not confirmed.
  - Galimulator's state transition rules, whether a transcended empire leaves the map, its activity after 2023, and the
    details of succession within its dynasties.
  - Fantasy Map Simulator's corruption, Malthusian and civil-war thresholds, and whether it is deterministic.
  - Another Map Simulator's heir rules, and anything on determinism.
  - GodWright's heir rules, and whether it is in Early Access.
  - Civilia's royal succession and the reason for its version numbering.
  - WorldPlan's release date.
  - Veridian's full list of eleven reports, its licence, and what a tick represents.
  - Undiscovered Worlds' current status (the alpha description dates from Sept 2024).
  - FMG's master-branch formulas (only v1.99 was read), its unresolved licence, the field layout of its .map, and
    whether its route step squares the distance.
  - Tectonics.js's model and dates.
  - Epitaph's year, licence and selection engine.
  - Vulgar's author and internals.
  - The appendix to Annals of the Parrigues.
  - watabou's URL parameters.
- **Projects seen only in search listings:** Dawn of Worlds, AEGIS and Fallowborn.
- **Kenshi's World States:** pages failed to load.
- **Snugug's fantasy-world-generator** (created 30 Nov 2026): README read, internals undocumented, no entry given.
- **Claims removed as wrong or unsupported:**
  - That Worlds - History Simulator stalled at its event layer (the hiatus post gives undisclosed reasons).
  - A Dragons Abound "Greenford" example.
  - That Dragons Abound's terrain descends from O'Leary.
  - That FMG's early design descends from O'Leary.
  - A WebGL2 renderer for mapgen4.
  - A 2008 first edition of How to Host a Dungeon.
  - Ultima Ratio Regum using rarer traits at higher difficulty.
  - A Galimulator star leaving its faction on changing empire.
  - GodWright described as "in the WorldBox style".
  - Soulash 2's map filters as a response to history crowding the map.

## Sources

- [Bay 12 Games, Dwarf Fortress dev log and releases](https://www.bay12games.com/dwarves/)
- [DFHack df.history.xml](https://raw.githubusercontent.com/DFHack/df-structures/master/df.history.xml)
- [DFHack exportlegends docs](https://docs.dfhack.org/en/stable/docs/tools/exportlegends.html)
- [Kitfox devlog,
  52.05](https://kitfoxgames.itch.io/dwarf-fortress/devlog/1063532/siege-update-preview-mod-jam-patch-5205)
- [Kitfox press release, Myth and
  Magic](https://www.gamespress.com/A-new-major-update-to-celebrate-Dwarf-Fortress-20th-anniversary)
- [Game & Guide, Myth and
  Magic](https://www.gamenguide.com/articles/108900/20260828/dwarf-fortress-myth-magic-update-adds-procedural-sorcery-enchantments-magical-research.htm)
- [Game Developer, making of Dwarf Fortress
  (2008)](https://www.gamedeveloper.com/design/interview-the-making-of-dwarf-fortress)
- [Veridian Contraption, itch.io](https://conflict-simulations-llc.itch.io/veridian-contraption)
- [Veridian Contraption, developer page](https://lerugray.github.io/conflict-simulations-llc/veridian-contraption)
- [Veridian v0.3 devlog](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1453986/v03-updates)
- [Veridian v0.6 devlog](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1457989/v06-released)
- [Veridian v0.7 devlog](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1462284/v07-released)
- [Veridian v0.8 devlog](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1466542/v08-released)
- [Veridian v1.1.0
  devlog](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1618910/110-adventure-mode-is-here)
- [Veridian v1.1.1
  devlog](https://conflict-simulations-llc.itch.io/veridian-contraption/devlog/1706765/111-the-wild-telegraphs-its-packs)
- [khalidibnwalid map-generator](https://github.com/khalidibnwalid/map-generator)
- [khalidibnwalid
  Simulation.ts](https://raw.githubusercontent.com/khalidibnwalid/map-generator/main/src/game/sim/Simulation.ts)
- [khalidibnwalid
  WorldFile.ts](https://raw.githubusercontent.com/khalidibnwalid/map-generator/main/src/game/WorldFile.ts)
- [Fantasy Map Simulator, Steam](https://store.steampowered.com/app/3035500/Fantasy_Map_Simulator)
- [Fantasy Map Simulator, Steam news
  feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=3035500&count=40&maxlength=0)
- [Fantasy Map Simulator, roadmap discussion](https://steamcommunity.com/app/3035500/discussions/0/4697909557444273436)
- [Another Map Simulator, Steam](https://store.steampowered.com/app/4424970)
- [Another Map Simulator, Steam news
  feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4424970&count=15&maxlength=0)
- [Galimulator, Steam](https://store.steampowered.com/app/808100/)
- [Galimulator, Steam news feed
  (full)](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=808100&count=30&maxlength=0)
- [Galimulator, Steam news feed
  (summaries)](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=808100&count=30&maxlength=1500)
- [Galimulator, one-way evolution thread](https://itch.io/t/802901/one-way-evolution)
- [Starloader-API
  RegistryKeys.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/registry/RegistryKeys.java)
- [Starloader-API
  ActiveEmpire.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/empire/ActiveEmpire.java)
- [Starloader-API
  Faction.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/empire/Faction.java)
- [Starloader-API
  DynastyMember.java](https://raw.githubusercontent.com/Geolykt/Starloader-API/future/2x/src/main/java/de/geolykt/starloader/api/empire/people/DynastyMember.java)
- [GodWright, Steam](https://store.steampowered.com/app/4884560/)
- [GodWright, Steam news
  feed](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4884560&count=15&maxlength=3000)
- [WorldBox, Steam](https://store.steampowered.com/app/1206560/WorldBox__God_Simulator/)
- [WorldBox changelog](https://superworldbox.com/changelog)
- [Soulash 2, Steam](https://store.steampowered.com/app/2399160/Soulash_2/)
- [Soulash 2 devlog](https://wizardsofthecode.itch.io/soulash-2/devlog)
- [Soulash 2 v0.8.14](https://wizardsofthecode.itch.io/soulash-2/devlog/838101/soulash-2-v0814-battle-reports)
- [Soulash 2 v0.9.15](https://itch.io/devlog/1183829/soulash-2-v0915-impossible-artifacts.amp)
- [Grinblat and Bucklew, FDG 2017](https://pcgworkshop.com/archive/grinblat2017subverting.pdf)
- [Veloren civ/mod.rs](https://gitlab.com/veloren/veloren/-/raw/master/world/src/civ/mod.rs)
- [Veloren rtsim/lib.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/lib.rs)
- [Veloren rtsim/data/mod.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/data/mod.rs)
- [Veloren MR !3517](https://gitlab.com/veloren/veloren/-/merge_requests/3517)
- [Veloren blog](https://veloren.net/blog/)
- [Veloren devblog 245](https://veloren.net/blog/devblog-245/)
- [Felt paper](https://mkremins.github.io/publications/Felt_SimpleStorySifter)
- [Winnow repository](https://github.com/mkremins/winnow)
- [Ultima Ratio Regum, game page](https://www.markrjohnsongames.com/games/ultima-ratio-regum/)
- [URR update
  #69](https://www.markrjohnsongames.com/2026/10/27/ultima-ratio-regum-0-11-update-69-quest-generation-architecture/)
- [URR update
  #71](https://www.markrjohnsongames.com/2026/12/07/ultima-ratio-regum-0-11-update-71-were-back-quest-generation-for-0-11-completed/)
- [FMG repository](https://github.com/Azgaar/Fantasy-Map-Generator)
- [FMG LICENSE](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/LICENSE)
- [FMG Culture types](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Culture-types)
- [FMG burgs-and-states.js
  (v1.99)](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/v1.99/modules/burgs-and-states.js)
- [FMG routes-generator.js
  (v1.99)](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/v1.99/modules/routes-generator.js)
- [FMG Names](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Names.md)
- [FMG Heightmap template
  editor](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Heightmap-template-editor.md)
- [FMG Chronicle](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Chronicle.md)
- [FMG Economy](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Economy.md)
- [FMG Data import](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Data-import.md)
- [FMG Changelog](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Changelog.md)
- [mapgen4 project page](https://www.redblobgames.com/maps/mapgen4/)
- [mapgen4 map.ts](https://raw.githubusercontent.com/redblobgames/mapgen4/master/map.ts)
- [mapgen4 repository API (licence)](https://api.github.com/repos/redblobgames/mapgen4)
- [De-optimizing mapgen4](https://www.redblobgames.com/blog/2025-04-22-de-optimizing-mapgen4/)
- [O'Leary terrain.js](https://raw.githubusercontent.com/mewo2/terrain/master/terrain.js)
- [O'Leary terrain repository API](https://api.github.com/repos/mewo2/terrain)
- [O'Leary language.js](https://raw.githubusercontent.com/mewo2/naming-language/master/language.js)
- [Dragons Abound blog](https://heredragonsabound.blogspot.com/)
- [Dragons Abound, naming
  regions](https://heredragonsabound.blogspot.com/2018/08/the-naming-of-places-part-11-regions.html)
- [Dragons Abound, looking in mirror](https://heredragonsabound.blogspot.com/2019/08/looking-in-mirror.html)
- [Epitaph repository](https://github.com/mkremins/epitaph)
- [Epitaph events.cljs](https://raw.githubusercontent.com/mkremins/epitaph/master/src/epitaph/events.cljs)
- [LegendsViewer-Next](https://github.com/Kromtec/LegendsViewer-Next)
- [LegendsBrowser2](https://github.com/robertjanetzko/LegendsBrowser2)
- [Unexplored 2 world maps, Game Developer](https://www.gamedeveloper.com/design/generating-world-maps-for-unexplored-2)
- [Unexplored 2 launch, RPG
  Site](https://www.rpgsite.net/news/12711-unexplored-2-the-wayfarers-legacy-launches-for-pc-on-may-27)
- [Microscope, Lame Mage](https://www.lamemage.com/microscope/)
- [Emily Short on Microscope](https://emshort.blog/2011/11/11/tabletop-storygames-microscope/)
- [How to Host a Dungeon, itch.io](https://tonydowler.itch.io/how-to-host-a-dungeon-v2)
- [How to Host a Dungeon 2e
  review](https://transitivegaming.blogspot.com/2020/04/how-to-host-second-edition-dungeon.html?m=0)
- [Worlds - History Simulator, event
  generators](https://drtardigrade.itch.io/worldhistorysim/devlog/125289/event-generators)
- [Worlds - History Simulator, hiatus](https://drtardigrade.itch.io/worldhistorysim/devlog/442890/extended-hiatus)
- [Songs of Syx, The World and Beyond](https://songsofsyx.itch.io/songs-of-syx/devlog/157425/the-world-and-beyond)
- [WorldEngine](https://github.com/Mindwerks/worldengine)
- [Tectonics.js](https://github.com/davidson16807/tectonics.js)
- [Undiscovered Worlds blog](https://undiscoveredworlds.blogspot.com/)
- [Songs of the Eons, itch.io](https://demiansky.itch.io/songs-of-the-eons)
- [Songs of the Eons, climate woes](https://demiansky.itch.io/songs-of-the-eons/devlog/312463/the-climate-woes)
- [watabou MFCG 0.7.3
  devlog](https://watabou.itch.io/medieval-fantasy-city-generator/devlog/112574/073-bug-fixes-geojson-export)
- [Tracery](https://github.com/galaxykate/tracery)
- [Vulgar, how it works](https://www.vulgarlang.com/how-it-works/)
- [Emily Short on the Annals of the
  Parrigues](https://emshort.blog/2015/12/07/procjam-entries-nanogenmo-and-my-generated-generation-guidebook/)
- [World Simulator (WorldPlan)](https://emollick.itch.io/world-simulator)
- [Civilia, itch.io](https://bit-of-bitz.itch.io/civilia)
- [Civilia 2.2.0](https://bit-of-bitz.itch.io/civilia/devlog/1807433/220-become-the-god-of-a-faith)
- [Civilia 2.0.0](https://bit-of-bitz.itch.io/civilia/devlog/1699544/civilia-v200-is-out-now)
