# The Rust engine

The game is all Rust: `core/` is the world (its state and every rule that changes it, year by year) and `game/` is
the terminal game, the maps and the books. The original Python engine in `realm_of_ages/` is frozen at the tag
`python-twin-final` (see "The Python twin is frozen" below), and `tools/reference_check.py` still compares the two
engines' statistics, by hand. The history below records how the port was done: the interface it describes is the one
the Python engine used while it still ran the game.

## Architecture (during the port)

- `core/` built the Python extension `realm_of_ages._core` (`bin/build-core`), which the reference checks used until
  the freeze removed it.
- `_core.World` owns everything: the map and climate grids, towns, realms, cultures, characters, houses, monsters,
  ruins, guild, clans, ledgers, the event log, and the random generator (`rng::Pcg64`, NumPy's PCG64).
- Python talks to it through a narrow interface:
  - `World(width, height, state, inc)`: the generator starts where `np.random.default_rng(seed)` starts
  - `step(years)` (the interpreter lock is released while it runs), `year`, `totals()`, `n_characters()`
  - `snapshot(since)` and `grids()`: the whole world as plain dicts and arrays, which `realm_of_ages/bridge.py`
    turns into objects with the Python engine's names, so the TUI, books and maps read it unchanged
  - `events_from(index)`: the chronicle since an index
  - `god(act, args)`: every act of the gods, one dispatcher (`godmode.rs`)
- Saving is a record, not an image: `meta.json` keeps the seed, each advance and each act in order, and loading
  replays it. The Rust world is deterministic, so the replay is exact.
- Data lives in plain structs in vectors indexed by id (`Vec<Town>`, `Vec<Character>`, `Vec<Realm>`), with optional
  per-system data in its own vectors, so a yearly pass is a loop over packed memory.

## Validation

A Python world and a Rust world cannot match event for event: the Python rules iterate sets of strings, whose order
changes between runs. Each slice is instead checked against the Python engine over several seeds on:

- the calibration table (infant and child deaths, age at death, children per woman, deaths in childbirth,
  pandemics, famines, risings, bankruptcies, forced loans, share on the land, poverty, classes, wealth held)
- event counts by kind per century; realm, town and population counts; tier rarity; dragon kills; guild seals
- run time

A slice is done when its numbers sit inside the Python engine's own seed-to-seed spread.

## Slices, in order

| # | Slice | Python modules | Status |
|---|---|---|---|
| 0 | Foundation: PCG64, territory | world (part) | done |
| 1 | Tables and world generation: map, landmasses, resources, first tribes and towns | data, data2, geography, resources, world (init) | done. 8 seeds: map, resources, ruins, 32 tribes with capitals, rulers, kin, houses, bloodlines, territory all inside Python's spread; 5x faster. Clans and the tribes of the Four Tongues (about 30 more people at the start) come with slice 6 |
| 2 | The land's year: climate, harvest, grain, soil, births and deaths of towns, labour, classes, money, trade | climate, economy, markets, populace (part); brought forward: stewardship, the treasury (civics.armies_year), the council (dynasty.council) | climate done (64 runs within 1 se). The land, labour, classes, tax, treasury, council, trade, money and stewardship run in `World.step`: 200 years in 0.4 s (Python's full year: 35 s). Against the full Python world over 3 seeds: towns and people within 5-20%, poverty 0.12 vs 0.11 at year 50 and 0.28-0.39 vs 0.24-0.34 at year 200. Populace (moods, risings, plague): pandemics and big outbreaks match (1-2 per 300 years in both); risings fewer (0-1 vs 1-6) until their causes land (wars, faith, lords: slice 4). 300 years in 0.8 s (Python 70-90 s) |
| 3 | People: characters, skills, classes, levels, legacies, lineage, the heart, youth, mortality, births | characters, skills, lineage, heart, youth, court; brought forward: the dynasty year, opinion, crafts | done. Over 300 years: lovers 325 vs 327, love marriages 206 vs 198, scandals 36 vs 29, sworn vengeance 19 vs 18, coping habits 244 vs 375; royal courts, masterworks and vengeance wars fewer until soulstones, heroes and assassins land (slices 5 and 6) |
| 4 | Realms: dynasties, succession, partition, councils, titles, factions, governance, civics, statecraft, war | dynasty, titles, governance, civics, statecraft, warfare, opinion | done. Over 300 years on 2 seeds against the full Python world: living realms 36 vs 30 and 31 vs 31, wars declared 233 vs 245 and 277 vs 229, battles 1187 vs 1551 and 1774 vs 1190, sieges 141 vs 100 and 243 vs 238, new realms 107 vs 120 and 115 vs 87, towns 812 vs 736 and 704 vs 640, people within 10%; 300 years in about 2 s (Python about 60 s) |
| 5 | Society: crafts, guilds, crime, faith, stewardship, the Wardens' Hall, bounties | crafts, society, stewardship, guild, bounties | done (crafts in slice 3, stewardship in slice 2). Over 300 years on 2 seeds: quests done 1035 vs 1293 and 1274 vs 1029, seal raises 78 vs 102 and 97 vs 65, parties 37 vs 56 and 39 vs 46, great bounties 15 vs 17 and 14 vs 20 |
| 6 | The fantastic: magic, arcana, monsters, dragons, gates, ecology, dungeons, beasts, the Four Tongues, shinobi, heroes, legends, the sea | the rest | done. Over 300 years on 2 seeds: Concord returns 5 vs 5 (both), sightings 93 vs 94, sea monsters 24 vs 20 and 22 vs 21, naval battles 472 vs 402 and 314 vs 340, pirates 75 vs 91 and 94 vs 110, dragon tributes 19 vs 19, wild magic 3 vs 3; 300 years in 6.5 s (Python 34-38 s) before the speed pass |
| 7 | Flip: the TUI and the books read from `_core.World`; the Python engine is retired | session, tui, output, godmode | done. The game, the books, god mode and `python3 -m realm_of_ages` run on the Rust world. Every tab, all 28 acts of the gods, and save and reload (a replay that rebuilds the identical world) checked; the books over 6 seeds at 300 years; 300 years with the books in 10-20 s |

| 8 | The game in Rust: the terminal interface, god mode, the character creator and editor, the books, the maps and saving (`game/`), with no Python at all | tui, session, bridge, godmode, output | done. NumPy's seed sequence ported (`engine::seed_state`, checked on 8 seeds), so every seed grows the same world as before; the pure Rust world and the Python extension give the same 300 years event for event. 300 years with every book and three maps in 4.5 s |

The Python engine stays in the tree as the reference the port was checked against; the game no longer runs it, and
since the freeze nothing in it changes.

## Checking the port again

`tools/reference_check.py` grows the same seeds in both engines and sets their numbers side by side, with a verdict
per row (inside the Python engine's spread, overlapping it, near it, or outside it). Each engine's chronicle is
counted by one classifier (`realm_of_ages.events.classify`), and each engine's own counters must match its chronicle
before anything is compared. The Python engine needs one file back for this: `realm_of_ages/godmode.py`, restored as
it stood at `75d6772` (slice 7 had dropped the `snapshot` that `world.py` still calls). With `PYTHONHASHSEED` fixed the
Python engine is itself deterministic.

At 300 years on seeds 1, 4 and 7 (before the rules-3 changes below) the demography, plague, famine, risings and
class numbers agree; population is 0.38 of Python's and towns 0.64 (the housing and food strain below); wars,
battles and new realms run at about three quarters; sieges, naval battles and bankruptcies run well below.
Since then, rules 3 brought wars level with Python (every realm pair is weighed) and ported two things the Rust world
had missed: courtiers who leave the court to seek glory (`princes_errant`) and the chronicle's lines for a people's
first towns and every twenty-fifth. Still below Python, and not explained by a documented difference: crime events
(about half), magic events (about half to two thirds), and lives events (about 0.6).

## The Python twin is frozen

By the operator's decision of 6 December 2026 (option D of the architecture review: freeze now, retire at a stated
trigger), the Python engine is frozen at the tag `python-twin-final`, the last commit on which `core/src/tables.rs`
was generated from it and CI held the two equal. From the commit after it:

- **`core/src/tables.rs` is edited by hand.** It is Rust's own data now and may differ from the Python data wherever it
  is changed. `core/gen_tables.py` stays in the tree as the record of how the tables were made. Nothing runs it, and
  it refuses to write without `--overwrite`, since its output would undo every hand edit since the tag.
- **CI's `tables` job is gone, and so is `core`'s `python` feature:** the pyo3 extension `realm_of_ages._core`, its
  bindings (`world.rs`, `export.rs`, the `territory` and `pcg64_doubles` functions) and `bin/build-core`. No CI job
  had built it. `realm_of_ages/world.py` falls back to its own Python when the extension is absent, so the reference
  engine runs as before.
- **`realm_of_ages/` is not changed again.** A rule changed in Rust from here on is not mirrored and gets no
  "documented difference" row: the freeze is the documented difference. `requirements.txt` pins the NumPy and SciPy
  the frozen code last passed the reference check with (numpy 2.5.5, scipy 1.18.1, on Python 3.12), so it keeps
  running.
- **The reference check still runs, by hand** (`tools/ci-local.sh --reference`, or CI's `reference` job from the
  Actions tab), against the frozen engine. It compares what both engines still produce: the world at the last year
  (realms, towns, population, migrants, breakaways, fallen realms, the highest tier of magic), war counted from each
  chronicle by the same phrases (wars declared and joined, battles, sieges, naval battles, risings against tyrants),
  and the calibration table (the cohort's deaths and children, pandemics, famines, risings, bankruptcies, forced loans,
  work and classes). What that measures now is how far the Rust world has moved from the engine it was ported from,
  not whether a rule is right: trade (rules 10 on) and every rule after the freeze exist in Rust only, so their
  effects read as changes. Its own cross-checks (each engine's chronicle counts must equal its counters) still check
  the Rust world's books.
- **Retirement:** at rules 22, the second rules version after the freeze, the Python engine, the generator, the
  reference check, its CI job and `requirements.txt` are deleted. The tag keeps them runnable.

What checks a rule instead of the twin: the golden fingerprint and the books pinned per rules version, the world
invariants after every year in test builds, the calibration bands, and paired seeds judged with
`ageforge stats --spread`.


## Speed in long worlds

A world grows: seed 4 reaches 1,700 towns by year 400 and 230,000 characters (living and dead) by year 1000.
`World.phase_times()` gives the seconds spent in each phase of the year, so the slow part is measured, not guessed.

- `State.living` holds the ids of the living in id order, rebuilt each year and appended at each birth. Scans that
  walked every character ever born, many once per realm, walk it instead. The order is unchanged, so the world is
  unchanged: the chronicle of 300 years hashes identically before and after. Check any change like this the same way.
- The sea works out each realm's ports once per pass, not once per realm pair or per monster per realm.
- The snapshot sends the forgotten dead as shades; a shade fetches its full record (`World.character_full`) the
  first time a screen asks for more than it holds.

On seed 4: years 450-500 took 31 s and take 10 s; the mirror at year 700 took 13 s and 8.4 GB and takes 5 s and
2.3 GB; the dynasties book took 26 s and takes 0.5 s.

### Worlds of ten thousand years and more (rules 6, 0.6.0)

Until rules 6 a world could not be run far, for three reasons that had nothing to do with each other.

**It died.** Seed 1 fell from 446,000 people in 826 towns at year 1,750 to 133,000 in 235 at year 6,000, and to
22,592 at year 10,000. Two things only ever accumulated:

- *Ground held by the dead.* `add_town` marks a disc of 3.5 cells that nothing may be founded on, and `destroy`
  never gave it back: 37% of the land at year 250, 95.5% at 3,000. No town could be founded, so every town lost was
  lost for good. `State::reopen_ground` gives a fallen town's ground back, less what its living neighbours hold.
- *The dark that never lifted.* A curse of return that took a throne stayed until a marked hero won with the sworn
  blade, and came back x1.25 stronger every time, so heroes won less and less; while it stood it killed 1.5% of
  every town within 40 cells each year and turned the land to swamp and desert for good; and a world gained a new
  curse every 85 years and kept them all. By year 2,500, 9 of 21 stood triumphant and 44.7% of the land was dead.
  Now a dominion breaks when its lord is dead or off the throne and is spent after one age; the power stops
  growing at the fifth return; the seventh sealing breaks a curse for good; a land bears two at once; and dead
  land mends 3% a year once the dark has drawn back (`State.scar` keeps what the terrain was).

Each was proved by switching it off in a copy (seed 1, people at year 4,000): neither off, 188,671; ground only,
87,542 (more towns for the dark to kill); the dark only, 743,556 but with founding stopped and the towns falling
from 1,051 to 732; both, 0.6 to 0.95 million in 1,300 towns, level from year 1,000. Garrisons, soil, climate, land
curses and monster threat were each switched off too, and none of them was it.

**It kept everyone.** `core/src/memory.rs`: a world remembers `State.memory_years` (1,000). Every 25 years it lets
go of people dead longer than that (the forebears of the living to the third generation and the rulers of
standing realms are kept), of things made longer ago that nothing holds, and of the front of the chronicle and 20
other records; `Forgotten` counts what went, and `metrics()` adds it back, so the totals are the totals of the
whole history. `State.chars` and `State.items` are `Roll`s (`roll.rs`): read and written like the lists they
replace, with a forgotten id reading as a shade ("one long forgotten"), so nothing that still names one can fail.
A realm ended or a town fallen that long ago, and named by nothing kept, gives its place on the roll to the next
realm or town (`free_realm`, `free_town`), which is what keeps the realm x realm tables and every pass over the
realms and towns from growing with the world's age. Forgetting is part of the rules and is decided by the world
alone, so a world replays exactly and `ageforge verify` passes; snapshot format 3 writes the rolls as kept
entries with their ids, and formats 1 and 2 still open (everyone kept, then forgotten on the usual schedule).
The game's `chronicle.md` and `details.md` are written afresh from what the world remembers once as much of them
is out of memory as in it, headed by the count of entries that came before.

**A year got slower without end.** `land_flight` and `crowd_flight` asked every town about every other; they now
ask the nine 25-cell squares about a town (`Near` in `economy.rs`), in the same order, so the world is unchanged.
`fade` (opinions) and `rebuild_living` walked everyone ever born and walk the living.

Measured on 480 x 270, the machine shared with three or four other runs (so the times are high, and comparable
with each other only):

| Year | Seed 1: people, towns alive | Seed 2: people, towns alive | Seed 1 under rules 5 |
|---|---|---|---|
| 1,000 | 616,038 in 1,230 | 556,793 in 1,178 | 283,088 in 632 |
| 2,000 | 571,653 in 1,245 | 669,454 in 1,268 | 415,835 in 818 |
| 4,000 | 506,246 in 1,238 | 887,404 in 1,271 | 188,671 in 382 |
| 6,000 | 594,889 in 1,221 | 687,756 in 1,284 | 132,567 in 235 |
| 8,000 | 668,965 in 1,242 | 556,240 in 1,311 | |
| 9,000 / 10,000 | 744,819 in 1,235 (9,000) | 750,756 in 1,266 (10,000) | 22,592 (10,000) |

At 300 years the medians of seeds 1 to 12 are where rules 5 had them (growth 0.463 -> 0.439, towns 548 -> 552,
food 0.985 -> 1.025); the spread of growth is wider (0.33 to 0.63 against 0.37 to 0.57).

What a world of 10,000 years holds (seed 2): 57,323 people kept of 550,601 born; 88,442 things of 931,062 made; a
chronicle of 154,052 entries, its last thousand years; 3,633 places on the towns' roll for 16,264 towns ever
founded (12,631 places retaken); 710 on the realms' for 4,472 realms (3,762 retaken).

`ageforge run --years 10000 --seed 1` (the machine shared for the first half of the run):

| | Rules 5, 0.2.0 | Rules 6, 0.6.0 |
|---|---|---|
| People at year 10,000 | 22,592 | 953,860 in 1,253 towns |
| Time | 11 min 18 s | 25 min 6 s |
| Peak memory | 1.9 GB | 793 MB |
| On disk | 565 MB | 215 MB |
| `world.snap` | about 590 MB | 172 MB |
| `chronicle.md`, `details.md` | 16 MB, 49 MB | 6.6 MB, 20.9 MB |
| Maps | 100 | 19 and the latest |

The run is slower because the world is alive: 1,250 towns and most of a million people to the end, where the old
world was a remnant from year 6,000 on. `metrics.json` still counts the whole history: 538,109 people born,
25,616 towns founded, 4,952 realms, 1,498,419 chronicle entries.
`ageforge verify` on that world: "the snapshot and the record are the same world, in all 172010199 bytes of it"
(replayed in 22 min 9 s on the machine alone, 133 ms a year on average; peak memory 1.2 GB with both worlds held).

**Under rules 6 a year still got slower, more slowly.** Under one load, seed 2 took 39 ms a year over its first 500 years, 133
to year 1,000, 138 at 4,000, 228 at 8,000 and 282 at 10,000. What is left is the rolls that are not bounded yet:
at year 10,000, houses 52,705 (5.3 a year), ruins 28,099 (2.8), monsters 21,062 (2.1), works 12,596 (1.3). The
phases that grew are the ones that ask every monster or every ruin there ever was, once per town or per hero:
over the 10,000 years, `heroes_act` 185 s, `heroes_resolve` 181 s, `land_year` 180 s, `arcana_year` 165 s,
`bounties_year` 148 s, `ecology_year` 110 s, `expand` 105 s, `armies_year` 94 s. The sites: `nearest_monster` and
`nearest_ruin` (`heroes.rs`), the monsters near a town (`wardens.rs`, `bounties_year`), the spilled monsters per
grand ruin (`monsters.rs`, `dungeons_year`). The towns' roll finds its level (seed 1: 5,032 places from
year 6,500 to 10,000, some 460 of them free at the end; seed 2: 3,633 from 6,500 on); the realms' still creeps
(seed 2: 622 at year 1,500, 710 at 10,000), held by the long-dead rulers of realms that still stand and by the
towns and realms that name them. Giving houses, ruins and monsters the treatment realms and
towns have (a year of ending, `free_*`, `clear_*_place`) is the next step, and until it is done a world of
100,000 years is not a practical run: the year at 50,000 would cost well over a second.

Also still growing, slowly: cycles (43 at 10,000), religions, epidemics, names in use other than towns', and
`pop_log` (one number a year). (Since rules 7, names are freed and epidemics kept to memory; cycles and religions
still grow.)

### Flat years (rules 7, 0.7.0)

**Houses, ruins, monsters and works are forgotten like people** (`core/src/memory.rs`). Each is a `Roll` now. A
house goes when its last member died over a thousand years ago and nothing still names it (no one living or kept, no
standing realm, no curse, no heirloom); a beast dead longer than memory goes unless something still points to it; a
work lost longer than memory goes; a ruin goes when it is older than memory and no one has reached its bottom within
it. The names they held are free again. Seed 2 at year 4,000, kept of ever: houses 6,313 of 21,666, monsters 2,294 of 6,537, ruins 2,940 of
8,461. Names in use at year 4,000: 34,710 before, 18,052 after. A work's history is trimmed to memory, all but its
making (at year 7,000 the 3,929 works kept had held 502,283 lines).

**Every scan of everything there ever was now walks what is alive or near**, each giving the same world:

| ms a year at year 4,000 (seed 2) | before | after | how |
|---|---|---|---|
| `threat_year` (arcana) | 13.1 | 1.5 | each beast's nearness to each town kept between years; only towns founded or fallen and beasts moved or new are worked again |
| `add_town` / `free_town` | 7.0 | 0.8 | the forgetting pass notes which gone towns and realms the remembered name (`State.named`); a new town asks only the living and those born since |
| `routes_on` (markets) | 6.3 | under 1 | a host before a wall asks the cells about it, not every town |
| `migrate` | 3.6 | under 0.5 | a hungry town asks the squares about it (`Near`) |
| `pick_target` (armies) | 5.3 | 2.2 | a rising's seats walked from its realm's own towns |
| `heroes_act`, `heroes_resolve` (year 7,000) | 4.5, 4.3 | 1.5, 1.5 | 33 sites walk the living beasts (`alive_beasts()`) |

`SNAPSHOT_FORMAT` 5 writes `State.named`. Seed 2 over 10,000 years: 38 ms a year at 500, 67 at 1,000, 97 at 2,000,
then between 92 and 139 to year 10,000 (112 at the end, 282 under rules 6). Seed 1 to 10,000 years through the CLI:
17 min 53 s, 719 MB at the peak, 164 MB on disk, and `ageforge verify` passes (129,030,155 bytes).

**100,000 years** (seed 1, `ageforge run --years 100000`): 3 h 3 min 35 s, 1.0 GB at the peak, 251 MB on disk;
779,480 people in 1,226 towns, 24 realms and 27 wars at year 100,000. `ageforge verify` replays it to the same
world, all 159,151,382 bytes (2 h 56 min, 1.4 GB at the peak).

### Risings go home (rules 8, 0.8.0)

**A rising stood in the field for ever.** `pick_target` gives a rising nothing to march on once no seat of its realm
is left on its landmass, and `armies_year` then skipped it before the wear of the march: it never shrank, never
ended, kept the siege it last sat (shutting that town's roads in `routes_on`) and kept its realm's own host in the
field. Seed 2 under rules 7: 120 rebel hosts at year 1,000, 612 at 2,000, 1,395 at 4,000, with 319 sieges standing.

**Now a rising is of its town and its day** (`war.rs`, `armies_year`): its host goes home when the town has fallen
or its rising is over (`moods_year` ends it thirty years on), no one is hanged for it, and the chronicle says so.
Seed 2: 15 rebel hosts at year 1,000, 85 at 2,000, 44 at 4,000, sieges standing 20 to 59; a year at 4,000 costs 57 ms
(60 before). On 12 seeds at 300 years it changes 7 worlds (3, 4, 5, 6, 7, 10, 12); medians before and after: growth
0.439 and 0.440, food per head 1.02 and 1.00, clergy 1.31% and 1.32%, people in towns over 10,000 1.9% and
4.2%. Food per head at year 300 reads
lower on seeds 7 and 10 (0.873, 0.783), a famine year: on either side of it (years 280 to 320) both run 1.01 to 1.07
under both rules. `core/tests/risings.rs` holds it.

### A realm that has ended holds no one (rules 9, 0.9.0)

**Occupation outlived the occupier.** A town taken by siege is occupied (`occupied_by`): it yields six tenths of its
output and its people sour. Only a peace ended it (`end_war`), and only for towns of the two realms at war, so a
realm that ended while it held towns held them for ever. Seeds 1 and 2 under rules 8, from year 500 to 4,000: 49 to
110 towns occupied, 33 to 96 of them by realms that had ended, most of all the occupations there were.

**Now an occupation lasts while there is someone to hold it** (`war.rs`, `lift_occupations`, once a year): a town is
free of a realm that has ended and of one that has become its own. A peace still ends the rest. Seeds 1 and 2, year
500 to 4,000: 14 to 67 towns occupied, none by an ended realm. Fewer realms rise and fall: seed 1 had founded 539
realms by year 4,000 (645 under rules 8), seed 2 483 (715), with as many or more standing at the end (seed 2: 51
against 36) and about as many people. On 12 seeds at 300 years it changes every world; medians under rules 8 and 9:
growth 0.440 and 0.472 (range 0.307 to 0.593), food per head 1.00 and 1.03, clergy 1.32% and 1.25%, people in towns
over 10,000 4.2% and 3.9%. `core/tests/occupation.rs` holds it.

### Trade pays what it moved (rules 10, 0.10.0)

**Trade income came from a formula, not from trade.** `trade_year` gave each pair of realms `0.012 * sqrt(gdp_a *
gdp_b)` times what one held that the other lacked, found by walking every cell of the map, and a quarter of it landed
on the realm's towns as `trade_gain`. `borders_and_diplomacy_with` gave each pair of towns of different realms at
peace whose lands touched `trade += 1` and 2 wealth each. `fleets_year` gave every port `(2 + 1.5 * partners)` wealth
a ship, and a merchant earned `20 + 2 * Mercantile + 1%` of their town's wealth, with half as much again to the town.
None of it had moved a load. Twelve seeds at year 300 under rules 9, pooled: trade gain 4.7% of town income; port
wealth 58,426 gold a year, which is 73% of the world's income; the border bonus 12,240; merchants 86,116.

**Now the markets pay what they moved** (`goods_year` is unchanged and writes only `State.trade`; others read it):
- `trade_year` (no pair formula, no cell walk): a town's `trade_gain` is `GAIN` (0.58) times the gold its market
  sold and bought that year, and `Town.trade` is `BUSY` (18.5) times that plus the dealers' tenth passing through,
  against the town's income, at most 10. A realm's `trade_val`, `trade_net` and `partners` are its sales and purchases
  across its borders, and its crown takes the tolls charged at its gates as customs. `money_year`'s `0.1 * trade_net`
  is unchanged, so its coin now follows the real balance.
- `borders_and_diplomacy_with` keeps its walk (diplomacy and the frontier battles need it) and gives no bonus.
- `fleets_year`: a port gains `PORT_PAY` (4,600) times the sea carriage its ships earned (`Market.shipped`: its quay's
  loads both ways, and the sea crossing of what it landed). Piracy already takes its share as risk on the way.
- `specialists_year`: the merchants of a town share `MERCHANTS_SHARE` (0.3) of its dealers' tenth by Mercantile
  skill, paid `PURSE` (2,700) gold for each gold of it; the town keeps the rest, or all of it where no merchant
  lives, at `TENTH_PAY` (47) wealth a gold. The guild's 5% dues now follow the roads.
- Snapshot format 6: `Market.sales`, `purchases`, `shipped` and `RealmTrade.partners`, all `(since 6 = 0)`.

**Why five constants and not one.** The market's own gold is small beside the flows the old rules made from nothing:
over twelve worlds a year it sells 6,676 gold between towns, its dealers' tenth is 1,264 and its sea carriage 12.
Paid one gold for one (only `GAIN` set) the four band medians stayed inside their noise, but the world did not: town
wealth fell 57% (3.56 million to 1.54 million), warships 82% (2,023 to 364), merchant ships 44%, walls 26%, and a
merchant's purse from 2,022 gold to 3. So each flow that was replaced keeps its world total and only its
distribution changes (the trade design's calibration rule): `GAIN` the trade gain's share of income, `BUSY` the
people-weighted mean of `Town.trade` (1.68), `PORT_PAY` the ports' wealth, `TENTH_PAY` the border bonus and the
merchants' half together, `PURSE` the merchants' income (a person's purse is reckoned far larger than a town's books:
an old merchant took in a year what five thousand townsfolk earn). Each was set on the pooled twelve seeds at year
300, as the mean of the last four runs, since a run differs from its twin by 5 to 7%. Customs are not scaled: at year
300 the old customs were 334 gold a year over twelve worlds against 131 charged now, about 1% of crown revenue.

**The noise is wider than one run.** Three copies of rules 9 with port wealth changed by a part in a billion gave
12-seed medians of growth 0.481 to 0.499, food per head 1.006 to 1.020, clergy 1.18% to 1.32% and people in towns over
10,000 4.5% to 5.0%; the stored rules 9 run (0.472, 1.03, 1.25%, 3.9%) is one draw, with five seeds under 10,000. On 12
seeds at 300 years, rules 9 then 10: growth 0.472 and 0.484, food per head 1.03 and 1.04, clergy 1.25% and 1.16%, people
in towns over 10,000 3.9% and 6.8%. Over 48 worlds a side (each rule and its three copies), pooled medians: growth
0.490 and 0.478, food 1.020 and 1.032, clergy 1.25% and 1.20%, towns over 10,000 4.6% and 5.4% (means 4.6% and 4.4%;
35 and 30 worlds with such a town). No band moves beyond what the copies of rules 9 move among themselves.

**What does change, and stays changed.** The old pair formula grew faster than incomes, so its share rose with time;
the market's prices are in fixed gold, so the share falls. Seed 1, trade gain as a share of town income at years
100, 300 and 1,000: 2.6%, 5.7%, 11.6% under rules 9; 5.9%, 3.7%, 2.9% under rules 10. Over twelve worlds at year 300
warships are about a quarter fewer (1,860 to 1,390) and merchants' purses about a quarter fuller: navies and
merchants now gather where cargo moves. `tests/trade.rs` holds that a town gains only what its market sold and bought,
and that a world whose markets sleep gains nothing from trade.

### Skirmishes are told as skirmishes (rules 11, 0.11.0)

A field host is a thirtieth of the old head count (`MUSTER`), so a chiefdom of a few hundred people fields a handful of
men, and a third or more of all land battles in a 300-year world had fewer than ten men on each side (seeds 1 to 3 at
480 by 270: 40%, 37% and 22%; 3 to 4% had fewer than three). Each was told as "The Battle of", down to "(1 man)
breaks the host of the Dolhold Clans (0)". Now a clash where both sides bring fewer than thirty men (`war::SKIRMISH`)
is told as "A skirmish near Dolhold. The host of ... drives off the host of ... ; none fall.", and a commander killed
in one "fell in a skirmish near Dolhold". Monuments, the books' great battles and the sheet name it "the skirmish at
Dolhold" (`war::clash_name`). It is fought, counted and remembered exactly as before: the same draws, the same losses,
the same entry in `battles_fought`, and `tools/reference_check.py` counts it as a battle. A host that took the field is
kept and told as at least one man, where its count once rounded to none, and the world keeps each side's count
rounded to the nearest man, as the chronicle tells it (it once kept it cut down). The world's counts at seed 3 are unchanged;
only its fingerprint moves, because the chronicle's words did. `tests/battles.rs` holds both kinds apart.

### Strategic goods are a supply (rules 12, 0.12.0)

Measured against rules 10; rules 11 changed only the words of small battles, so its worlds grow as rules 10's do.

**A realm had a strategic good only if it held the deposit.** Steel and Silversteel wanted iron on the realm's land,
cavalry horses or war beasts, War Mages mana crystals, and a navy built at full pace only with timber of its own,
however much of each its markets bought. And a realm declared a resource war on a neighbour for the first strategic
deposit the neighbour held and it lacked, bought in or not. Twelve seeds at year 300 under rules 10: in a mean year
5.9 realms had a seat supplied with iron and no iron of their own (8.3 held it), 5.2 horses (12.1), 6.0 war beasts
(9.7), 3.6 timber (14.1).

**Now a supply counts as a deposit** (`Realm::has_resource`):
- `realm_resources` copies `Realm.supplied` from the markets beside `Realm.held`: a bit for each good whose want at
  the realm's seat was half met last year, or of which it holds a year in store (`RealmTrade.supplied`, kept since the
  markets were built). Last year's, since the year's markets run after it; a realm with no town has none.
- Only a strategic good stands in for its deposit (`goods::strategic`: iron, horses, war beasts, brightsilver,
  adamantine ore, mana crystals, timber, dragonbone). Gold and silver are no good, a sacred grove yields herbs and
  ancient wood is a material, so those are held or not as before.
- `craft` (`NEEDS_MATERIAL`), the regiments `civics_year` may raise, and the timber `fleets_year` builds with ask
  `has_resource`: held or supplied. Dragonbone still needs the crown's own bones as well, so its supply changes
  nothing there.
- `cb_against`: a realm marches for a strategic deposit it neither holds nor is supplied with. One that buys its iron
  no longer marches for it; one cut off from its sellers does.
- Snapshot format 7: `Realm.supplied (since 7 = 0)`. A world saved before it reopens with none, and has its supply
  again at the start of its next year, before anything reads it.
- Left for later steps: `labour_year`'s mine and craft jobs (`MATERIAL`, `MINERAL`) count the town's own worked cells,
  which no purchase digs, and the housing factor's timber and stone is the materials step.

**What moved.** Twelve seeds at 300 years, medians, rules 10 then 12, with in brackets the same twelve under two
harmless nudges (one town's people a part in a billion more, another's a part in a billion less), which moved every
seed:

| Measure | Rules 10 | Rules 12 |
|---|---|---|
| Crafts in Steel or a finer metal, a world | 2,725 (3,380; 2,273) | 4,954 (4,863; 4,238) |
| Masterworks, a world | 1 (0; 0) | 2 (2; 0.5) |
| Wars a century | 265 (268; 253) | 265 (270; 260) |
| Resource wars a century | 108 (108; 110) | 103 (101; 105) |
| Resource wars in 300 years for horses, a world | 66 (71; 71) | 53 (58; 56) |
| for war beasts | 51 (51; 52) | 44 (49; 47) |
| for iron | 36 (32; 34) | 26 (32; 30) |
| for mana crystals | 21 (23; 24) | 29 (28; 26) |
| for ancient wood | 14 (16; 14) | 23 (17; 19) |
| Growth, % a year | 0.484 (0.496; 0.474) | 0.449 (0.494; 0.507) |
| Food per head | 1.035 (1.034; 1.034) | 1.015 (1.035; 1.024) |
| Clergy, % of people | 1.16 (1.22; 1.21) | 1.26 (1.24; 1.21) |
| People in towns over 10,000, % | 6.8 (4.4; 5.1) | 5.5 (5.7; 6.6) |

Crafts in the gated metals rise by half and more, outside the nudges. The four bands stay inside what the nudges
move among themselves. Wars do not fall: the cause a realm names is a reason found for a war already decided, so a
realm that no longer lacks iron names the next deposit it lacks (mana crystals, ancient wood, gold). Taking every
deposit that is not a strategic good out of the causes as well (no wars for gold, silver, groves or ancient wood) was
tried and dropped: resource wars fell to 88 and 92 a century and wars a century stayed at 266 and 274. Regiments are
too rare by year 300 to read: cavalry 0.005 a year in all realms under rules 10 and 0.06 under 12, War Mages none in
either. At 1,000 years (twelve seeds, one nudge each): gated crafts 35,244 and 37,978 then 46,276 and 49,108;
cavalry 0.39 and 0.49 then 0.57 and 0.41; masterworks 2,593 and 3,983 then 2,823 and 3,620; wars a century 287 and
368 then 247 and 265, whose spread is too wide for two runs a side to say. War Mages are still none: their gate is
the court mage's tier, not the crystals. `tests/trade.rs` finds, in real worlds, a realm with no iron whose seat bought
enough of it and has iron, and one whose seat bought none and has none.

The golden world (seed 3, 40 years at 120 x 68) and its books are the same bytes with and without this rule: in that small world
no answer the new gates give changes anything it records in forty years. Both are stored again under the new version;
seed 3 at 480 x 270 parts from rules 10 before year 40.

### Bought food is eaten (rules 13, 0.13.0)

**The markets bought food and nobody ate it.** Since the markets were built a town short of food has sent for grain,
fish and meat (`trade::wants_and_makes`: what harvest, carts and granary leave short of its need, to `BOUGHT_MOST`, a
tenth of it, at most), and a town with more than 1.06 of its need has offered the rest. The loads moved, were priced
and paid for as trade gain, and spoiled at the year's end: the buyer's `Town.food` never saw them and the seller's
never lost them. And the great markets (`great_markets`: the greatest town of each landmass of 3,000 or more) took
grain from every town about them into `Town.food` and recorded it nowhere but the market town's `seat_grain`.

**Now** (`economy.rs` `town_year`, a step between the markets' year and eating):
- A town eats what its market bought of the three foods this year, up to `BOUGHT_MOST` of its need (`Town.fed`), and a
  town's market's sales of them leave its own table. A load of food is one person's food for a year, the unit
  `Town.food` counts in, so a load is one of `food`. A seller sells only what it holds over 1.06 of its need, where
  fertility and the lean deaths no longer move, so it gives up only what it would have stored. The cap rarely binds:
  the want was already capped there, and only the buyer's season of cover can take it past.
- `great_markets` keeps its rule and its share, and its purchases go into the markets' books once the bought food is
  eaten (`State::grain_market_books`): sold by each town and bought by the market town, priced at the seller's own
  price of grain (the lowest grain is priced at, where it asks none), and across a border as exports and imports. It
  is made, sold and used in the year, so the books balance. Since rules 10 a sale pays trade gain, so these now do;
  coin moving with them is a later step.
- `famine_news` ends with what came to the worst town or why none did: ", which bought what grain it could from X"
  (" over the sea" from another landmass), ", whose road from X was shut by the war with Y", ", where the siege let no
  grain through", ", whose harbour the blockade had shut"; then the hungry town that ate the most bought food names
  its seller ("; Z bought what grain it could from X"), or, where none ate any, "; no town in reach had grain to
  spare". The words `tools/reference_check.py` counts famines by come before it, untouched.
- Snapshot format 8: `Town.fed` and `State.fed_famines` (town-years a famine was eased, and kept away, by bought
  food: totals for checking, as `grain_moved` is), both `(since 8 = 0)`.

**What moved.** Twelve seeds at 300 years, medians, rules 12 then 13, with in brackets the same twelve under the two
harmless nudges of rules 12 (one town's people a part in a billion more, another's a part in a billion less):

| Measure | Rules 12 | Rules 13 |
|---|---|---|
| Growth, % a year | 0.449 (0.495; 0.507) | 0.473 (0.468; 0.478) |
| Food per head | 1.015 (1.035; 1.024) | 1.036 (1.019; 1.035) |
| Clergy, % of people | 1.26 (1.24; 1.21) | 1.28 (1.32; 1.26) |
| People in towns over 10,000, % | 5.5 (5.7; 6.6) | 6.1 (4.6; 4.7) |
| Famines a century | 4.5 (3.7; 3.5) | 3.7 (3.3; 3.7) |
| Town-years of famine a century | 1,682 (1,585; 1,433) | 1,567 (1,351; 1,454) |
| Starved a century | 19,990 (18,130; 17,670) | 18,660 (17,220; 17,100) |
| Food grown per head, the whole run | 1.026 (1.029; 1.030) | 1.023 (1.031; 1.024) |
| Bought food eaten, share of food on the table | none | 0.046% (0.041%; 0.042%) |
| Town-years a famine was eased, a world in 300 years | none | 890 (790; 844) |
| Town-years a famine was kept away | none | 164 (137; 166) |
| Trade gain, share of town income | 5.0% (4.9%; 5.1%) | 5.3% (4.8%; 5.2%) |

Every band stays inside what the nudges move among themselves; famines and the starved lean down without leaving
it. About one town-year of famine in five is eased and one in thirty kept away, but bought food is half a thousandth
of what is eaten: what is on offer, not the cap, holds it small. With `BOUGHT_MOST` at 0.3 the eaten share rose only
to 0.057% and famines a century did not move (4.0), so the cap stays at a tenth and nothing was calibrated. The great
markets' grain is 0.9% to 1.5% of the food on the tables and, at the sellers' prices, about 7% of the world's sales
(5% to 11% by world), which the trade gain's share takes in within its own spread; `GAIN` was not set again. At 1,000
years, famines a century for seed 1 were 4.0, 4.7 and 10.3 (plain and the two nudges) under rules 12 and 10.5, 9.6
and 8.9 under 13; for seed 2, 10.5, 13.8 and 13.9 then 8.9, 10.5 and 12.0. A world's count follows its size (a famine
is told when a thousand die), and two seeds a side cannot tell these apart. `tests/trade.rs` grows a year of a real
world twice, its markets awake and asleep, and holds that a hungry town that bought food had exactly that much more on
its table (capped), and was less hungry, and one that bought none had no more.

The golden world (seed 3, 40 years at 120 x 68) is a different world under this rule (595 characters where there were
565, 68 towns where there were 69), and its books are stored again with it.
### The market reaches the chronicle (rules 14, 0.14.0)

**The markets said nothing.** Prices rose and fell against their twenty-year norms, wars and blockades shut the roads
and quays the goods came by, and a seat could lose the horses its riders were counted as having, and no line of the
chronicle told any of it. `Market.told` was kept from the start and never written.

**Now the criers tell it** (`criers.rs`, `State::cry`, the last step of `goods_year`), filed under a new kind,
`"trade"` (added at the end of `prose::KINDS`, so the counts of forgotten entries an older world keeps by position stay
true):
- **A price doubles** (a major line): "**Salt doubles in price in Kingsstead.** Marbridge, which sold it salt, has
  little to spare." **A price collapses** (minor): "Salt is cheap in Aldbury now that Edmere sends it." Only in a
  town over 2,000 people or a seat, only for the necessities and strategic goods its own people want (salt, timber,
  iron, horses, mana crystals: the foods are the harvest's to tell, and the goods only a seat wants are the dearth's),
  over twice or under half the town's norm. A town's prices are told once in 20 years; the world tells at most the six
  largest moves of a year that have a cause.
- **No line without a cause.** A rise is told with the first that holds: the town is besieged (the realm named); the
  ports its goods came through are blockaded; the road it bought by is shut by a war (the realm and the years named);
  pirates or a sea beast take over a fifth at a harbour on the way (the sea and the beast named); a calamity (named)
  or raiders have stopped the caravans (`trade_shock`, until now read only by the routes); the seller has fallen; the
  seller has little to spare. A fall is told when a new seller sends the good, when the town has come to make its own,
  or when its seller has more than it can sell. An embargo, fourth in the design's order, is an act no one can lay yet.
  The way a town bought each good by is kept in its market (`Market.way`: the seller, the first town on the way, the
  year; `by_sea`), and is a cause only while it is under twenty years old.
- **A dearth** (major): "No horses reach the court of the Ogggrub Warband at Ogggrub; its riders go unmounted. The road
  from Muggrub has been shut three years by the war with the Grashskar Warband." It begins when a seat meets under a
  quarter of its want of a strategic good the year after its realm was supplied with it (`RealmTrade.supplied`, the
  mask the gates of rules 12 read), and is told in its third year if it still holds, with its cause, never for a good
  the realm holds a deposit of, a realm and good once in thirty years (`Trade.dearths`), one line a year in the world
  (the most populous seat first; a realm's goods that share the cause go in one line).
- **A new source** (minor): "Spices of Zugshagthak cross the Straits of Normar to the markets of Gorburz." A good first
  sold over more than four links to a market that had no seller of it, once for a town and good ever (`Market.far`), the
  farthest one a year; foods and made goods are not told.
- **A road or a sea shut** is never a line of its own: a war's entry ("... declares war on ..." and "... joins the fight
  against ...") ends with the busiest of last year's 128 lanes that a road between the two realms carried ("The road
  that brought wine from Thornwick to Oxton is cut, and 14 others with it."), and a naval battle that blockades a
  realm's ports ends with what no longer comes by sea ("Salt from Dunmere no longer comes by sea to Cormoor"). Each
  lane keeps the towns along its way (`Lane.way`). A siege has no entry when it begins (only "... after a siege." when
  it ends, which `tools/reference_check.py` counts by those last words), so a siege is told as a cause instead.
- `game/src/news.rs`: a price lead is known by " in price in " (`PRICE_LEAD`), weighed as a war and filed under
  "trade"; a new stop, "trade" ("a price doubles in a town"), is off by default. The chronicle's kind filter and colours
  gain "trade".

**Words only.** The criers draw on neither generator and write only the chronicle and their own memory. Twelve seeds at
480 x 270 for 300 years end with the same people (to the last bit), towns, realms, characters, items, town wealth,
realm gold and every market's prices and stocks as under rules 13, and the same count of every other line;
`tests/chronicle.rs` grows one world with its criers quiet (`Trade.quiet`) and one with them speaking and finds the
same world and the same chronicle less the markets' lines.

**How much is told**, twelve seeds at 480 x 270, 300 years, lines a year (the most in any one year):

| Line | Mean of the twelve | Range of the twelve |
|---|---|---|
| A price doubles | 0.12 | 0.05 to 0.18 (most 1 to 5) |
| A price collapses | 0.20 | 0.06 to 0.30 (most 2 to 5) |
| Both, the most in any one year | | 2 to 5, under the six allowed |
| A dearth | 0.53 | 0.41 to 0.68 (most 1) |
| A new source | 0.60 | 0.52 to 0.67 (most 1) |
| A war's entry naming a road cut | 1.18 | 0.95 to 1.37 |
| A battle's entry naming what no longer comes by sea | 0.64 | none (seed 8, no sea trade) to 1.00 |

Tuned from the first draft on the same seeds, which told 3.1 to 4.9 dearths a year (32 in one year) and 1.5 to 1.9 new
sources: half of the falls in a seat's supply end within a year (its buyers leave a seller the year it runs dry and
come back the year after), so a dearth waits two years and needs a cause; and a new source must reach a market that had
none of the good. The chronicle had about 13 major and 66 lines in all a year on seed 1; these add about 0.7 major and
0.9 minor.

Snapshot format 9: `Market.way`, `by_sea` and `far` (a world saved before reads every good as told far, so it does not
announce every far seller at once), `Lane.way` and `Trade.dearths`, all `since 9`, all bounded by the living towns, the
goods, the 128 lanes or thirty years.

### Comforts and materials are supplied (rules 15, 0.15.0)

Measured against rules 13; rules 14 changed only the chronicle's words, so its worlds grow as rules 13's do.

**What a town was supplied with changed nothing but its books.** Since the markets were built every town has sent
for wine, spices, furs and silk, salt, herbs, timber and stone, and `Market.supply` has held the share of its want of
each that it met in the year (what it used, made at home or bought, over what it wanted; 1 where it wanted none). No
rule read it. A town's burghers were as happy, its court as grand, its granary as tight, its sick as many and its
houses as quickly built whether its roads brought it everything or nothing. And `Town.res_wealth` (1.5 a cell of a
"wealth" or "treasury" resource) was read by nothing, while the crown's mine royalties were a tenth of the gold and
silver the realm's cells gave, a count of cells.

**Now** each rule reads a town's share of a good against the world's mean town. A term is a weight times the town's
share less the mean share over the towns the rule visits that year, so the mean town feels nothing, the terms sum to
nought over the world, and only who feels it changes. `State::above_mean` (`trade.rs`) works every one of them out:
over the towns with a market, unweighted where the rule sets a town's or a court's number (a mood, a grandeur), and
weighted by people where it scales something counted in people (a store, the sick, houses). A town without a market,
and every town while the markets sleep, reads as the mean town. No random number is drawn.
- **Comforts** (`populace.rs` `moods_year`): the burghers' mood gains `COMFORT_MOOD` (10) for each share of their
  comforts (wine, spices, furs and silk alike) met above the mean town's, and `WARES_MOOD` (4) for wares. The mood moves
  three tenths of the way a year, so a comfort that stops coming sours a town over a few years. `Town.mood_b` feeds no
  other rule yet: this one is on the record, in the export, and changes nothing else.
- **A court's grandeur** (`court.rs` `court_year`) gains `GRANDEUR_LUXURY` (25) for each share of its seat's want of
  the seven luxuries met above the mean court's (the courts the year keeps, unweighted). The cap at 100 stays, so a
  court already at the cap gains nothing by it. Grandeur feeds the ruler's legitimacy and the court's standing.
- **Salt** (`economy.rs` `town_year`): a granary keeps `0.95 + SALT_KEEP` (0.03) times its town's salt above the mean
  town's, by people, of its store over the year (before the wet takes its part). The plan's salted fish and meat are
  not here: the foods are a year's flow in the markets (they keep nothing), so there is no fish or meat to salt.
- **Herbs** (`populace.rs` `plague_year`): the share of a town that sickens in a pestilence, and so of those who die
  of it, is cut by `HERBS_CURE` (0.2) times its herbs above the mean town's, by people, and raised below it. Who
  catches it, its immunity after and where it spreads are not herbs' to change, so no draw's odds move.
- **Building materials** (`economy.rs` `labour_year`): the housing rate's factor of materials, 1 where the realm holds
  timber, stone or ancient wood and 0.6 where it holds none, gains `BUILD_SUPPLY` (0.4) times the town's timber and
  stone (three to one, as the people want them) above the mean town's, by people. A town of a treeless realm on a
  good timber road builds about as fast as one in the woods, and a town whose roads are cut builds slower.
- **Mine wealth is earned**: `Town.res_wealth` is what the goods of the town's deposits sold to other towns for this
  year, at its own price. `money_year` keeps the world's royalties at what the old rule paid (a tenth of the bullion
  mined by the realms that strike coin) and shares them among those realms by their towns' `res_wealth`, so a realm
  whose mines, quarries and vineyards sell takes them. Where no deposit sold anything it is the old rule. The bullion
  still mints the towns' coin as before; coin moving with trade is a later step.
- No saved state is added (`res_wealth` was saved already), so the snapshot format stays 8.

**What moved.** Twelve seeds at 300 years, medians, rules 13 then 15, with in brackets the same twelve under the two
harmless nudges (one town's people a part in a billion more, another's a part in a billion less):

| Measure | Rules 13 | Rules 15 |
|---|---|---|
| Growth, % a year | 0.473 (0.468; 0.478) | 0.495 (0.471; 0.512) |
| Food per head | 1.036 (1.019; 1.035) | 1.028 (0.996; 1.005) |
| Clergy, % of people | 1.28 (1.32; 1.26) | 1.24 (1.21; 1.30) |
| People in towns over 10,000, % | 6.1 (4.6; 4.7) | 2.0 (5.8; 4.9) |
| Risings a century | 5.2 (4.3; 3.7) | 5.8 (5.0; 5.5) |
| Court grandeur, mean | 61.4 (51.3; 59.1) | 56.9 (56.0; 64.8) |
| Peasants' mood | 12.3 (12.7; 12.7) | 13.3 (12.0; 11.9) |
| Burghers' mood | 16.1 (16.0; 16.3) | 16.7 (16.1; 16.1) |
| Rulers' legitimacy (the nobles' view) | 75.3 (76.0; 75.2) | 76.3 (75.5; 75.3) |
| Houses built a year, per head | 0.0207 (0.0209; 0.0209) | 0.0210 (0.0210; 0.0209) |
| Mine royalties a year, the world, gold | 0.44 (0.31; 0.47) | 0.58 (0.55; 0.52) |
| Realms paid royalties in a year | 3.8 (4.5; 4.1) | 14.2 (13.4; 14.0) |
| Share of the year's royalties to the realm paid most | 0.43 (0.44; 0.53) | 0.31 (0.33; 0.30) |

Every band stays inside what the nudges move among themselves; growth leans up (nine seeds of twelve, about one and
three quarter standard errors) without leaving it. The world's royalties are the old rule's to a part in 10^12 in
every year of every rules 15 world, so their median's move is the worlds' own (one world's yearly royalties run from
0.09 to 1.3 gold under either rules); what the rule moved is who is paid: about fourteen realms a year where four were,
and the realm paid most takes under a third where it took near half. How far a term moves a town (its spread across
the towns, a standard deviation): the burghers' mood 2.1 for comforts and 0.3 for wares; a court's grandeur about 1
(the seats are much alike, near an eighth of their want of luxuries met); a granary's keep 0.012; the share that
sickens 3.5%; the building factor 0.10. The largest world mean of any term in any year of the 36 runs was 2e-14 of a
mood point. At 1,000 years, risings a century for seed 1 were 63, 76, 70, 21, 10, 56 and 49 under rules 13 (plain and
six nudges) and 20, 41, 55, 31, 29, 54 and 19 under 14; for seed 2, 66, 48, 44, 62, 57, 80 and 41 then 54, 54, 52, 76,
50, 74 and 44. A long world's risings swing by a factor of seven with a part in a billion, and these sit inside it.
`tests/trade.rs` sets a real world's moods twice, reading the markets and with them asleep, and holds that a town
supplied with comforts above the mean is happier by exactly the term, one below it less happy, and that the terms,
and every other share a rule of comfort reads, sum to nought over the world.

The golden world (seed 3, 40 years at 120 x 68) is a different world under this rule (543 characters where there were
595, 74 towns where there were 68), and its books are stored again with it: read beside the rules 13 books, every book
but the tracked list changes because the history does, the tables are whole and no number is out of its place. No
court is kept in that small world in 40 years, so the realms book shows none.
### Merchant houses and trade leagues (rules 16, 0.16.0)

Drafted and measured against rules 14, beside comforts and materials (rules 15), which landed first; the bounds and
the tests below run on the rules 16 tree.

**Merchants had no families and ports had no allies.** Since rules 10 a merchant has been paid from the dealers'
tenth of the town they live in, but a merchant taken up from nothing has no house and never marries, so a merchant
family was one person and their fortune died with them; the crown's credit knew nothing of them, and a forced loan
took from the towns' coin alone. The ports of a sea traded with each other on the same terms as with anyone.

**Merchant houses** (`crafts.rs`; no new kind of thing, a house is a `House`):
- A family (a house, or a houseless merchant alone) **holds a market** when its merchants there have half the
  merchants' Mercantile skill (so take at least half the merchants' share of its tenth) and the market's tenth is
  three times the world's mean (`HOLDS`, `BUSY_MARKET`). `Trade.houses` keeps the families holding one and the year
  they began; a family that holds none is dropped. Its income is unchanged: it follows the goods through the towns
  its merchants live in, so a house with merchants in three busy towns earns on all three.
- Twenty years unbroken (`RISES_AFTER`) and it **rises**, once a house, one a year in the world, told by the criers:
  "**The Azgob Blood is master of the mana crystal trade in Grashthak.** Its factors trade in Gornar and Durzthak as
  well." A houseless merchant founds a house as they rise, named for them or their market (no draw). `House.merchant`
  keeps the year and the market.
- While it holds a market it is **great**: the lenders of its realm's crown carry a quarter more for each (two at
  most: `credit_line` and `money_year`'s line), and a merchant the realm takes up from nothing is born into it, its
  factor (only the house id given to `make_character` changes; no draw moves). The **fall** is automatic: a house that
  no longer holds a busy market lends and gathers factors no more.
- A **forced loan robs it first** (`crisis`, `rob_great_houses`): its merchants in the realm lose half their purses,
  the line names it ("seizes 1,234 gold from the merchants and guilds, House Varn first, against promises no one
  believes"), and its twenty years begin again.

**Trade leagues** (`trade.rs` `leagues_year`, after the markets' year; no draw):
- A port's sea freight is smoothed over ten years (`Market.busy`) and each sea's five busiest are marked
  (`Market.top`). A league **rises** on a sea with none (and none ended there within thirty years) when three or more
  ports of two realms or more have been among the five thirty years and none of their realms is at war with another.
  At most one a sea; `Trade.leagues` keeps the living and the last 64 that ended. Ports thirty years among the busiest
  join later, twelve at most.
- It **does**: no toll between members. A road between two members tolls nothing, and each living league is a place of
  its own in the routes, its waters, joined only to its members' quays, with their carriage and risk but no toll or
  dues, so loads between members cross untaxed while loads from anyone else still pay at the quay. A league's quay
  shares its port's harbour room, so a league adds no ships. Members' harbours lose half what pirates and sea beasts
  take (convoys). Its seat is the member with the most passing through it, and its town page has a LEAGUE section.
- It **bites**: when a member's crown took a forced loan the year before (`State.stats_forced`, which `crisis` writes
  only when coin was taken; `last_forced` is set even when nothing was, so the design's one-line memory in `crisis`
  was not needed), or a realm with a port on the sea that is no member begins to protect its trade, it shuts that
  realm's harbours on its sea for five years and puts its ports out, told once: "**The Compact of Marhalwick shuts
  the harbours of the Kingdom of Marwelhaven**, whose crown has seized its merchants' gold: no ship of the league will
  put in on the Gulf of Norheim Isle for five years. Marwelhaven is put out of the league." This is the only embargo
  the world lays by itself; one grudge at a time, and walls already answered are not answered again while they stand
  (a league remembers a walled realm while its ports are shut).
- It **ends** under three members, told once with the cause of the last departure: a member town fell or left the
  sea's ports, a war between two members' realms (the side with fewer members leaves), a robbing crown's ports put
  out, or its freight fell under a tenth of the sea's busiest port's.
- Snapshot format 10: `League`, `Trade.leagues`, `Trade.houses`, `Market.busy`, `Market.top`, `House.merchant`, all
  `since 10`, bounded by the seas, the busy markets and the 64 ended.

**What moved.** Twelve seeds at 300 years, medians, rules 14 without and with houses and leagues, with in brackets the same twelve under the two
harmless nudges (one town's people a part in a billion more, another's a part in a billion less):

| Measure | Rules 14 | Rules 14 with houses and leagues |
|---|---|---|
| Growth, % a year | 0.473 (0.468; 0.478) | 0.492 (0.465; 0.487) |
| Food per head | 1.036 (1.019; 1.035) | 1.026 (1.020; 1.028) |
| Clergy, % of people | 1.28 (1.32; 1.26) | 1.29 (1.25; 1.32) |
| People in towns over 10,000, % | 6.1 (4.6; 4.7) | 5.9 (5.3; 4.5) |
| Richest merchant family's share of merchant gold, mean of the decades | 0.235 (0.231; 0.243) | 0.250 (0.244; 0.235) |
| Forced loans a century | 1.34 (1.83; 1.67) | 1.33 (1.17; 1.50) |
| Bankruptcies a century | 0 (0.17; 0.67) | 0 (0.33; 0) |
| Leagues alive, mean of the years | none | 0.45 (0.34; 0.40) |
| Leagues founded, ended, embargoes laid, in 300 years | none | 4.5, 3.5, 3.0 (4.5, 3.0, 2.0; 5.0, 3.5, 3.0) |
| Merchant houses risen | none | 5.0 (5.0; 4.5) |

Every band stays inside what the nudges move among themselves. Sea trade starts late (on seed 1 no quay ships before
year 250), so at 300 years leagues are young. Seeds 1 and 2 at 1,000 years, each plain and under ten nudges: 24 to
56 leagues founded and nearly as many ended, 12 to 57 embargoes, 9 to 20 houses risen, never two living leagues on
one sea and never more than 56 in the list. Leagues are short-lived (most end in a war between two members' realms,
then a robbing crown's expulsion). The same eleven worlds a seed without and with them read alike at 1,000 years:
growth 0.245 and 0.249 against 0.233 and 0.232 (medians; rules 14 ranges from 0.146), forced loans a century 11.4
and 13.2 against 11.8 and 11.0, bankruptcies 1.7 and 1.6 against 1.5 and 1.3.

The golden world (seed 3, 40 years at 120 x 68) has no sea trade and no house rises in forty years: the same world,
stored again under the new version. Of its books only `trade.md` changed, by its two new sections.

### Lots and god acts (rules 17, 0.17.0)

**Singular things never crossed a border, and the gods could not touch a market.** An item stayed in the market of
the realm that made it, soulstones and monster parts were found at home or not at all, and books spread only by their
own copying. A god could start a war or a famine but could not shut a road, forbid two realms their trade, flood a
market or blight a land's making.

**The lots** (`Trade.lots`, cleared each market year; one table in `trade.md`):
- Each realm keeps its three largest **partners** by the worth of what its towns sold to and bought from theirs that
  year (`RealmTrade.top`, ties by realm id). `lot_sellers` gives the partners that stand, are under no embargo with it,
  and have sent it no lot of that kind, nor taken one from it, this year: **one lot of a kind between two realms a
  year at most**.
- **Items** (`crafts.rs` `market`, `buy_abroad`): a buyer who finds nothing at home looks in its partners' markets and
  takes the best it can pay for at the item's value and the tariff (none without Coinage, 3%, 10% when its realm
  protects its trade). The maker and enchanter are paid as at home; the tariff goes to the buyer's crown as customs.
- **Soulstones** (`buy_soulstone`, before an enchanter works): an enchanter of the second tier or above with no stone
  has its crown buy one from a partner holding two or more, at 50 gold times three to the tier, crown to crown.
- **Monster parts** (`monsters.rs` `buy_part`, in the scribes' year): a crown whose scribes need hide, ash, horn or
  scale at the third tier or above and hold under a fifth of a measure buys one measure from a partner holding more than
  two, at the soulstone price of the part's tier.
- **Books** (`works.rs` `books_abroad`, after the art year): along the year's 128 busiest lanes, busiest first, one
  treatise, chronicle or epic with fewer than 40 copies is copied into the other realm's town at the end of a lane
  when the realms are partners; a town with a School or an Arcane College always takes it, any other one time in
  three (`prose::pick`, a fixed hash), the best book first.
- **No new random draw.** Every choice is by worth, quality, id or the fixed hash.
- **The criers tell only Legendary items** (rarity four and up), one a year at most, as minor lines unless the item
  is a Relic or above: "Merchants carry a legendary steel longsword bearing two Lesser Flame enchantments from the
  forges of Narbad to Grimak, where Under-King Dwain I buys it for 3,053 gold." / "A suit of legendary steel plate
  bearing Lesser Warding and Lesser Vigor enchantments, forged in Aldton, is sold in Aldstead."

**Four god acts** (`godmode.rs`, the god screen's fourth row of buttons, its town, good and sea lists):
- `embargo {realm, on, years}` (ten years if none): no road between the two realms is open, no buyer of one takes from a
  seller of the other by any way, the great grain market buys nothing across it, and no lot passes. A second embargo
  between the same two replaces the first. `on` is a realm only for this act; elsewhere it is still a yes or no.
- `close_road {town, years}` (five years if none): every road and quay of the town is shut (`Trade.closed`, read by `routes_on`), so it
  neither sells nor buys, and the great grain market passes it by.
- `glut {town, good, loads}`: the loads appear in the town's market at once and are booked in `Trade.given`, then as
  the next market year's `Trade.gift`, so the conservation identity reads made + gift = used + spoiled + lost +
  dropped + change in what is held.
- `blight {good, lid or sea, years}` (five years if none): every town on the landmass, or on the sea's shores, makes half as much of the
  good each season. The cut is on each season's making, not on `make` itself: `make` also sets the stock a town keeps,
  and halving it made a town already holding that much make nothing at all (an early draft cut the world's timber
  from 3,399 to 1,532 a year with one landmass blighted).
- All four are checked by `check_ids` and `check_numbers` (`loads` 0 to a billion, `sea` one of the map's seas), refuse
  dead towns, fallen realms, unknown goods and a blight with neither or both places, are recorded for replay like
  every act, and end at their last year. The criers name the gods when a price doubles behind a shut road or an
  embargo: "The gods forbid all trade between A and B." / "The gods have shut the roads of X."

Snapshot format 11: `Lot`, `Blight`, `RealmTrade.top`, `Trade.blights`, `Trade.lots`, `Trade.given`, `Trade.gift`,
all `since 11`; bounded by the realms, one lot of a kind a pair a year, and one blight per good and place.

**On a real world** (seed 7, 480 x 270, year 200; each act on one copy of the world and not on another):
- `close_road` on Thorthorforge (sold 148 to 221 loads of salt in each of the five years before, to 51 towns): it sold
  none in each shut year against 165 to 220 open; its buyers' salt rose to 1.52 times the open price in the first year
  (dearer in 43 of 51), 2.68 times by the fifth (51 of 51), their want met 0% against 73% to 85%. No price line named
  the closing: none of the four towns of note among the buyers saw its price double against its norm.
- `embargo` between the Horde of Durzskar and its largest partner (32 purchases between them the year before):
  0 in each of six years against 4, 7 and 11 in the first three open. A purchase counts by the realms the two towns
  stood in when the markets ran; a town conquered later in the year is not a crossing.
- `glut` of 1,000 loads of salt in Durzskar: 5.46 gold a thousand loads a year on against 8.48 without; the books
  balance to 2.2e-16.
- `blight` on Aelreach (276 of 439 markets), five years: the world made 2,378 timber against 3,399 in the first year,
  the land's stock fell from 7,151 to 4,580 against 7,146 open, and its price rose 6% by the fifth year. Timber sat
  near its floor with two years' making in store, so a blight shows first in the stock. Salt on the same land: 12%
  dearer by the fifth year.

**What moved.** Twelve seeds at 300 years, medians, rules 16 and 17, with in brackets the same twelve under the two
harmless nudges:

| Measure | Rules 16 | Rules 17 |
|---|---|---|
| Growth, % a year | 0.473 (0.440; 0.452) | 0.500 (0.480; 0.503) |
| Food per head | 1.005 (1.009; 1.026) | 1.046 (1.024; 1.020) |
| Clergy, % of people | 1.24 (1.26; 1.32) | 1.23 (1.20; 1.29) |
| People in towns over 10,000, % | 4.9 (4.1; 4.6) | 4.0 (4.6; 4.9) |
| Item lots in 300 years | none | 452 (475; 427) |
| Soulstones, monster parts, books | none | 1.5, 10, 37 (2, 13, 26; 3, 14, 3.5) |
| Legendary lines in 300 years | none | 2 (2.5; 1.5); 32 in the busiest world |
| Most lots of one kind between one pair in a year | none | 1 in every world |

Every median stays inside the rules 16 ranges. Growth is the one measure that moved in one direction: paired by seed
and nudge it rose in 27 of 36 worlds, by 0.05 points at the median, against a nudge-to-nudge difference of 0.044. The
same 36 worlds without item lots (stones, parts and books still moving) grow as rules 16 did (pooled median 0.458,
higher in 16 and lower in 20), so the lift is the items bought abroad; it stays inside the 0.37 to 0.57 historical
band. The markets' share of a year (`tests/budget.rs`): thirty years cost 113.0 ms with the markets and 97.0 ms
without, 16.5%.

The golden world (seed 3, 40 years at 120 x 68) moves one item abroad in its fortieth year, so only the fingerprint's
last hash changed. Of its books `trade.md` gained its two sections ("The lots of year 40": the Balheim Clans to the
Chiefdom of Durkar, a Legendary Bronze Plate for 260 gold), and legends, minds and society tell the world the item
changed.

### Plague along the lanes (rules 18, 0.18.0)

**A sickness went by distance, not by where people went.** Each sick town met every town within 12 cells and every
port within 45 cells of a sick port, whatever passed between them. Busy market towns were struck less often than quiet
ones (2.35 against 2.71 a century at year 1,000) and towns with few roads were struck most (3.42).

**The ways** (`trade::Ways`, kept in `Scratch.ways` outside the snapshot, stamped with its year): `goods_year` already
walks each sale's path; it now adds up the loads carried on each road and records a sea leg from the last town before
the sea to the first after it. `ways_of` builds the year's contacts between living towns once a year, after the
markets and before the plague in the same year, so a world read between years finds them made afresh:
- a road counts if its towns are under `NEAR` (12) cells apart or if trade carried anything on it; its neighbour weight
  is 1 when open and a half when shut by war or siege;
- a sea leg counts for each pair of ports a ship sailed between that year;
- a town the gods have shut (`Trade.closed`) has no road and no quay, and a blockaded harbour sails no ship.
With the markets asleep, `ways_now` gives the roads with no trade on them.

**`plague_year`:** each sick town draws once per contact, in a fixed order (by the other town's place, roads before sea
legs), with chance `spread x attack x way`: on a road `near + BY_ROAD x loads / (loads + ROAD_HALF)`, on a sea leg
`BY_SEA x loads / (loads + SEA_HALF)`. `ROAD_HALF` is 8 bulk loads (about the median on a used road), `SEA_HALF` 1, `BY_ROAD`
3 and `BY_SEA` 4. The 45-cell port rule is gone, and so is the scan of every town for each sick one. Sea legs are summed
after a stable sort, so the loads between two ports always add in the same order. A great pestilence's first landing on
a new landmass is told once: "X comes ashore at Y on Z, carried by ship from W."

**What moved.** Twelve seeds at 480 x 270 for 1,000 years, medians, plain and the two harmless nudges, the rule against
rules 16 (the step was drafted before rules 17 landed; the lots do not touch the plague):

| Measure | Before | Plague along the lanes |
|---|---|---|
| Great pestilence deaths, % (band 35 to 55) | 44.9 / 45.7 / 44.1 | 44.7 / 44.5 / 46.3 |
| First return (10 to 20) | 17.1 / 12.7 / 15.8 | 13.6 / 15.1 / 12.7 |
| Second return (10 to 15) | 11.9 / 13.2 / 11.0 | 11.4 / 10.2 / 10.2 |
| Later returns (5 to 10) | 6.95 / 6.6 / 6.85 | 6.4 / 6.2 / 5.95 |
| Growth, % a year | 0.232 / 0.239 / 0.223 | 0.241 / 0.234 / 0.237 |
| Urban, % | 9.35 / 7.27 / 9.63 | 9.30 / 8.38 / 8.02 |
| Food per head | 1.03 / 1.02 / 1.03 | 1.04 / 1.03 / 1.02 |
| Struck a century: busiest quarter / quieter half | 2.35 / 2.71 | 2.09 / 1.70 |
| Struck a century: 6 or more roads / 0 to 2 | 2.26 / 3.42 | 1.92 / 1.25 |
| Years to first strike: port / inland | 8.0 / 11.0 | 9.05 / 11.9 |

The four bands, growth, urban share and food stay inside the nudges' spread. New infections: 64% along a trade road,
17% by a sea leg, 19% between neighbours. Busy market towns are now struck more often than quiet ones, and towns with
few roads least. Ports are still struck sooner than inland towns; their lead in how often is smaller, because they no
longer meet some ten ports each within 45 cells late in a world, and small outbreaks late in a world reach fewer towns
(3.75 against 6.95) for the same reason. Busy towns are **not** reached sooner, by years to first strike or by cells
from the source a year: for a great pestilence `spread x attack x way` is one or more on nearly every road, so it
crosses every road each year whatever the trade carried.

Checked again on rules 17 at 300 years (12 seeds, plain and both nudges, medians rules 17 then rules 18): growth 0.501 /
0.480 / 0.503 and 0.460 / 0.498 / 0.478, food per head 1.046 / 1.024 / 1.020 and 1.041 / 1.028 / 1.010, clergy 1.22 /
1.20 / 1.29% and 1.28 / 1.31 / 1.37%, urban 4.03 / 4.59 / 4.87% and 6.01 / 5.00 / 4.46%. Paired by seed and nudge, none
moves one way: rules 18 is higher in 14 of 36 worlds for growth, 22 for clergy, 17 for urban share and 17 for food.

**Found on the way.** `raise_dead` set a person alive but left them off the living list when they had died long
enough ago to be dropped from it: `rebuild_living` adds back only those entered after the last of the living. They
walked again but were never aged, fed or counted, and the acts walker in `tests/world.rs` caught it once rules 18's
world led it to raise such a person. The act now puts them back in id order (`tests/acts.rs`
`the_raised_dead_are_counted_among_the_living`). Four tests rested on one seed's history and were moved off it: the
shut-road test shuts the salt town that sold most to others, the lots test searches on to the worlds that carry a book
abroad, the sea test looks for the first world whose ships cross the sea, and the chronicle test knows all three forms
of an item bought abroad (two had never appeared in its worlds) and holds them to one a year.

Built in Rust only; the Python twin keeps the old spread. No snapshot field was added. The golden world (seed 3, 40
years at 120 x 68) meets no great pestilence, but a draw per contact in place of a draw per town in reach changes the
world's random stream wherever a sickness spreads, so the fingerprint and every book but `tracked.md` changed.

### Coin moves with trade (rules 19, 0.19.0)

Drafted against rules 15, then ported onto rules 16 (merchant houses and trade leagues), and then onto rules 18
(lots and the gods' market acts, and plague along the lanes), which landed first. The measures below were taken against
rules 16; "On rules 18" at the end of this section measures it again against the rules it now follows.

**Coin did not move with trade.** A town's coin (`Town.coin`, nothing until its realm struck coin) was minted from the
gold and silver of its land, wore away slowly, and was taken by forced loans, defaults and dragons. Trade touched it
only through a stand-in: each year `money_year` added a tenth of the realm's balance of trade to its ports' coin, and
never took a port below nought. The tolls a crown took in on loads entering its towns were paid by no one, a town
bought all it lacked whatever it held, and under fixed gold prices trade's share of town income fell to about 3% by
year 1,000.

**Every coin a trade moves now comes from someone and goes to someone** (`trade.rs` `goods_year`):
- a town of a realm that strikes coin pays the seller its asking price for each load sent (a load lost on the way is
  paid for), whoever the seller is, and pays each toll on the way, a share of that worth, to the crown of the town the
  load enters, which takes it in as "customs" (`stewardship.rs` `trade_year`), even if that crown has lapsed since;
- a town of a realm without Coinage barters: it pays in kind, as every town did before, so no coin moves for what it
  buys and it pays no toll (its roads already carried half as much, `routes`). A seller with coin is paid nothing
  for what it sells to it; a barter town that sells to a coined town takes the coin;
- the carriage, the dealers' tenth and the trade gain are paid as before, in wealth, purses and income reckoned from
  the market's books;
- a great market town (`economy.rs` `great_markets`) of a realm with coin pays its sellers for their grain out of
  what its purse holds after the year's market, each seller the same share of its grain's worth; what it cannot pay
  for still comes to it, so the grain a city lives on is not cut. One that barters pays in kind.

So the towns' coin and the crowns' gold change, between them, by nothing in a market year, and `money_year` loses the
stand-in. `Market.tolls` keeps what a town paid in tolls, `Market.short` what it would have bought in the year's last
season but could not pay for, and `Market.coin` the coin it took in less what it paid out.

**A town with coin spends what it has, and more when it has more.**
- It may spend its coin and `CREDIT` (a quarter) of last year's income on credit: its coin may fall to minus a quarter
  of its income and no lower (`trade::coin_purse`), and what it sells as the year goes on it may spend at once. Each
  season it keeps back what it reckons its grain, fish, meat and salt will cost (released good by good as each is
  bought), so a poor town buys bread before silk.
- Coin it holds beyond `HOARD` (a quarter) of its income raises its want of every good that is not a necessity by
  `SPEND` (a tenth) of that coin, by what it wants of each at its own prices, at most `SPEND_MOST` (four) times its
  ordinary want again (`trade::spending`): a town that sells buys back.
- A realm's first coin seeds each of its towns with a quarter of its real income, as before, now on top of any coin its
  traders took in while it bartered. Coin held wears; a debt does not.

**Barter is held to no purse, by measure.** The first draft held a town that barters to what it had sold and what its
goods were worth. Before Coinage the world's coin sums to nought, so such a purse says only who owes whom, and it
starved the market: on twelve worlds at 300 years trade fell from 224 gold a year to 37.5, and 82% to 85% of what towns
wanted went unpaid.

**The crowns pay coin back, and debts ease** (`stewardship.rs` `State::coin_round`, run at the head of
`settle_books` on the year's books). With coin moving and nothing else, a town at its credit floor climbs off only by
selling, and the spending term moves what the holders buy, not who can pay: on this tree 47% to 55% of what coined
towns wanted went unpaid, trade a year fell outside rules 16's spread and seed 2's share of income at 1,000 years fell
to 1.6% to 2.2%. Now, for each realm that strikes coin:
- `PAID_IN` (a tenth) of what its crown spent at home in the year (`HOME_SPENDING`: army upkeep, regiments, muster,
  court, decisions, buildings and their upkeep, poor relief, great works and monuments) is paid into its towns' coin
  by their people: wages and works are paid where people live, so coin reaches towns that sell nothing. Interest,
  tribute and patronage go to lenders, other crowns and named people and stay out of it;
- `TAKEN` (a fifth) of its taxes is taken in coin from its towns that hold coin, by what each holds, at most
  `TAKEN_MOST` (three tenths) of it, so coin paid in is coin taken back and the round stays near balanced;
- then each town's debt for goods that is left eases by `EASE` (a quarter) a year, written off: its sellers were paid
  in full when it bought, so no one is owed it.

The crown's gold is not touched (its books already hold the taxes and the spending). The three parts are kept over the
world's life in `State::coin_books`, so minted coin, plus coin paid in, less coin taken in, plus debts written off,
less wear, tolls, forced loans and defaults, is what the towns hold. Paying in alone piled coin up: at a quarter of home
spending, seed 1 held 228,283 in circulation at 1,000 years against 3,291. Easing a tenth of a debt a year left a third
unpaid; with the spending term at a half trade overshot, and with it off seed 2's long-run share fell short.

`Market.tolls`, `Market.short`, `Market.coin` and `State::coin_books` are saved (`since 12`), so the snapshot format
is 12 (rules 17's lots took 11 while this step was being drafted).

**What moved, against rules 16.** Twelve seeds at 300 years (480 x 270), medians, rules 16 without coin and then with
it, with in brackets the same twelve under the two harmless nudges:

| Measure | Rules 16 | Rules 16 with coin |
|---|---|---|
| Trade a year, gold, over the run | 215.4 (209.6; 220.8) | 226.8 (221.3; 219.6) |
| Trade at year 300 | 279 (308; 281) | 334 (301; 304) |
| Trade's share of town income at year 100, % | 5.17 (5.00; 5.22) | the same |
| The same at year 300, % | 5.16 (5.36; 5.28) | 5.10 (5.63; 5.09) |
| Share of what coined towns would buy that they could not pay for | none | 12% (17%; 21%) |
| Gold in circulation (towns' coin and crowns' gold) | 10,980 (6,519; 6,741) | 14,550 (9,922; 10,250) |
| Towns' coin at year 300 | 1,736 (1,454; 1,043) | 4,428 (2,900; 3,478) |
| Richest town's share of the coin held | 0.05 (0.05; 0.05) | 0.12 (0.16; 0.15) |
| Coin round a year: paid in, taken in, written off | none | 26, 31, 21 (21, 25, 13; 26, 23, 14) |
| Forced loans a century | 3.0 (2.8; 2.2) | 3.0 (1.8; 2.3) |
| Bankruptcies a century | 0.33 (0.33; 0.33) | 0.33 (0.33; 0.67) |
| Customs a year | 4.3 (3.0; 2.4) | 3.2 (2.2; 2.5) |
| Growth, % a year | 0.473 (0.440; 0.452) | 0.480 (0.458; 0.482) |
| Food per head | 1.005 (1.009; 1.026) | 1.040 (1.038; 1.024) |
| Clergy, % of people | 1.24 (1.26; 1.32) | 1.24 (1.20; 1.29) |
| People in towns over 10,000, % | 4.9 (4.1; 4.6) | 4.0 (5.6; 5.2) |

Every band but two stays inside what the nudges move among themselves: the towns hold more of the coin (the crowns
correspondingly less, so circulation is inside), and the richest town holds a larger share of it at 300 years. Trade a
year is inside by one nudge only. Seeds 1 and 2 at 1,000 years, plain (nudge 1; nudge 2), trade's share of town income
at year 1,000: seed 1 1.83% (2.59%; 3.22%) under rules 16 and 3.62% (3.09%; 2.78%) with coin; seed 2 2.94% (4.55%;
3.95%) and 3.86% (3.64%; 3.22%), inside rules 16's spread with a lower median. Seed 1's share at year 100 is 4.57%
under both, at year 300 4.08% (6.26%; 3.68%) and 7.22% (5.39%; 4.64%). At 1,000 years 15% to 26% of what coined towns
want goes unpaid, the richest town holds 2% to 7% of the coin, and circulation is 1,009 to 6,453 against 3,291 to 7,380.

The golden world (seed 3, 40 years at 120 x 68) strikes no coin in forty years: the same world and the same books,
stored again under the new version. The coin round reads the year's books once and walks each coined realm's towns,
so it costs nothing measurable.

**The market budget reads seven worlds.** `budget.rs` weighed the markets against the rest of the year on seed 3
alone, and under rules 19 seed 3 read 22% to 31% (budget 22%) where rules 18 read 13% to 17%. The cost is the world's,
not the code's: on rules 18's seed 3 at year 200, thirty years of rules 19's markets cost 11 ms of processor time, as
rules 18's do, and on rules 19's own seed 3 they cost 17 ms. Across seeds the markets' share moves both ways (rules
18's seed 7 reads 24% to 31%). The test now sums the markets and the rest of the year over seeds 1 to 7: four runs of
each by turns read 15.5% to 16.5% under rules 18 and 16.2% to 17.9% under rules 19. With 0.18.2's cost pass, which
made the rest of the year cheaper, the seven seeds read 19.9% to 21.5% on rules 18 and 20.4% to 21.0% on rules 19, so
the budget is 28%, as that pass set it.
The sum costs about ten seconds. The great market's coin was paid by a scan of every grain move for each market town;
it now takes each town's moves at once, in the same order, so nothing moves by a bit.

**On rules 18.** Ported onto rules 18, the same twelve seeds at 300 years (480 x 270) were grown again under both
rules. Medians plain / nudge 1 / nudge 2, and in how many of the 36 worlds rules 19 reads higher than its twin:

| Measure | Rules 18 | Rules 19 | Higher in |
|---|---|---|---|
| Trade a year, gold, over the run | 183.2 / 194.2 / 213.6 | 211.0 / 184.2 / 204.1 | 20 of 36 |
| Trade at year 300 | 272 / 334 / 359 | 309 / 315 / 290 | 19 of 36 |
| Trade's share of town income at year 100, % | 4.37 / 4.53 / 4.67 | 4.64 / 4.82 / 4.94 | 3 of 36, 33 the same |
| The same at year 300, % | 4.78 / 5.92 / 5.81 | 5.05 / 5.19 / 4.80 | 15 of 36 |
| Share of what coined towns would buy that they could not pay for | none | 13% / 15% / 16% | |
| Gold in circulation (towns' coin and crowns' gold) | 3,472 / 6,268 / 4,538 | 7,922 / 7,493 / 6,270 | 28 of 36 |
| Towns' coin at year 300 | 1,086 / 1,536 / 1,106 | 3,736 / 3,272 / 3,018 | 31 of 36 |
| Richest town's share of the coin held | 0.046 / 0.043 / 0.046 | 0.107 / 0.165 / 0.108 | 30 of 36 |
| Forced loans a century | 1.2 / 1.8 / 1.8 | 2.0 / 2.5 / 1.5 | 15 of 36 |
| Bankruptcies a century | 0.17 / 0.33 / 0.17 | 0 / 0.5 / 0.17 | 11 of 36 |
| Customs a year | 4.7 / 6.2 / 5.6 | 6.1 / 7.6 / 4.7 | 15 of 36 |
| Growth, % a year | 0.460 / 0.498 / 0.478 | 0.504 / 0.413 / 0.469 | 16 of 36 |
| Food per head | 1.041 / 1.028 / 1.010 | 1.031 / 1.023 / 1.044 | 17 of 36 |
| Clergy, % of people | 1.28 / 1.32 / 1.37 | 1.27 / 1.34 / 1.24 | 20 of 36 |
| People in towns over 10,000, % | 6.0 / 5.0 / 4.5 | 4.2 / 0 / 5.3 | 13 of 36, 5 the same |

Trade a year and at year 300 stay inside rules 18's spread, and a seventh of what coined towns want goes unpaid. The
towns' coin and the richest town's share of it lie above, as they did against rules 16: coin now stays with the towns
that sell. Gold in circulation lies above too, by 2 gold on nudge 2 (6,270 against 6,268); rules 18 holds less of it
than rules 16 did, so the same coin round reads higher against it. The share of people in great towns is inside but
lumpy: 15 of the 36 worlds have no town over 10,000 at year 300 under rules 19, against 10 under rules 18.

Seeds 1 and 2 at 1,000 years, plain / nudge 1 / nudge 2:

| Measure | Seed 1, rules 18 | Seed 1, rules 19 | Seed 2, rules 18 | Seed 2, rules 19 |
|---|---|---|---|---|
| Trade's share of town income at year 1,000, % | 3.85 / 1.79 / 3.81 | 2.27 / 1.52 / 3.02 | 3.24 / 3.01 / 3.01 | 3.67 / 2.37 / 4.28 |
| Trade a year, gold, over the run | 237 / 328 / 280 | 298 / 283 / 273 | 348 / 267 / 317 | 270 / 246 / 347 |
| Gold in circulation | 8,893 / 10,430 / 9,986 | 3,517 / 8,791 / 4,327 | 8,261 / 4,518 / 12,700 | 4,724 / 4,465 / 4,145 |
| Forced loans a century | 20.2 / 12.5 / 6.9 | 16.9 / 17.4 / 10.0 | 7.6 / 18.0 / 14.7 | 24.7 / 18.1 / 23.4 |
| Share of what coined towns want that goes unpaid | none | 19% / 28% / 29% | none | 22% / 21% / 16% |
| Towns in debt for goods | none | 69 / 71 / 130 | none | 92 / 106 / 124 |

Seed 2's share at 1,000 years is above rules 18's (median 3.67% against 3.01%). Seed 1's is below it (2.27% against
3.81%), inside the spread only because rules 18's nudge 1 reads 1.79%. That is the one measure of this step's bar it
misses on rules 18; against rules 16 it met it.

### Prices read unmet want (rules 20, 0.20.0)

**A price read only what a market held at the year's end.** `goods_year` priced each good on `c = (stock + want *
season) / (cover * demand)`. A town that uses everything it gets ends the year holding nothing, whether it got all its
want, seven tenths of it or none, so a buyer cut off from salt read the same `c` as a fed one and its price crept to
the base and stopped there: seed 7 at 480 x 270, the largest town fed with salt at year 200 cut off by the gods, went
from 0.20 of the base to 0.99 in twelve years and no further. A seller swamped by more buyers than it could serve read
only its stock and what was asked of it, filled or not. So nothing beyond a shut road grew dearer once its buyers ate
what they bought: under rules 19 `a_shut_road_raises_the_price_beyond_it` had to move from seed 7 to seed 5.

**Now a price also reads the share of what was meant to be used of a market that went without** (`trade.rs`
`SHORT_READ`). For each town and good the market knows what its people meant to use at the price they faced (`thrift`
of their want, the year's `rate`) and what they used. What they meant to use and did not, for any reason (no seller
heard of, none to spare, no room on the road, no coin, lost on the way), is the town's own unmet want. A seller is
also charged the unmet want of the towns that sent to it, but only of those it had too little to spare for in some
season of the year (`Work.dry`): a buyer short of coin or of road room is not short of the seller's goods, and a seller
priced up for its buyers' poverty would ask more of them for it. Each market's shortage is its own unmet want and its
dry buyers' over what it and all its buyers meant to use, between nought and one, and its price reads
`curve(c * (1 - SHORT_READ * shortage))`, with `SHORT_READ` a quarter. A town wholly cut off from a necessity it buys
reads three quarters of its cover, about twice the base (2.05 times); a comfort a quarter dearer.

It cannot run away. The shortage is a share of this year's flows, the curve is held between a tenth and 9.9 times the
base (a fifth and five times for a comfort), and the price still moves a third of the way to it a year. Every loop
through a seller closes: a dear seller's mine digs harder (`lift`, at most twice) and its buyers fill less cover and use
less (`cover_at`, `thrift`), and what its buyers lack for coin or road room is never its own. A short buyer's dear price
reaches only its own spending of spare coin on comforts (`spending`, which reads its own prices), its use of what it
holds where no word of a seller reached it, which good a merchant house rising there is told to grow rich on, and the
chronicle's price lines. The market draws no random number, and nothing new is
saved: `Work` gains three working columns, skipped like the rest of it, so the snapshot format stays 12 and `LAYOUT`
is unchanged.

**The constant was tried at three values.** At one (the curve's own scale, on which a tenth short is a third dearer)
trade at year 300 lay above rules 19's spread; at a half trade a year did. A quarter keeps both inside. The rise in
trade does not scale with the constant: pooled over the 36 pairs, trade a year is 8.7%, 8.0% and 6.7% above its twin
at one, a half and a quarter (standard error about 3%), so a smaller constant buys little. Most of it is salt: over
seeds 1 to 6 under a quarter, trade a year rose 9% (1,178 to 1,287 gold summed), and salt 8% in loads and 40% in gold
(158 to 222): a seller that runs dry now asks more, and digs more for it. A fed buyer that holds above its cover sells
at its own price, which a full store holds near the floor, so it is its neighbours' cheapest seller until they swamp
it; it then asks three and a half times the base the next year and they go elsewhere (seed 7 at year 200: Ugrgorlok
asked 0.40 and 0.27 of the base, then 3.48 the year it ran dry). A buyer still goes without for years where no word
reaches it or its road is full: those are its own shortage, read in its own price.

**What moved, against rules 19.** Twelve seeds at 300 years (480 x 270), medians plain / nudge 1 / nudge 2 (the
harmless nudges of rules 19's measures), and in how many of the 36 worlds rules 20 reads higher than its twin:

| Measure | Rules 19 | Rules 20 | Higher in |
|---|---|---|---|
| Trade a year, gold, over the run | 211.0 / 184.2 / 204.1 | 220.8 / 210.6 / 225.9 | 24 of 36 |
| Trade at year 300 | 309 / 315 / 290 | 340 / 301 / 320 | 18 of 36 |
| Trade's share of town income at year 300, % | 5.05 / 5.19 / 4.80 | 5.46 / 5.25 / 6.12 | 20 of 36 |
| Share of what coined towns would buy that they could not pay for | 13% / 15% / 16% | 20% / 16% / 19% | 25 of 36 |
| Unmet share of want a year (at base prices) | 0.752 / 0.757 / 0.760 | 0.759 / 0.749 / 0.757 | 18 of 36 |
| The same at year 300 | 0.742 / 0.747 / 0.741 | 0.735 / 0.737 / 0.739 | 15 of 36 |
| The same for salt alone | 0.649 / 0.647 / 0.643 | 0.668 / 0.637 / 0.646 | 14 of 36 |
| Grain's mean price over the markets that price it, times the base | 3.72 / 3.30 / 3.05 | 3.29 / 3.61 / 3.95 | 17 of 36 |
| Its spread (standard deviation over the mean) | 0.83 / 0.91 / 0.99 | 0.82 / 0.82 / 0.85 | 16 of 36 |
| Salt's mean price, times the base | 0.88 / 0.92 / 0.91 | 1.47 / 1.49 / 1.51 | 36 of 36 |
| Its spread | 0.59 / 0.67 / 0.62 | 0.57 / 0.56 / 0.53 | 13 of 36 |
| Forced loans a century | 2.0 / 2.5 / 1.5 | 1.0 / 1.0 / 1.7 | 14 of 36 |
| Bankruptcies a century | 0 / 0.5 / 0.17 | 0.5 / 0 / 0.17 | 11 of 36 |
| Growth, % a year | 0.504 / 0.413 / 0.469 | 0.480 / 0.461 / 0.473 | 16 of 36 |
| Food per head | 1.031 / 1.023 / 1.044 | 1.030 / 1.031 / 1.051 | 20 of 36 |
| Clergy, % of people | 1.27 / 1.34 / 1.24 | 1.24 / 1.25 / 1.20 | 14 of 36 |
| People in towns over 10,000, % | 4.2 / 0 / 5.3 | 5.9 / 5.3 / 2.9 | 18 of 36 |

The unmet share is read from the market's working columns: each town's want of each good less what it used, nought at
least, over its want, weighted by the good's base price (so the rare goods few reach weigh most, and three quarters of
the world's want goes unmet in either rules). Trade a year and at year 300 are inside rules 19's spread by one nudge
each (nudge 1 both times), and lie above it pooled, as above. Growth, food, clergy and great towns are inside. Unmet
want holds, a year and for salt, and is below the spread at year 300. Salt is dearer everywhere it is priced, because
the towns no salt reaches now read twice its base instead of the base, and its prices spread less. Coined towns leave
more of their want unpaid, since what they buy from swamped sellers now costs more, and fewer are forced to lend.

Seeds 1 and 2 at 1,000 years, plain / nudge 1 / nudge 2:

| Measure | Seed 1, rules 19 | Seed 1, rules 20 | Seed 2, rules 19 | Seed 2, rules 20 |
|---|---|---|---|---|
| Trade's share of town income at year 1,000, % | 2.27 / 1.52 / 3.02 | 1.98 / 2.45 / 2.74 | 3.67 / 2.37 / 4.28 | 4.32 / 2.88 / 2.59 |
| Trade a year, gold, over the run | 298 / 283 / 273 | 295 / 329 / 297 | 270 / 246 / 347 | 313 / 259 / 349 |
| Share of what coined towns want that goes unpaid | 19% / 28% / 29% | 23% / 25% / 17% | 22% / 21% / 16% | 20% / 26% / 20% |
| Forced loans a century | 16.9 / 17.4 / 10.0 | 15.7 / 15.7 / 15.5 | 24.7 / 18.1 / 23.4 | 8.2 / 18.7 / 24.1 |
| Unmet share of want a year | 0.731 / 0.737 / 0.733 | 0.724 / 0.739 / 0.723 | 0.738 / 0.747 / 0.749 | 0.719 / 0.744 / 0.758 |
| Salt's mean price, times the base | 0.94 / 0.88 / 0.93 | 1.83 / 1.76 / 1.69 | 0.92 / 0.86 / 0.91 | 1.53 / 1.71 / 1.75 |

**A town cut off, before and after.** Seed 7 at 480 x 270, grown 200 years, the largest town that buys its salt and is
fed with it shut by the gods, and the market alone stepped fifteen years: under rules 19 its price goes 0.20, 0.44,
0.60, 0.72 and on to 0.99 of the base and stops; under rules 20 (a different town of the same seed, the history having
moved) 1.44, 1.46, 1.68, 1.82, 1.91, 1.96, 2.00 and holds at 2.05, while the 67 to 137 towns fed with salt that year
read about half the base. `tests/trade.rs` holds it: `a_town_cut_off_grows_dear_and_a_fed_town_does_not` (seed 5 at
120 x 68) shuts the largest fed salt buyer, which uses no salt from its second year and grows dearer every year to over
1.8 times the base and half again its price before, while the towns fed every year grow no dearer.
`a_shut_road_raises_the_price_beyond_it` is back on seed 7: with Stanstead shut, salt in the rest of the world is 2.05
times the base against 0.97, and a fifth dearer in 33 towns.

**What it does not do.** It moves no load by itself: who buys from whom is still the cheapest landed cost, and a dear
price only steers the next year. It does not tell a seller which buyers it failed: a seller's shortage is a share, and
its buyers learn of it only as its price. It charges no seller for buyers short of coin or road room. A good no market
offers anywhere is not in the market's year (no town is set to use it), so it is not counted short and its price is as
before. It does not make the chronicle tell a rise without a cause: a price line still needs one (`criers.rs`).

The golden world (seed 3, 40 years at 120 x 68) grows differently and is stored again, as are the books on record.
`budget.rs` reads the markets at 16.4% and 16.5% of the rest of the year over seeds 1 to 7 (budget 22%; rules 19 read
16.2% to 17.9%): the three working columns are one pass over the towns and goods.

### Prices read half their unmet want (rules 21, 0.21.0)

Rules 20 read a quarter of a market's shortage as cover it does not hold (`SHORT_READ`); rules 21 reads a half, the
operator's choice of the two the measurement left open. A town wholly cut off from a necessity it buys now reads about
five and a half times its base (2.05 under rules 20), a comfort two thirds over its base.

Measured as rules 20 was, against rules 19 (12 seeds, 300 years at 480 x 270, medians plain / nudge 1 / nudge 2, pairs
higher of 36): trade a year 214.1 / 232.2 / 226.3 against 211.0 / 184.2 / 204.1 (20 of 36), a little above rules 19's
spread; trade at year 300 304.8 / 348.2 / 334.4 against 308.5 / 314.7 / 290.2 (19 of 36), inside; growth, food per
head, clergy and great towns inside; the unmet share of salt 0.628 / 0.623 / 0.627 against 0.643 to 0.649, below the
spread (9 of 36 higher); the spread of grain prices between towns below; salt's mean price 3.5 times rules 19's.
Pooled over the 36 pairs trade a year rises about 8% at either constant: the rise is buyers leaving the swamped
resellers (rules 20 above), not the size of the read. At 1,000 years trade's share of town income is 2.85 / 2.85 /
2.80% on seed 1 (2.27 / 1.52 / 3.02 under rules 19) and 5.99 / 4.97 / 3.28% on seed 2 (3.67 / 2.37 / 4.28). The cut-off
town of seed 7 that read 2.43 times its base at a quarter reads 5.64 at a half.

The golden world and the books on record are stored again.

### Rulers are styled by their realm's rank (rules 22, 0.22.0)

**A ruler's title came from their own people alone** (`RULER_TITLE_M/F`, the kingdom row), so every Human ruler was a
King or Queen and every Orc a Warchief, whatever they ruled: "King of the Duchy of Halhaven", "Warchief ... the
Chiefdom of Ogggrub", a Queen at the head of the Empire of Oxmere. And because a breakaway takes the people of most of
its towns while its leader may be of another, an Orc who led a Human duchy out was "Warchief of the Duchy of Halwick".
Four worlds of 300 years at 480 x 270 (seeds 1 to 4) tied a title to a realm 5,303 times in their books (the
crowning lines, the rise lines, the summary's realms table, every reign of the dynasties book) and 4,541 of them
disagreed.

**Now a ruler is styled by the realm they rule**: its government, its rank and its people, as `titles::style_for`
names the realm, in the ruler's own sex (`titles::ruler_title`; `State::title_of` reads the realm a ruler holds).

| Rank (the realm's style) | Humans | Elves | Dwarves | Orcs |
|---|---|---|---|---|
| tribe (the X Tribe, the Kin of X, the X Clans, the X Warband) | Chieftain, Chieftainess | Elder | Clan-Father, Clan-Mother | Chieftain |
| chiefdom (the Chiefdom of X) | Chief | Chief | Chief | Chief |
| duchy (the Duchy, Elven March, Hold, Warband of X) | Duke, Duchess | Marchlord, Marchlady | Thane | Warlord |
| kingdom (the Kingdom, Sylvan Court, Under-Throne, Horde of X) | King, Queen | Elf-King, Elf-Queen | Under-King, Under-Queen | Warchief |
| empire (the Empire, High Court, Deep Empire, Great Horde of X) | Emperor, Empress | Elf-Emperor, Elf-Empress | Under-Emperor, Under-Empress | Overlord |
| hegemony (the Hegemony of X) | Hegemon | Hegemon | Hegemon | Hegemon |

A republic's ruler (the Republic of X, the Free Commune of X) is its Consul and a theocracy's (the Holy See of X) its
Pontiff, at any rank. Three names are given outside `style_for` whatever the government, and the title follows the
name the realm carries (`titles::realm_ruler_title`): the Great Empire of a continent (the empire title of its
people), the Hegemony, and the Dominion of a dark lord (Dark Lord, Dark Lady; its rank is kept underneath). The
kingdom row is the old table, so each people keeps its own voice, carried up to empire and down to tribe; a style
every people shares has one title for all; Orcs use one form for both sexes, as Warchief always did. The table lives
in `titles.rs`, not `tables.rs`, which `gen_tables.py` makes from the Python reference.

**The chronicle tells the title where it changes.** A rise names the ruler by the title held before it and the line
names the new one: "Chieftain Briald I unites the clans around Halford and is hailed Chief: the Halford Tribe becomes
the Chiefdom of Halford.", "Chief Gimdain I takes the title of Thane: the Chiefdom of Burforge becomes the Hold of
Burforge." (it named the ruler after the rise, "Duke Garald I takes the title of Duke", and said "Duke" of Elves,
Dwarves and Orcs too; it now also agrees with a plural name, "the Mordun Clans become"). `rank_names` adds the change
to its lines ("..., and its King is styled Emperor"), tells the fall from a kingdom that it never told ("The Kingdom
of Halhaven holds no kingdom title now; it is the Duchy of Halhaven, and its Queen is styled Duchess."), and names a
realm through `style_for`, so a republic or a see that comes to hold a kingdom title keeps its name (it became "the
Kingdom of X" with its Consul a King).

**What it does not do.** It changes words only: no rank, government or name of a monarchy moves, and no draw is
made. The dynasties book styles every reign of a realm by the realm's rank now, or at its fall, because the world
keeps no rank per reign (a field of `Reign` would be a new snapshot format). The vassal holder of a duchy is still
"Duke" or "Duchess of" its place for every people.

Seeds 1 to 4 again: 0 of the same 5,303 pairings disagree. The worlds are the same apart from their words: every
number in `metrics.json` but three is unchanged, and those three count the chronicle's entries, which the new fall
line raises by 7, 11, 15 and 5 minor politics entries. The golden world (seed 3, 40 years at 120 x 68) keeps its
counts and only its fingerprint moves; four of the nineteen books on record change (chronicle, details, dynasties,
summary). `tests/titles.rs` (core) holds the table against an independent reading of every realm's name and a real
rise in seeds 1 to 4; `game/tests/titles.rs` scans the books of seeds 1 to 4 over 300 years at 120 x 68 for any title
beside a realm that does not carry it.

### Widows and widowers remarry (rules 23, 0.23.0)

**Nobody married twice.** A death never cleared `spouse`, so a widow or widower still read as married, and every
place that makes a marriage (`dynasty.rs` `marriages` and `find_match`, love matches in `heart.rs`, tribes in
`tongues.rs`, clans in `shinobi.rs`) asked for `spouse == NONE`. A widow's fertility ended with her husband, and a
widowed king without a son waited for the line to fail. In pre-modern Europe a quarter to a third of marriages had a
widowed bride or groom (about 30% in England in the later sixteenth century, falling to about 10% by the
nineteenth: Wrigley and Schofield 1981; Schofield and Wrigley 1981); widowers remarried more often and sooner than
widows; the chance fell with age, for women steeply, and a widow's young children cut it where a widower's did not
(Knodel 1988; Wrigley et al. 1997). These are cited from memory in the research notes and not re-opened; none sets a
test band on its own. Marriage is for named characters only: the populace is counted by town and has no marriages,
so this step moves the notables (houses, heirs, successions) and their births, not the towns' people.

**Now the widowed may wed again** (`State::wed_odds`). It is the yearly odds of a marriage against one never wed: 1
for the never wed, nought while the spouse lives, and for the widowed:
- **mourning:** a widower from the year after the death (`WIDOWER_MOURNS`), a widow from the second (`WIDOW_MOURNS`:
  a full year, then the year's turn);
- **a widower:** `WIDOWER` = 1, as readily as one never wed, to the end of a woman's fertile years (44 for humans),
  falling to nought at four fifths of the lifespan (60);
- **a widow:** `WIDOW` = 0.6 to the middle of her fertile years (30), falling to nought at their end (44), and
  `WIDOW_CHILD` = 0.8 of that for each living child she is still raising;
- **rank:** a reigning widow or widower with no living child of their people weds as readily as one never wed: the
  crown needs an heir.
Ages scale with each people's `ADULT`, `FERTILE_END` and `LIFESPAN`; mourning is in years for every people. The
court's yearly draw is `0.45 * wed_odds`, one draw as before, so a never-married courtier draws as under rules 20.
A widowed mate in `find_match`'s pool stands only on a draw under her or his own odds. Tribes and clans wed at
`0.05 * wed_odds`, and lovers marry when both have odds above nought. Every draw is the world's own generator,
where the site already drew. A made-up bride for a remarrying widower is about eight years younger than he and young
enough to bear (`(age - 8).min(FERTILE_END - 8)`, with the same -5 to 5 draw).

**The record.** `State::wed` moves a dead spouse into the new saved field `Character.former` (earlier spouses, in the
order wed) and sets both spouses; every marriage, the gods' included, goes through it. A god who raises the dead
moves a spouse who has wed again since into the risen one's `former`, and the risen are free to wed. `find_match`
now refuses close kin (`close_kin`: parent and child, siblings, step-parent and step-child): a widowed queen mother
stands in her son's pool of nobles, being of her own birth house, and the house test alone would have let them wed.
The chronicle tells a remarriage as a heart entry, major when a ruler is one of the two ("**Marries again.** King
Henald I, a widower of 1 year, weds Mara"); both lives read "Marries again: ...". The family trees read "m. Annys,
then Gwenissa", the person page gains "Wed before", and the character sheet "(wed before to ...)".

**Houses and succession: no new law.** A child's house is still the higher-prestige parent's. A step-child gains no
claim: father and mother are unchanged, and the court and the lines of succession follow blood. Under primogeniture
the first marriage's children, being older, come first and the second's after them. A widow who inherited (the
spouse is heir when no child lives, `heir_of`) carries what she holds into the second marriage and leaves it to her
eldest child of either: the effect of a dower, with no dower. **Left out:** dower and jointure as property, a widow's
wardship of her children, a house's claim through a widow, the crown's sale of widows' marriages, and remarriage in
the populace.

**Fertility: 0.92 a child kept.** Rules 13 raised it from 0.9 because "no one remarries". Two variants were measured
(36 worlds each): A put it back to 0.9 with gentler widowed odds (widower 0.5, widow 0.35), and children per married
woman fell below rules 20's spread on two nudges (4.59 / 5.17 / 4.73, higher in 11 of 36), with remarriages only
16-20% of marriages. B keeps 0.92 with the odds above: children per married woman 5.05 / 5.02 / 5.18 against
5.19 / 5.15 / 5.21, inside, and remarriages a quarter. The children a remarried widow bears are offset by the young
brides of older widowers, widowed early in their turn. B is the rule.

**A new calibration band**, held by `worlds_stay_inside_the_calibration_bands`: "Remarriages (a widow or widower
weds), % of marriages", 20-35: the cohort's women's marriages, each counted once at the bride, a remarriage when she
or her husband had been wed before.

**What moved, against rules 20.** Twelve seeds at 300 years (480 x 270), medians plain / nudge 1 / nudge 2, and in
how many of the 36 worlds rules 23 reads higher than its twin. Houses alive and widowhoods are read from `world.snap`;
successions are counted from the chronicle's crowning lines, a century:

| Measure | Rules 20 | Rules 23 | Higher in |
|---|---|---|---|
| Remarriages, % of marriages (the band's cohort) | 0 / 0 / 0 | 24.0 / 24.4 / 25.3 | 36 of 36 |
| The same over every human bride | 0 / 0 / 0 | 22.8 / 23.8 / 23.0 | 36 of 36 |
| Children per married woman (completed) | 5.19 / 5.15 / 5.21 | 5.05 / 5.02 / 5.18 | 18 of 36 |
| Growth, % a year | 0.478 / 0.459 / 0.472 | 0.485 / 0.450 / 0.465 | 15 of 36 |
| Food per head | 1.030 / 1.031 / 1.052 | 1.019 / 1.003 / 1.014 | 13 of 36 |
| Houses alive at year 300 | 102 / 120 / 113 | 141 / 140 / 138 | 27 of 36 |
| Houses ended, a century | 277 / 306 / 285 | 338 / 338 / 328 | 31 of 36 |
| People of note born | 9,944 / 11,086 / 10,102 | 12,328 / 12,012 / 11,922 | 34 of 36 |
| Successions, a century | 200 / 220 / 208 | 219 / 214 / 222 | 24 of 36 |
| by right of birth | 13.3 / 10.0 / 12.5 | 9.3 / 8.2 / 8.8 | 12 of 36 |
| as eldest of the house | 2.2 / 6.3 / 6.5 | 7.3 / 1.3 / 10.5 | 19 of 36 |
| by strength of arm | 29.2 / 32.7 / 27.7 | 32.5 / 32.3 / 27.2 | 19 of 36 |
| chosen by the great | 29.8 / 31.8 / 30.2 | 30.2 / 36.3 / 39.8 | 24 of 36 |
| raised up when the line failed | 5.3 / 6.7 / 6.2 | 6.0 / 5.5 / 5.3 | 13 of 36 |
| a nobody raised up | 10.0 / 11.3 / 12.2 | 5.0 / 5.5 / 5.8 | 0 of 36 |
| Contested successions (a war for the throne), a century | 11.0 / 13.0 / 12.7 | 18.0 / 16.7 / 16.5 | 24 of 36 |
| New dynasties, a century | 64.3 / 67.0 / 63.5 | 60.8 / 64.3 / 63.7 | 17 of 36 |
| Clergy, % of people | 1.23 / 1.25 / 1.20 | 1.26 / 1.28 / 1.14 | 17 of 36 |
| People in towns over 10,000, % | 5.9 / 5.3 / 2.9 | 5.6 / 5.8 / 5.2 | 21 of 36 |

Remarriages are a quarter of marriages, inside the band and the record. Among human notables widowed in years 50 to
250, 42% of widows under 30 wed again, 12% at 30-39, 1% at 40-44 and none older; 58% of widowers under 40, 34% at
40-49, 12% at 50-59 and none at 60 or more. The order is the record's; the levels are lower than it, because only a
court seeks matches: a widowed noble outside one weds when a court picks them, or for love. Children per married
woman, growth, clergy and great towns are inside rules 20's spread. Food per head lies just below it on all three
medians, but its paired mean is 0.985 of its twin (95% 0.961 to 1.011) and it stays inside its band (0.9-1.05): read
as chance (a measure is flagged one time in ten with nothing changed). The rest is what remarriage does to the
notables. There are 17% more of them, and so more houses, alive and ended: a widower's made-up bride founds a house.
Successions by "a nobody raised up" halve (lower in every pair), because a realm whose line has failed now has nobles
to choose from. Contested successions rise from about 12 to about 17 a century (8% of successions; intel-003 puts
20-40% outside primogeniture), because the extra nobles include ambitious claimants. Fewer crownings are by right of
birth: realms founded are up 5% (95% 0.95 to 1.16), and a new realm starts under a tribal law. Rulers murdered read
0.91 / 0.99 / 0.94 per 100 years of rule against 0.83 / 0.83 / 0.84 (19 of 36 higher, 95% 0.98 to 1.24). `stats
--spread` flags 20 measures. Eleven have paired intervals clear of no change, all of them the notables and what
they make or tell: people born 1.17 and alive 1.19, houses 1.18, works 1.14, heart entries 1.48 (the remarriages),
lives 1.16, chronicle entries 1.07. Houses with minds fall 0.93: the extra houses are young made-up ones, which have
no mind yet. Trade's share of town income falls 0.95 (0.90 to 1.00). The other nine (towns, markets, trade links,
sieges won, monsters, magic, food per head, rulers murdered and the people's events) have paired means within 10% of
their twins, on intervals that span no change.

The golden world (seed 3, 40 years at 120 x 68) grows differently and is stored again, as are the books on record
and the snapshot's layout (format 14). `dynasty.rs` holds three tests:
`the_widowed_of_an_age_marry_again_within_a_span` (seed 2 at 240 x 135: 37 courtiers widowed young, none of the
widows weds within her year, and 34 of the 35 still alive or wed wed again in twelve years, each told in the
chronicle; the test asks for half); `the_widowed_past_the_age_do_not_marry_again` (seed 3: none of the 5 widowed past
the age weds in fifteen years); `the_children_of_a_second_marriage_inherit_after_the_first` (a young king, his line so
far dead, a son by his first wife: the court weds him again, the second wife's child is of the birth rule's house, the
son is heir under primogeniture and `heir_of`, and the second marriage's child once the son is dead; a step-mother
cannot wed her step-son).

Two tests read worlds the new history moved. `a_town_cut_off_grows_dear_and_a_fed_town_does_not` read the markets by
their place in the list, and on seed 5 a market closed during the twelve years, so the places no longer named the same
towns (it failed out of bounds); it now reads each market by its town, and holds as before.
`members_of_a_league_trade_with_each_other_untaxed` found no lane between two members by sea on seeds 1 to 8 by year
360; it now looks on seeds 9 to 16 after them, and finds one.

### The granary toward the record (rules 24, 0.24.0)

**A town held about ten times the grain of any society on record, and lost it at a third to a half the record's
rate.** Each town's granary took every surplus up to a year of its need (`GRANARY_YEARS` 1.0) and kept 0.95 of it a
year. Measured on rules 20's twelve seeds at 300 years, the world held 0.43 to 0.49 years of grain a head, the median
town 0.37 to 0.46 years, and a sixth of towns sat at the cap. The record: private carryover from one harvest to the
next about 2% of a harvest and below 5% (Saxony 1789 to 1830; Persson); Holland's city stocks two weeks to two months
of bread; the Qing ever-normal granaries 3% to 4% of the realm's need; grain in store lost 10% to 20% a year.

**Now there are three stores, each its own field and counted once** (`economy.rs`):
- **The town's granary** holds at most a quarter of a year (`GRANARY_YEARS`), keeps `GRANARY_KEEP` 0.85 a year (with
  `SALT_KEEP` and the wet as before), and a fed town puts by the share of its gap to the cap that its surplus is of the
  cap: `room * min(1, spare / cap)`. A household with little in store puts by most of a good year's spare, one nearly
  full little, since each measure held costs the same to keep and is worth less the more is put by. With every surplus
  put by (the first variant measured), the median town's surplus of 6% to 8% a year held 40% to 59% of towns at the
  cap at any keep in the record's range; with the filling rule under 1% are.
- **Merchants' stores** (`Town::merchant_grain`) buy only the glut, what a fed town ate past its need that its
  granary did not put by (until now it was lost), up to `MERCHANT_CAP` 5% of its need, and keep `MERCHANT_KEEP` 0.85 a
  year. The rest of the quarter a year it cost to hold grain (the barn, the interest) is paid within the town, so they
  never bid against the town's bread or its granary. They sell into their own town what it lacks after its harvest,
  dues and granary, before the realm's carts and the markets, and offer the rest on the market with the town's spare
  grain (`trade::grain_on_offer`): of the grain a town sold, their share is what they offered over all it offered.
- **The crown's granary** at its seat (`Realm::public_grain`) buys from the seat's glut, after the seat's granary and
  before its merchants, up to `PUBLIC_YEARS` a month of the seat's need (Haarlem's), at the seat's grain price while
  the crown's gold covers it, booked "granary bought". It keeps `PUBLIC_KEEP` 0.9 (rotated, so fresher). When the seat
  lacks bread after its harvest, dues, merchants and granary, it sells the seat what it lacks at the seat's usual
  price less `PUBLIC_DISCOUNT` 0.1, out of the seat's coin as far as it holds any ("granary sold"); a seat without coin
  is given it, so the purchase is the crown's whole loss.

A fallen town's merchant grain and an ended realm's granary are dropped. `State::store_books` holds, over the world's
life, what was bought into each store, sold out of it, lost in it and dropped, and each store balances against it every
year: `goods_are_neither_made_from_nothing_nor_lost` checks both, summed over every town and realm, beside the
market's own books (the merchants' grain on offer enters them as made, like a town's spare). Three saved fields raise
the snapshot format to 13 (`merchant_grain`, `public_grain` and `store_books`, each nought in an older world).

**Growth was held with `BELT`, 0.10 to 0.15.** Thinner stores lowered growth below rules 20's spread (0.456 / 0.455 /
0.441 against 0.461 to 0.480) through more single-year famines (22.7 to 31.8 spells per 1,000 town-years) and leaner
diets in years the store no longer covers. A shortfall of up to about a sixth of need is now borne by eating worse
(pulses, fodder grain, seed corn) and not by famine; the record's famines came with shortfalls of a quarter to a half,
or with bad years in a row. One re-tune was measured and kept; fertility was not touched.

**What moved, against rules 20.** Twelve seeds at 300 years (480 x 270), medians plain / nudge 1 / nudge 2, and in
how many of the 36 worlds rules 24 reads higher than its twin:

| Measure | Rules 20 | Rules 24 | Higher in |
|---|---|---|---|
| Grain held in granaries a head, years | 0.43 / 0.48 / 0.49 | 0.12 / 0.11 / 0.10 | 0 of 36 |
| The median town's granary, years | 0.39 / 0.37 / 0.46 | 0.14 / 0.13 / 0.09 | 4 of 36 |
| Its 90th percentile | 0.98 / 0.98 / 0.98 | 0.21 / 0.21 / 0.21 | 0 of 36 |
| Towns at the cap (0.95 of it or more), % | 17.0 / 16.3 / 17.3 | 0.7 / 0.6 / 0.9 | 0 of 36 |
| Merchants' grain, % of the world's grain want | 0.0 / 0.0 / 0.0 | 3.0 / 2.8 / 3.2 | 36 of 36 |
| The same in ordinary years | 0.0 / 0.0 / 0.0 | 3.3 / 3.2 / 3.6 | 36 of 36 |
| Crowns' granaries, % of grain want | 0.0 / 0.0 / 0.0 | 2.1 / 2.1 / 2.3 | 36 of 36 |
| Famines told (over 1,000 dead) a century | 3.7 / 3.3 / 3.7 | 3.3 / 3.2 / 3.0 | 16 of 36 |
| Town-years of famine, per 1,000 | 41.1 / 38.5 / 41.1 | 42.6 / 46.6 / 38.3 | 26 of 36 |
| Famines of one year, per 1,000 town-years | 22.7 / 22.4 / 23.6 | 26.1 / 30.3 / 25.5 | 32 of 36 |
| Famines of two years or more, the same | 7.2 / 6.8 / 7.4 | 6.7 / 6.9 / 5.8 | 16 of 36 |
| Grain's world price, year on year (sd of the log change) | 0.194 / 0.188 / 0.196 | 0.180 / 0.173 / 0.181 | 17 of 36 |
| A town's grain price, year on year (mean absolute log change) | 0.354 / 0.365 / 0.360 | 0.300 / 0.299 / 0.271 | 1 of 36 |
| Growth, % a year | 0.480 / 0.461 / 0.472 | 0.440 / 0.465 / 0.491 | 16 of 36 |
| Food per head | 1.030 / 1.031 / 1.052 | 1.044 / 1.034 / 1.020 | 15 of 36 |
| Towns over 10,000 | 1.0 / 1.0 / 0.5 | 1.0 / 1.0 / 1.0 | 9 of 36 |
| People in towns over 10,000, % | 5.9 / 5.3 / 2.9 | 4.8 / 4.5 / 3.7 | 14 of 36 |
| Clergy, % of people | 1.23 / 1.25 / 1.20 | 1.28 / 1.23 / 1.25 | 21 of 36 |
| Bankruptcies a century | 0.50 / 0.00 / 0.17 | 0.33 / 0.33 / 0.33 | 14 of 36 |
| Forced loans a century | 1.00 / 1.00 / 1.67 | 2.33 / 1.83 / 1.83 | 21 of 36 |
| Trade a year, gold | 221 / 211 / 226 | 185 / 190 / 199 | 8 of 36 |

Seeds 1 and 2 at 1,000 years, plain / nudge 1 / nudge 2:

| Measure | Seed 1, rules 20 | Seed 1, rules 24 | Seed 2, rules 20 | Seed 2, rules 24 |
|---|---|---|---|---|
| Grain held a head at year 300, years | 0.63 / 0.39 / 0.71 | 0.11 / 0.08 / 0.11 | 0.30 / 0.62 / 0.67 | 0.14 / 0.13 / 0.13 |
| The same at year 1,000 | 0.42 / 0.42 / 0.65 | 0.08 / 0.08 / 0.10 | 0.47 / 0.52 / 0.47 | 0.15 / 0.16 / 0.14 |
| The median town's at year 1,000 | 0.15 / 0.27 / 0.66 | 0.00 / 0.06 / 0.06 | 0.47 / 0.57 / 0.34 | 0.18 / 0.20 / 0.14 |
| Merchants' grain, % of grain want | 0.0 / 0.0 / 0.0 | 2.7 / 2.2 / 2.5 | 0.0 / 0.0 / 0.0 | 2.9 / 2.9 / 2.7 |
| Its trend, last third less middle third, points | 0.0 / 0.0 / 0.0 | 0.1 / 0.3 / 0.6 | 0.0 / 0.0 / 0.0 | 0.4 / 0.2 / -0.3 |
| Town-years of famine, per 1,000 | 32.0 / 39.7 / 31.9 | 37.0 / 44.1 / 35.7 | 39.4 / 38.6 / 38.8 | 40.9 / 39.4 / 38.5 |
| Growth, % a year | 0.276 / 0.247 / 0.237 | 0.212 / 0.186 / 0.214 | 0.237 / 0.254 / 0.269 | 0.220 / 0.204 / 0.187 |
| Forced loans a century | 15.7 / 15.7 / 15.5 | 7.9 / 5.3 / 4.7 | 8.2 / 18.7 / 24.1 | 25.3 / 14.1 / 5.3 |
| Trade a year, gold | 295 / 329 / 297 | 234 / 233 / 289 | 313 / 259 / 349 | 237 / 234 / 291 |

The stores are where the record put them: a town holds two months or less, merchants carry three hundredths of a
year, and none of it trends up over a thousand years. Famines that last one year are more common, and those that run
for years are not: the record's own reading, that stores eased a single bad harvest and did nothing in the second of
two. Grain prices swing less from year to year, by about a sixth in a town, as merchants sell into a lean year what
they bought from a glut. Growth, food, clergy, people in great towns and bankruptcies stay inside rules 20's spread at 300
years. Forced loans rise a little (above the spread at 300 years; fewer on seed 1 at 1,000, mixed on seed 2), and trade
a year falls about a tenth, since a glut the merchants hold is grain a town no longer offers at once. At 1,000 years
growth is lower in all six worlds (0.19 to 0.22% a year against 0.24 to 0.28%): the cost of thin stores compounds
over centuries where the 300-year spread does not show it, and a later step may want to look at it.

**What it does not do.** Merchants do not hoard in a famine (Ó Gráda finds hoarding no worse in famine years), bid
against a town's bread, or buy where no glut is; there is no law against engrossing. The crown's granary feeds only its
seat, buys only from its seat's glut, and does not crowd out the seat's merchants beyond taking that glut first.
Nothing here draws a random number.

The golden world (seed 3, 40 years at 120 x 68) grows differently and is stored again, as are the books on record and
the snapshot layout. `tests/stores.rs` holds the carryover band (merchants hold 1% to 6% of a year's want in ordinary
years of three small worlds, and a town in famine holds none), no runaway over a thousand years, and a dear year at a
seat selling its crown's grain, booked. Three market tests leaned on rules 20's history and were steadied:
`a_hungry_town_eats_the_food_its_market_bought_and_no_more` compares only towns whose granary was empty when the year
began (salt keeps a granary, read from the market awake and as the mean asleep), `a_town_cut_off_grows_dear_and_a_fed_town_does_not`
keys its towns by id (a town that fell after the markets' year shifted the markets), and
`a_town_gains_from_trade_only_what_it_sold_and_bought` looks in three more worlds for a market that dealt nothing.
`budget.rs` reads the markets at 23.3% to 28.2% of the rest of the year over seeds 1 to 7 (budget 28%), against
16.9% to 24.0% for rules 20 by turns on the same loaded machine: in milliseconds the markets cost what they did (692
to 728 against 688 to 812 over the seven worlds) and the rest of the year is about a tenth cheaper on rules 24's
smaller worlds, so the share rose with no new cost in the market. One reading of six touched the limit.

### Plain Iron needs iron (rules 25, 0.25.0)

**Plain Iron needed nothing.** `craft` opens a metal to a smith by skill, by the people's material cap and by
`NEEDS_MATERIAL`, which gated Steel and Silversteel on iron and the finer metals on brightsilver, adamantine ore and
dragonbone, but not Iron itself. So a realm with no iron on its land and none bought armed as well as any other, and
neither an iron road nor an embargo touched the commonest arms. Twelve seeds at 480 x 270 under rules 20: about half
the standing realms hold no iron and are not supplied with it (median share 0.57 at year 100, 0.50 at year 300).
Nothing in the markets read smiths either, so iron's want was its people's alone.

**Now plain Iron needs iron held or supplied** (`crafts.rs` `IRON_NEEDS`, read with `NEEDS_MATERIAL` through
`material_needs`; `Realm::has_resource` as before: a deposit, or the seat supplied last year). A realm with neither
forges Bronze, the floor of `MATERIALS`, which needs nothing: copper and tin are no gate anywhere and every realm needs
a metal it can always forge. The pick among open metals makes the same draw as before, so no draw is added.
`IRON_NEEDS` lives in `crafts.rs` and not in `tables.rs`, which `gen_tables.py` still makes from the Python engine's
tables (the tables check fails on a hand edit); it folds into `NEEDS_MATERIAL` once that table is owned by hand.

**And the smiths send for it** (`trade.rs` `IRON_A_PIECE`): a realm's seat wants a load of iron for each piece its
smiths forged last year (`Realm.made`, already in the snapshot), on top of its people's want and half again at war
like the rest of it. Pieces in any metal count, Bronze too, or a realm fallen to Bronze would stop asking and never get
its iron back. That bid is what lets an iron road or an embargo reach the arms: it is the same want whose half met
makes a seat supplied.

**Cut off, a realm keeps what it forged.** Every piece keeps its metal. The supply is last year's and a year of iron in
store still counts, so a cut bites the year after the store runs short; from then the smiths forge Bronze and
`Realm.arms` falls by the smoothing it always had, a tenth of the way to what was forged in each year something was: a
plain-Iron realm (0.7) reads as Bronze (under 0.5) in four forging years, has lost half its edge in seven and nine
tenths in twenty-two, and climbs back at the same pace when its iron returns. War raises the seat's iron want half
again, so a seat just supplied can lose its iron by going to war, as it could lose Steel since rules 12. Nothing new is
saved: the snapshot format and `LAYOUT` are unchanged.

**What moved, against rules 20.** Twelve seeds at 300 years (480 x 270), medians plain / nudge 1 / nudge 2, and in how
many of the 36 worlds rules 25 reads higher than its twin. A realm's arms tier is `Realm.arms` rounded (0 Bronze, 1
Iron, 2 Steel); realms are those standing with a town; battles are the frontier battles, the better-armed side the
one whose `Realm.arms` is higher by 0.05 or more.

| Measure | Rules 20 | Rules 25 | Higher in |
|---|---|---|---|
| Realms at Bronze, share, year 100 | 0.28 / 0.27 / 0.31 | 0.67 / 0.70 / 0.68 | 36 of 36 |
| at Iron, year 100 | 0.71 / 0.73 / 0.65 | 0.33 / 0.30 / 0.32 | 0 of 36 |
| at Bronze, year 300 | 0.16 / 0.14 / 0.18 | 0.55 / 0.58 / 0.56 | 36 of 36 |
| at Iron, year 300 | 0.57 / 0.65 / 0.65 | 0.28 / 0.19 / 0.22 | 2 of 36 |
| at Steel and above, year 300 | 0.22 / 0.18 / 0.16 | 0.14 / 0.21 / 0.20 | 17 of 36 |
| Arms of realms without iron, year 300 | 0.73 / 0.72 / 0.69 | 0.19 / 0.19 / 0.18 | 0 of 36 |
| Realms without iron, share, year 100 | 0.57 / 0.51 / 0.50 | 0.58 / 0.57 / 0.59 | 22 of 36 |
| the same, year 300 | 0.50 / 0.54 / 0.54 | 0.55 / 0.59 / 0.56 | 22 of 36 |
| the same, mean of years 101 to 300 | 0.50 / 0.54 / 0.52 | 0.48 / 0.50 / 0.48 | 21 of 36 |
| Iron wanted a year, loads, mean of years 101 to 300 | 1,165 / 1,128 / 1,056 | 1,205 / 1,266 / 1,210 | 27 of 36 |
| Iron sold between towns a year, loads, the same | 369 / 361 / 389 | 401 / 394 / 390 | 25 of 36 |
| Iron's world price, gold a load, the same | 0.0313 / 0.0313 / 0.0312 | 0.0306 / 0.0312 / 0.0310 | 15 of 36 |
| Iron's price at seats with no iron deposit, year 300, times the base | 1.14 / 1.18 / 1.19 | 1.19 / 1.21 / 1.19 | 18 of 36 |
| Iron's median town price, year 300, times the base | 1.12 / 1.12 / 1.10 | 1.15 / 1.14 / 1.13 | 21 of 36 |
| Battles won by the better-armed side | 0.49 / 0.50 / 0.50 | 0.51 / 0.51 / 0.52 | 24 of 36 |
| Battles with a better-armed side, share | 0.84 / 0.82 / 0.81 | 0.70 / 0.67 / 0.72 | 7 of 36 |
| A side's strength in battle, mean | 766 / 732 / 709 | 749 / 727 / 761 | 15 of 36 |
| Field host, % of people | 0.57 / 0.72 / 0.70 | 0.69 / 0.66 / 0.59 | 17 of 36 |
| Wars declared | 532 / 541 / 513 | 539 / 553 / 565 | 22 of 36 |
| Battles | 3,480 / 3,722 / 3,395 | 3,647 / 3,860 / 4,148 | 25 of 36 |
| Realms fallen (founded less standing) | 141 / 139 / 134 | 135 / 136 / 140 | 22 of 36 |
| Growth, % a year | 0.478 / 0.460 / 0.472 | 0.438 / 0.489 / 0.477 | 20 of 36 |
| Trade a year, gold, over the run | 220.7 / 210.6 / 225.9 | 216.9 / 213.3 / 198.6 | 17 of 36 |
| Trade at year 300 | 340 / 301 / 320 | 317 / 342 / 324 | 17 of 36 |

Half the realms now arm in Bronze where a sixth to a third did, and a realm without iron reads 0.2 where it read 0.7.
Iron is wanted and sold more, and the seats that buy it pay a little more, but the world's price does not move: the
bid is at the seats only and adds a few per cent to a want that is mostly people's. Wars, battles, realms fallen,
growth and trade stay inside rules 20's spread. `ageforge stats --spread` moves 7 measures of about a hundred (chance
alone moves about ten); among the pairs, towns and markets are 3% more (interval clear of none), people living 10%,
battles 8%, crowns in debt 41% (medians 5 to 6.5 a world, then 7 to 8.5), and children a mother 4% fewer (5.2 to 5.0, below the spread).
The battle term is small by design (`1 + 0.04 * arms`, at most 2.8% between Bronze and Iron against a die of 0.6 to
1.4), so the better-armed side wins barely more often, and fewer battles have one.

**A larger bid was tried and dropped.** Three loads a piece made the price plain (world price 0.0313 to 0.0337 over
years 101 to 300, higher in 32 of 36) but put growth above rules 20's spread (0.515 / 0.525 / 0.488, paired 8% up,
interval 4.5% to 12%), and a larger seat want is a larger half to meet, so more realms went without iron (0.54 to 0.58).

**Books carried abroad fall by a third** (works.md "a copy is carried by merchants" over the 36 worlds: 2,233 to 1,493;
worlds with none, 8 to 16). `books_abroad` reads only the year's 128 busiest lanes (`LANES`), and the seats' iron bought
from their own realms' mines crowds cross-realm lanes out of that list. `tests/lots.rs` searches on to seed 8 at 240 x
135 for a book carried abroad (seeds 2 to 7 carry none under rules 25).

`tests/arms.rs` holds the rule: in every year of three worlds a realm with no iron forges only Bronze and realms with
iron forge Iron; a realm without iron whose seat the gods glut with iron is supplied the next year and forges Iron; and
under the gods' embargo with every other realm, a realm armed from bought iron loses it and its arms follow nine tenths
of the year before exactly in each forging year, its old pieces keeping their metal (seed 2: the Hold of Burdum, cut
off 24 years, 0.68 to 0.05). The golden world grows differently and is stored again, as are the books on record: the
same events in its chronicle, small numbers elsewhere, and iron in trade.md wanted 55 loads instead of 41.

### Tyranny and reform (rules 26, 0.26.0)

**Tyranny was temperament, and reform had nowhere to go.** A ruler's tyranny was a drip from their traits (a cruel ruler
about +0.5 a year) kept at 98.5% a year, plus a few acts (a purge +8, a plotter executed +5, a faction's leader +6).
Over twelve seeds at 480 x 270 for 300 years under rules 25, 0.1% to 0.2% of reigns reached 40 and none reached 60, so
"is called a tyrant", the epithet, the liberty faction and the Concord's confrontation, all waiting at 40 or 60, never
woke. Reform pressure built only where the great disliked their government, in practice tribal realms, and its targets
asked for views the peoples could not hold: in a census of rules 20 (twelve worlds, 300 years) 161 of 162 reform rolls
found no target, and there was no charter of liberties at all.

**Now tyranny is a record of what a ruler does** (`governance.rs`). The acts the charters of the record name are
counted against the crown that does them, through `tyrant_act`: a forced loan +20 and a default +20 (money without
consent), each step of a crisis surtax +5, each duke stripped of a title after a failed faction +10, raising the
crown's authority +12, and a rising of the common folk crushed by the crown's host +8 (risings at most +16 a year). A
cruel ruler's acts count double, a paranoid one's double, one both three times. Executing a plotter or a faction's
leader is +20 (was 5 and 6), whatever the temper. Every act, old and new, adds at most 40 a year (seizing the throne
is not an act); the ledger for the year is kept in `memory::Scratch`, never saved, since acts happen only inside a
year and a snapshot is written only between years. Tyranny keeps 99% of itself a year (was 98.5%), so a reign's acts
fade slowly within it; the drip is unchanged, and temperament alone leaves a cruel and paranoid ruler under 25 after
thirty years. The weights are the census's (two heavy acts in a few years make 40, three a tyrant), and the chronicle
names the act that made one: "is called a tyrant now, after the forced loans". Fear saturates (`opinion.rs` `dread`
reads at most 40 of tyranny), and against a tyrant a duke who would join a liberty faction is bolder by 5 for each town
the realm lost this reign, up to five.

**Reform gathers from grievance and defeat, and asks for what fits** (`civics.rs` `reform_year`). Pressure keeps 95%
a year and gathers 0.02 for each point of the ruler's tyranny past 20, the burghers' anger (their mood below nought,
weighed by their share), +1 for a forced loan, a default or a lost war, +0.3 for a surtax step or a town lost, and in a
realm past tribal custom how far the great are from the rule they live under, as before. At 4 the great act, one year
in five. They ask for the government that best fits their views, each weighed by their standing (a duke 3, a lord or
councillor 2, a merchant by the realm's burgher share against a tenth, a priest 1), their views pushed against
authority by the ruler's tyranny: a republic or a theocracy only where it fits better by 0.05, the gates are open
(Guild Charters, a duchy or kingdom, ports or burghers; Monastery Schools and priests a fifth of the weight) and the
realm has not changed its rule in 50 years; failing that a charter of liberties, if the ruler is a tyrant (25) or the
crown sits above its first law, and no charter was granted in 30 years. Tribal custom takes neither. One
`grant_charter` (`titles.rs`) serves the reformers and the liberty faction: the crown comes down a law, the ruler loses
35 of tyranny and 10 of legitimacy, the pressure is spent, and both wait out the 30 years. A ruler gives way without a
fight if their legitimacy is under 40, they are content or kind, or the realm lost three towns this reign; otherwise
there is a reform war, won by the great at `0.35 + 0.3 (1 - legitimacy/100) + 0.03 x towns lost`, at most 0.8 (was a
flat 0.45). Beaten in a war for a charter, the ruler keeps the throne and grants it; a war for a new form costs the
ruler the throne as before. No draw is added: the yearly roll is drawn only for realms past tribal custom at 4, and the
war's draw keeps its place. Nothing new is saved: the charter's cooldown and the 50 years' settle are entries of
`Realm.ultimatum_cooldown`, so the snapshot format and `LAYOUT` are unchanged.

**What moved, against rules 25.** Twelve seeds at 300 years (480 x 270), medians plain / nudge 1 / nudge 2, and in how
many of the 36 worlds rules 26 reads higher than its twin. A reign's peak is the highest tyranny its ruler is seen at;
the counts are of chronicle lines, a world-century (300 years are three).

| Measure | Rules 25 | Rules 26 | Higher in |
|---|---|---|---|
| Reigns reaching 40, share | 0.18% / 0.13% / 0.07% | 4.1% / 3.6% / 3.7% | 36 of 36 |
| Reigns reaching 60, share | 0 / 0 / 0 | 1.7% / 1.0% / 1.2% | 36 of 36 |
| Called a tyrant, a world-century | 0 / 0 / 0 | 3.67 / 2.33 / 2.67 | 36 of 36 |
| Charters of liberties, a world-century | 0 / 0 / 0 | 1.67 / 0.83 / 1.00 | 31 of 36 |
| Reform wars, a world-century | 0 / 0 / 0 | 1.17 / 1.00 / 1.17 | 32 of 36 |
| Republics and theocracies at year 300, share | 0 / 0 / 0 | 0 / 0 / 0 | 3 of 36 |
| Risings | 18 / 17 / 12.5 | 17.5 / 19.5 / 16 | 21 of 36 |
| Wars declared | 520 / 512 / 480 | 562 / 520 / 502 | 18 of 36 |
| Realms fallen (founded less standing) | 148 / 142 / 145 | 140 / 139 / 143 | 16 of 36 |
| Growth, % a year | 0.482 / 0.464 / 0.429 | 0.437 / 0.429 / 0.437 | 16 of 36 |
| Trade a year, gold, over the run | 197 / 177 / 192 | 205 / 186 / 197 | 21 of 36 |

Pooled over each nudge's twelve worlds: 3.5% to 4.2% of reigns reach 40 and 1.1% to 1.5% reach 60; a tyrant is named
2.5 to 3.4 times a world-century, in every world; charters come 0.8 to 1.7 times a world-century, in 10 or 11 worlds
of 12, all by reform (no liberty faction won one); reform wars 1.2 to 1.7. No realm took a new form by reform in 300
years (Guild Charters come late and a republic must fit the great better by 0.05, which merchants worth a tenth of the
burgher share never make it); the republics standing at 300 are free communes, at most 15% of a world's realms. Elves
stay tribal through 300 years, so they neither take charters nor fight for them. Wars, realms fallen, growth and trade
stay inside rules 25's spread. `ageforge stats --spread` moves 10 measures of about a hundred (chance alone moves about
ten): battles and the war and people events up (the people's events with an interval clear of none: tyrants and their
risings are told), population below the spread (246,000 / 236,000 / 222,000 to 222,000 / 221,000 / 216,000, paired
0.98, interval 0.89 to 1.08), town wealth and trade loads a little down, children a mother up. Risings are 15% more
among the pairs (interval 1.00 to 1.35), inside the spread.

`governance.rs` and `civics.rs` hold the rule in their tests: each act's weight, the temper's multiples, the yearly cap
with risings inside it, the decay and the drip alone, the line told once on crossing 60, fear saturating at 40; the best
fit (a theocracy for priests of its views, the 0.05 margin, the 50 years' settle, a charter for a tyrant or a raised
crown, the 30 years' cooldown, a republic only through its gates), a yielding ruler's charter, a tribal realm under any
pressure taking none, a reform war for a charter that never costs the throne, and the year's pressure. The golden world
and the books on record are stored again (seed 3's books part at year 16, where the slower decay first reaches a
mood; its forty years tell no tyrant). Two tests were mended for the new history, neither by moving a seed:
`tests/agency.rs` plays every hero and checks the deeds of the year (seed 5's first hero dies at sea before her turn,
and the test read the order itself as her deed), and `tests/trade.rs` holds the cut-off town's price to its level only
in the years its own want does not fall (seed 5's town now shrinks without salt, and its price follows its want down).

### Charters of liberties (rules 29, 0.29.0)

**A liberty faction never won its charter, and the few it won were tribal.** Under rules 28, over twelve seeds at
480 x 270 for 300 years, charters came 1.00 / 1.17 / 0.83 times a world-century (median, plain / nudge 1 / nudge 2),
nudge 2 under the floor of one, and nearly all by reform: liberty factions won 10 in 108 world-centuries, 8 of them in
tribal realms, which take no charter from reform. Counted gate by gate, a duke on the crown's own land and of its
people under a tyrant at 40 dared rise in one year of seventeen (dread outweighs boldness in two of three), and when a
faction did form its strength against the rest of the realm, demesne and every duke who stayed home, was 0.31 at the
median: 92% of the factions outside tribal realms fell under the 0.7 a faction needs to press its demand, and in
300 years they won 2.

**Now grievance and weakness stand behind the barons** (`titles.rs` `factions_year`). A liberty faction carries the
realm's pressure for reform: its strength is multiplied by `1 + reform / REFORM_AT`, doubled at the 4 where the great
act, so the grievances reform gathers (a tyrant's acts, forced loans and defaults, wars and towns lost, the burghers'
anger) are what make the dukes dangerous. In a war over a charter the dukes of the crown's own land and people who do
not rise stand aside, since the charter would bind the crown for them too: the tyrant fights with the crown's own towns
and the dukes of other lands and peoples. Tribal custom unseats a tyrant rather than binding one: under it a duke who
would have joined a liberty faction is a claimant, so no charter is won there by either path. Nothing else changed: the
dread and boldness rules, the 0.7 and 1.6 an ultimatum needs, the ruler's choice and the war's draws, `grant_charter`,
reform's thresholds and weights and its charter test (tyranny 25 or crown law above 1). No draw is added and nothing
new is saved: `SNAPSHOT_FORMAT` and `LAYOUT` are unchanged.

**What moved, against rules 28.** The same 36 worlds, medians plain / nudge 1 / nudge 2 (pooled where marked).

| Measure | Rules 28 | Rules 29 |
|---|---|---|
| Charters of liberties, a world-century | 1.00 / 1.17 / 0.83 | 1.17 / 1.17 / 1.17 |
| pooled | 1.33 / 1.28 / 0.97 | 1.61 / 1.36 / 1.28 |
| won by a liberty faction, pooled | 0.08 / 0.08 / 0.11 (8 of 10 tribal) | 0.28 / 0.17 / 0.25 (none tribal) |
| Worlds with a charter, of 12 | 12 / 11 / 11 | 12 / 12 / 11 |
| Reigns reaching 40, share | 3.9% / 4.0% / 3.5% | 3.9% / 3.6% / 3.8% |
| Reigns reaching 60, share | 1.5% / 1.5% / 1.4% | 1.5% / 1.5% / 1.4% |
| Called a tyrant, a world-century | 4.17 / 3.33 / 3.00 | 3.83 / 3.17 / 3.17 |
| Reform wars, a world-century | 1.83 / 1.50 / 1.33 | 1.83 / 1.33 / 1.17 |
| Wars declared | 526 / 521 / 560 | 518 / 506 / 558 |
| Realms fallen (founded less standing) | 153 / 143 / 144 | 150 / 140 / 140 |
| Growth, % a year | 0.481 / 0.413 / 0.442 | 0.460 / 0.415 / 0.487 |
| Trade a year, gold, over the run | 204 / 196 / 201 | 208 / 199 / 199 |

Outside tribal realms liberty factions pressed 37 demands where they pressed 9, and won 25 charters (13 yielded, 12
by war; 12 were crushed) where they won 2. Republics and theocracies stay under 10% of any world's realms at 300. Wars,
realms fallen, growth and trade stay inside rules 28's spread; `ageforge stats --spread` moves 3 measures of about a
hundred (chance alone moves about ten): towns founded a little up (paired 1.017, interval 1.001 to 1.033), clergy and
trade loads a little down with intervals across no change.

`titles.rs` holds the rule in `a_liberty_faction_can_win_a_charter`: the faction forms against a tyrant and its
strength doubles at `REFORM_AT` and triples at twice it, its ratio matches the hand count with the land's other dukes
standing aside, a faction too strong to refuse makes the ruler bind the crown (crown law 2 to 1, tyranny 60 to 25,
legitimacy down 10, pressure spent, the 30 years' cooldown holding against a second), and under tribal custom the same
duke is a claimant and no charter comes. Seed 3's forty years see no tyrant at 40, so its books and the golden world are
unchanged, stored under rules 29.

### Murdered rulers: one roll a year, and the hired knife in it (rules 30, 0.30.0)

**Rulers were murdered three times as often as the record.** On finished reigns, human rulers were murdered 2.9
times in 100 years of rule against Eisner's 1.0, and 40% of human reigns ended in murder against 14-15%. The
calibration book had read 1.0 because it divided by the years of every reign, living ones included. Two causes:
`dynasty::plots` rolled once for each plotter, so courts of several plotters stacked, and one able plotter alone gave
up to 8% a year whatever drove them; and the Quiet Hand rolled its own contracts on rulers (`society::contract`),
a quarter of all the murders, unseen beside the plots.

**Now there is one roll a year for the ruler.** Each plotter's danger is their cunning over the guard, how far they
are driven (dislike alone a quarter; ambition, a claim of blood, the regency, a vendetta and hatred more) and how near
they stand (the court at hand, a renowned lord elsewhere at half). The most dangerous sets the odds (1% a point, at
most 8%), more plotters raise them by the square root of their number (at most 12%), the ruler's legitimacy guards
them, the court's Bodyguard joins the guard, and the long-lived plot at the pace of their lives. The hand that strikes
is drawn by danger. An enemy at war whose ruler would buy a murder and can pay a year of the realm's revenue sets the
Quiet Hand's best free blade in the same roll, one blade to one contract a year; the guild's own contracts keep to
heroes.

**The calibration book** counts murders on finished reigns, a row for each people with the human band scaled by
lifespan, and the share of finished human reigns that ended in murder, with the Quiet Hand's share shown. People in
towns over a line are counted on the town proper (its people who do not work the land), over 2,000, 5,000 and
10,000, the last judged only in a world of a million. `metrics.json` counts pitched battles and skirmishes apart.

Judged on twelve seeds with nudges 1 and 2 (`research/2026-12-09-regicide-and-towns/`): human rulers 2.87 to 1.36
murders per 100 years of finished reigns, dwarves 1.49 to 0.19, orcs 2.98 to 1.82, elves 0.92 to 0.04 (a shade under
their scaled floor); human reigns ending in murder 40% to 21%. Fewer successions mean fewer civil wars and breakaways:
realms founded fall 2.4%, towns 4%, and the houses that come to a throne and grow a mind 15%. Population, growth and
every demographic band hold.

### Friends and rivals outside the court (rules 31, 0.31.0)

**Three faults in who holds whom (#73).** `gain_hook` set an existing hook to the new strength whatever both were, so a
ruler who spared a plotter for their loyalty (a strong hook) lost it to a weak one when the plotter became their lover,
and the chronicle announced a weak hook where a strong one stood. Friendships and rivalries formed on their own only
between a ruler and their council; two smiths of one town or two heroes of one party never took to or against each
other, however their opinions ran. And nothing ended a rivalry but a played person's act, a request or a spell.

**Now** (`opinion.rs`; `research/2026-12-09-relationships/`):
- `gain_hook` keeps the stronger hold, upgrades a weak one, and tells only a real change.
- `circles_year`: the grown people of a home town (those of a house or of land, and the rest, apart), a hero party and
  a guild form bonds by the court's thresholds (now named `FRIENDS_ABOVE` and `RIVALS_BELOW`): one meeting a circle a
  year and one more for each eight members, on 10% for a town, 20% for a party and 5% for a guild, two members drawn at
  random. Spouses are left out; no one past five living friends and rivals (`MOST_TIES`) takes up another, and the
  world forms at most four and one for each hundred living a year. Townsfolk not yet met are not people of the world
  and stay out of it.
- `bonds_end_year`: rivals make peace once neither remembers a wrong of the other or has sworn vengeance on them and
  their opinions, the rivalry set aside, are back to -40 or above, on 3% a year and 6 more for kin or a spouse, 4 for a
  common foe, 3 for a guild in common and 3 for a shared faith (`peace_chance`); each remembers the peace (+10, fading
  in ten years). Friends whose opinions, the friendship set aside, fall below nought drift apart on 20% a year, and
  below -40 part as rivals. Each is told, and written in a tracked life.

New draws, in `opinion_year` after the court's: a meeting's chance and its pair, and the chance of each peace and
parting that could happen. No new saved field: `SNAPSHOT_FORMAT` and `LAYOUT` are unchanged.

**What moved, against rules 29.** The 36 worlds (twelve seeds at 480 x 270 for 300 years, plain / nudge 1 / nudge 2),
medians. Bonds are counted in `details.md`.

| Measure | Rules 29 | Rules 30 |
|---|---|---|
| Friends made by neighbours, a world | - | 854 / 788.5 / 782.5 |
| Rivals made by neighbours | - | 70 / 62.5 / 53.5 |
| Friends and rivals made by party comrades | - | 35.5 and 22 / 34 and 21.5 / 34.5 and 24.5 |
| Friends and rivals made by guild fellows | - | 51.5 and 28 / 56.5 and 28 / 56.5 and 29 |
| Friends and rivals made at court | 825 and 61.5 / 742.5 and 53.5 / 766.5 and 62.5 | 724 and 57.5 / 752 and 65.5 / 723 and 57 |
| Rivals at peace / friends drifted apart / fallen out | - | 2, 2, 2 / 1, 2, 2 / 1, 2.5, 2 |
| Heart events told | 2118 / 1868 / 1946 | 3066 / 2946 / 2826 |
| Infant deaths, % (band 22-32) | 27.3 / 27.1 / 27.3 | 26.8 / 27.1 / 26.9 |
| Land workers, % (band 55-90) | 70.3 / 71.4 / 70.7 | 71.8 / 71.5 / 72.0 |
| Rulers murdered, per 100 years of rule | 0.94 / 0.94 / 0.85 | 0.92 / 0.94 / 0.93 |
| People alive at 300 | 1092 / 989 / 1156 | 1062 / 1056 / 1121 |

Most rivalries the circles make are between neighbours of two peoples and two faiths (people 20 apart, faith 30 to 60),
which no fading memory mends: on seed 1 every living rival pair without a grudge stood 40 to 82 below nought with the
rivalry set aside. So peace is rare (73 in the 36 worlds: 33 by time alone, 25 in a shared faith, 13 by a guild, one by
kin and one against a common foe), and it comes where a grudge made the rivalry. `ageforge stats --spread` moves 7
measures of about a hundred (chance alone moves about ten): heart events, minor events and chronicle entries up (the new
lines), and four whose paired intervals cross no change (delves and towns founded down, infant deaths a little down and
land workers a little up, both inside their bands). The snapshot is no larger (mean ratio 0.999); `opinion_year` costs
about 0.23 ms more a year at 480 x 270 (0.2% of a year's phases to 1.0%).

`tests/relations.rs` holds each part: a strong hook survives a weak one in silence and still upgrades one; two
townsfolk who think the world of each other become friends (seed 5: in five years) and two with a grudge rivals, and no
one past five ties takes up a sixth; rivals make peace once their grudges fade (twenty years on) but not while a wrong
is remembered or their dislike stands, and kin, a common foe, a guild and a faith raise the chance; betrayed friends
fall out as rivals and soured ones drift apart.

Ten tests were mended for the new history, none by moving a seed (the mended `talk`, `spellbook`, `stores` and `trade`
files pass under rules 29 too):
- `tests/world.rs`'s broken-world check breaks someone alive: the first on the living list dies in year 12 now.
- `tests/talk.rs`:
  - its newcomer goes to the first seat with someone grown in it (seed 57's first has no one);
  - the back-and-forth test talks with the most patient of the realm (seed 61's first resident is shy and ends it);
  - an approach is checked to name the player as the speaker knows them, which is how it has been told since the voice
    came (the name was there before only in the closing hint of a sitting still open);
  - the kinds of trouble are counted among people whose town is fed (seed 57's year 150 is now a great famine, 13 of
    43 towns, where every starving person's first trouble is bread).
- `tests/spellbook.rs`'s third target is the next of the weak alive after the year it waits.
- `tests/stores.rs` bounds merchant grain by the most people it may have been bought for, kept at `MERCHANT_KEEP` a
  year (seed 2's people halve over five years from 489, and grain bought in 493 is still held in 495).
- `tests/trade.rs`:
  - the town cut off is held to its climb from its second year, once it has eaten what it held;
  - the shut road reads all twelve worlds its note measured (the first eight now give seven worlds and a median of
    1.17; twelve give 1.36, and 1.69 under rules 29).
- `src/ui.rs`'s follow test picks a ruling house with someone in it besides its head (seed 3's first now ends with its
  head).
- `src/agents.rs`'s immersive test caught a game word in the immersive text itself: a ruin "one level deep". It is now
  "one floor deep" (`immersion.rs`), as the Python twin had it.

### Dragons as their design meant (rules 32, 0.32.0, snapshot format 24)

**Dragons were untouchable.** Across main's 36 worlds 310 dragons lived and 6 were slain, all by shinobi. Heroes'
hunts skipped them (`nearest_monster`), and the Hall's dragon quest wanted a party of four at the Star Seal that
none ever made. "Takes wing" fired 9 times: aggressive dragons had no point at which they fled, fights were rare, and a
flight set a year and remembered nothing. No young lived at year 300, because `breed_dragon` refused any clutch while
seven dragons lived anywhere.

**Now** (`dragons.rs`, `research/2026-12-09-dragons/`):
- **Slaying.** A band, a realm's host with a Dragonslayer, or a calamity can kill a dragon. The odds are rules 27's ratio
  against the dragon's guard (its strength by stage, wyrmling 0.5 to ancient 6, with half a parent's while young and
  near), so elders and ancients stay nearly untouchable. A slaying is told as a great event: a bane-name for the slayer,
  the Dragonslayer calling, a song or an epic, and the hoard, bone and parts into the world.
- **Flight and grudges.** Every temper can flee, and a narrow win lets the dragon break away. It keeps a grudge
  (realm, town, person, due 15 to 60 years on), hides to heal, then returns, burns the town and hunts whoever wounded it.
- **The young.** A clutch needs room on the land, not a cap on the world. First flight, first lair, first town burnt
  and coming of age are told; eggs can be stolen or bought.
- **Tribute.** A tithe can lapse for famine, an empty treasury or pride, and the next burning says why. Forty years of
  tribute can raise a faith of the dragon, with its holy site under the lair. A dragon guards its tributaries.
- **Dragon-kin.** A pact at the lair gives a ruler the `dragonblood` gene.
- **A bestiary** of 31 `dragon_*` measures in `metrics.json`, compared by `ageforge stats`, and a Dragons section in
  `bestiary.md`.

Judged on twelve seeds with nudges 1 and 2: dragons slain 0.62 a world-century (main 0.06), in 8 of 12 worlds; young
dragons alive at year 300 in 9 of 12 (main 2); 2.4 flights and 1.2 returning grudges a world; dragon faiths in 6 of
12. The four peoples' bands hold.

**Two repeats in talk.** A speaker asked about one thing scores of times could repeat a line word for word in two ways,
both closed here. `fresh_line` now gives up on a topic's line that is only a repeat (the speaker says they have told all
they know), and an exchange drops a topic's line that `dedupe_sentences` trimmed down to words heard in another.

### Herds, fisheries, salt and cloth (rules 33, 0.33.0, snapshot format 25)

**Fish and meat were a slice of the grain no one made, and the world had no wool or cloth** (#75, part 3). Under rules
29, over twelve seeds at 480 x 270 for 300 years with nudges 0 to 2, fish was met for 2% of its want at year 300 (median;
0 to 88%) at 7.7 times its base price, meat for 4% at 4.2 times, and salt for 32% at 3.7 times. A town's spare food above
1.06 years of need was offered as a fixed split (fish 30% in a port, meat 15% everywhere), wanted only by hungry towns, and
no one fished, herded or shore a sheep; salt came only from salt cells. Research note:
`research/2026-12-09-herds-fish-salt-cloth/README.md`.

**Now food is made by those who make it** (`economy.rs`). A cell's food points are split by what gives them (`GRAZED`,
`FISHED`): a town's own sea and a fen's eels are fished, a terrain's grazing share feeds its herds, and the rest is
tilled as before (every old multiplier on it). The ploughmen fill what the herds and fishers leave, up to `PLENTY` of
need, and `Town.made` keeps the year's grain, fish and meat (their sum is `food_prod`).
- **Herds** (`Town.herd`, in head: a cow, or ten sheep or swine) graze the rough pasture and the land beyond what the
  town's hands can till (`FALLOW`), give `MEAT_A_HEAD` of meat and milk and, by the sheep in them (`SHEEP`), wool;
  they grow back toward their pasture at `HERD_GROWTH` a year (`herd_grows`: half to nine tenths in eleven years). An
  occupier eats a tenth a year, raiders who take a town drive off `RAIDED_HERD` (monsters, a border fight by the share
  it is lost), a hungry town eats up to `HUNGRY_HERD` of its beasts, and a murrain (`MURRAIN` a year, one draw, two more
  when it comes) falls on a landmass and kills a fifth to three fifths of its herds; it is told and kept in
  `State.murrains`.
- **Fisheries.** A port fishes the open sea within `FISHING_REACH` that no town holds, sharing each cell with the ports
  that reach it, with at most `FISHERS_MOST` of its people at sea; it eats what its diet asks and salts the rest for
  sale. The catch follows the cold (`catch_at`: the year's and the age's warmth). Salted fish keeps (0.7 a year) and
  travels; meat walks to market at half the carriage of grain.
- **Diets.** Every town wants its people's fish and meat (`MEAT_DIET`, `FISH_DIET` by class) beyond what is on its table;
  where its faith teaches charity a third of the meat is fish on fast days (`diet`). Food sent to a seat, bought by the
  great market or moved by the carts carries its fish and meat (`carry`), and inside a realm the carts take a grazier's
  beasts to towns short of meat and bring as much grain back (no town's food is changed by it). A town offers its meat
  beyond its diet, then grain, as far as it has food to spare. Fish and meat are no longer necessities: a town short of
  them eats bread, so their price answers a shortage as a comfort's does.
- **Salt.** Ports on warm, dry coasts (`SALT_WARM`, `SALT_DRY`) make sea salt in pans, `SALT_A_SHORE` a shore cell, less
  in a wet summer; salting the catch for sale and the meat sent to market wants salt (`SALT_A_FISH`, `SALT_A_MEAT`).
  Mined salt and brine are as they were.
- **Wool and cloth** (two new goods, 27 and 28). A quarter of a town's craftsmen are weavers and fullers (`looms`),
  working broadcloths as far as last year's wool came to them, a quarter more where forty or more keep a weavers'
  guild; they send for wool, and the rest of the bench makes wares. Cloth is a staple that sells far (bulk 0.13).
- **Books.** `trade.md` has "Herds, fisheries and cloth" (herds, murrains, the food by maker, the salted catch, the salt
  pans, the weavers' guilds); a town's page has its land; `calibration.md` has the share of food that is not grain
  (band 10 to 25%), the murrains a century and the year's wool and cloth; `metrics.json` has `herds`, `murrains`,
  `fish_salted`, `wool_made`, `wool_sold`, `cloth_made`, `cloth_sold` and the band `non_grain_food_pct`.

**What moved, against rules 29.** The same 36 worlds at year 300, medians plain / nudge 1 / nudge 2.

| Measure | Rules 29 | Rules 30 |
|---|---|---|
| Fish: want met | 1% / 2% / 2% | 38% / 32% / 46% |
| Fish: world price over base | 7.57 / 7.83 / 7.83 | 1.35 / 1.42 / 1.22 |
| Meat: want met | 3% / 3% / 6% | 10% / 12% / 7% |
| Meat: world price over base | 4.21 / 4.24 / 3.90 | 2.06 / 2.22 / 2.30 |
| Salt: want met | 31% / 36% / 30% | 34% / 32% / 29% |
| Salt: world price over base | 3.92 / 3.53 / 3.71 | 3.89 / 3.82 / 4.01 |
| "Salt doubles in price" lines a world | 48 / 40 / 43.5 | 35.5 / 37 / 35.5 |
| Food that is not grain, % (band 10 to 25) | - | 18.9 / 18.3 / 17.1 (4 of 36 above) |
| Fish salted for sale, loads a year | - | 6,818 / 6,271 / 8,871 |
| Wool made / sold between towns, sacks | - | 2,068 / 1,922 / 1,513; 185 / 235 / 274 |
| Cloth made / sold between towns, broadcloths | - | 5,145 / 5,166 / 4,468; 652 / 766 / 761 |
| Herds, head a person | - | 1.57 / 1.32 / 1.28 |
| Murrains a world | - | 12.5 / 12 / 12 |
| Food grown a head (band 0.9 to 1.05) | 1.016 / 1.045 / 1.028 (13 of 36 outside) | 1.023 / 1.019 / 1.025 (4 outside) |
| Growth, % a year (band 0.3 to 0.7) | 0.460 / 0.415 / 0.487 | 0.501 / 0.515 / 0.484 |
| Workers on the land, % | 70.3 / 71.4 / 70.7 | 71.4 / 70.1 / 71.1 |
| Famines | 9.5 / 8.5 / 10 | 6.5 / 6 / 6.5 |
| People | 237,734 / 199,888 / 245,614 | 262,149 / 274,905 / 252,447 |

`ageforge stats --spread` moves 10 measures of about a hundred (chance alone moves about ten). Those whose paired
interval excludes no change: famines down (0.67, 0.56 to 0.79; a hungry town eats into its herds), people up (1.11,
1.02 to 1.20) and town wealth up (1.11), loads sold up (1.48, two new goods), monsters alive a little down (0.96); growth
is up within the spread (1.08, 1.00 to 1.14). Merchant houses rose 196 times against 189, eleven of them on wool or
cloth ("House Belhaven grows rich on the cloth trade of Harbridge").

**What is left: the market's one seller.** Fish is now made in plenty (the salted catch exceeds the fish wanted in two
of three probed worlds, and the warm coasts' pans make 1,400 to 4,200 loads of salt a year), but most of it is never
sold: each town sends to the one cheapest seller it has heard of, and when many sell in small lots every town of a
country sends to the same idle one, priced at the floor, which runs dry; the next year another. Two changes to the
market were tried and dropped, as they moved little and would have moved every good: telling the word again with
oversought sellers marked up (want met for fish and meat barely moved, at more processor time), and exporters pricing
their stock against what they make rather than dumping it at the floor (36 worlds: fish 42% against 40%, meat 8% against
11%). A cattle-for-corn swap through the market lifted meat to 35-48% in a probed world but sent the pastoral towns for
grain all at once, which the same rule left half unmet, with more famine; the realm's carts carry the beasts instead.
Letting a town buy from more than one seller is a change of its own (and #83, a relay's price after its seller is shut,
is another).

`core/tests/herds.rs`: a town's food is its makers' (every town, every decade); herds and fleets make meat, fish and wool;
raiders drive off `RAIDED_HERD` of a town's beasts and a herd grows back from half to nine tenths in 9 to 13 years and no
further; a murrain thins a landmass's herds and is told; sea salt only from warm, dry coasts (both kinds seen); with no
wool at any loom no cloth is woven, and cloth is sold between towns, as far as grain goes; fish and meat are sold and
under three times their base at year 200. Tests that read a world's history were rechosen for rules 30's: the archmage's
bound in `fates.rs` follows the strength she was drawn with; `hands.rs` finds a realm with writing among seeds 8 to 15;
`talk.rs` finds a seat with someone grown, and its repeat test moves to seed 64 (under rules 29 nine of seeds 60 to 71
already repeat a line in 95, a speaker's weather lines running out); `trade.rs`'s shut road reads a salt seller with half
the trade over sixteen seeds (rises 1.095 and 1.072) and allows a tenth for #83. A ruin in an immersive seat's dispatch
is so many floors deep, not levels (the seat's test forbids the word, and seed 3 now has a one-floor ruin near the
seat). `SNAPSHOT_FORMAT` is 24 (`Town.herd`, `Town.made`, `State.murrains`); the golden world and the books are stored
under rules 30.

### Fraying realms: overstretch weakens before it breaks, and hordes break at the warchief's death (rules 34, 0.34.0, snapshot format 26)

**Realms frayed far too often, and orc realms frayed and were swallowed back in a loop.** Every realm past what it
could hold rolled each year to lose its farthest duchy at once, with no war, no demand and no answer from the crown,
and orc realms at three times the odds with any duke able to lead the break; and `strong_eat_weak` absorbed any orc
realm of one to three towns beside a horde three times its size at 15% a year. On twelve seeds with nudges 1 and 2,
orc realms frayed 1.79 times per realm-century, one realm frayed 42 times, 13% of a realm's frays came within a year
of the last, and a fifth of the warbands beaten into a horde were its own breakaways of a few years before.

**Now overstretch shows first as autonomy in the far duchies** (`Duchy::autonomy`): it grows each year a realm stands
past its cap, the far duchies fastest and those of the ruler's house at half the pace, and ebbs within it. The crown
loses up to half of an autonomous duchy's taxes and levies, and its duke thinks the less of the crown. Past 40 the
duchy is restless, and the crown answers one restless duchy in five years as its house's mind leans: a charter of
rights (for a crown with written law; its duke keeps his autonomy, at 50 or more, and seeks no independence while the
charter holds), loyal kin seated in it (the duke bought out), gold and men spent to hold it, letting it go in peace (a
peaceful house, a realm twice past its cap), or nothing.

**A duchy goes its own way only by an independence faction or a horde's breaking.** A restless duke joins an
independence faction even on the crown's own land; restless dukes outside it stand aside. A demand for independence
is pressed only at a moment of weakness (`State::weakness`: a reign in its first five years, a regency, legitimacy
under 35, a war lost in the last five years, a famine, or a warband whose warchief is not strong enough for what it
holds), and not again within 20 years of a fray unless a new shock began since. Won or yielded on the crown's own
land, it is told as the realm fraying; crushed, the duchy's freedoms go with its duke's title. At a warchief's death a
horde past its cap breaks back to it, its chiefs going their own way (Fletcher 1986: a steppe empire "depended for its
existence upon his person"); a succession fought over breaks the restless dukes off any realm.

**The loop is gone.** A warband swears into a horde only when a war with it has gone 30 against it, the horde's
warchief is strong (renown 200 for each multiple of its cap) and past his first years, and the two together stay within
twice the horde's cap; a war of subjugation won between warbands ends the beaten one only under the same room, and
makes it a tributary past it. A horde already twice past its cap holds no more land: what it wins in the field it
plunders, and a duchy won in a war is paid for in gold. A breakaway gathered back by the realm it broke from is a
reunion, told as one, its duchies the crown's to grant again and free of breaking away for 25 years.

**New saved state** (snapshot layout 24): `Duchy::autonomy`, `charter`, `reunited`; `Realm::frayed`, `frays`, `defeat`,
`ended_by` (reunion, conquest, partition, union, dying out) and `losses` (the towns lost in the last 25 years, by
taker, which say at its end whether it was conquered, divided or died out). **New rows**: frays per realm-century by
people, breakaways standing after 25 years, and the shares of realm endings; the realms book tells how each realm holds
together and what became of every breakaway. `core/examples/realm_lives.rs` grows a judging world again and measures
how its realms frayed and ended, and the orcs' power year by year.

Judged on twelve seeds with nudges 1 and 2 (`research/2026-12-09-fraying-realms/`): frays per realm-century fall from
1.79 to 0.60 for orcs, 0.23 to 0.11 for humans and 0.28 to 0.12 for dwarves; realms fraying ten times or more from 6.4%
to 0.4%, the median gap between one realm's frays from 6 years to 20; warbands beaten into a horde from 41.5 to 15.5 a
world, none of them its own breakaway; realms founded fall 9%. Orc unity is at or below main's on every measure: the
largest horde 60.5 towns (71.5), 11.7% of the world's towns at its peak (14.5%), 113.5 years of life (123.5), one orc
realm over 15% of the towns 2.7 years a world (6.1). The orcs' mean share of the towns is unchanged at 32.9%, but in the
worlds where they are strongest it stands over 40% more often (62 years a world against 35). Population holds.

### Upbringing: education by station, fostering, and lifestyle paths chosen (rules 35, 0.35.0, snapshot format 27)

**Nobles were raised in intrigue, and every life took its paths in the order of a table (#75 part 10).** On the 36
worlds of rules 31, 31% of educated nobles were raised in intrigue and 12% at arms; 90% were educated in a parent's
best attribute (`educate` gave two points to each parent's best against the child's own attributes and a little
chance, and the education's bonus then made it the child's best, and their children's), so a house raised in intrigue
stayed in it, and its plotters sat at the cap of the murder roll. `lifestyle_year` sorted the paths of a focus by perks
taken with a stable sort: with none taken every path tied, so everyone took the table's first path, then its second.
Each perk took 120 points more than the last, so the third path began after 60 to 120 years and finished after 135 to
270: Majesty, Authority, Commerce, Fear and Medicine went unfinished in 19 to 28 of the 36 worlds. Of the fifteen
paths' effects, Rust read three (diplomacy, intrigue, prowess); the port had dropped five the Python twin read
(authority, fear, vassals, domain, tax) and seven were never read.

**Now** (`court.rs`; `research/2026-12-09-upbringing/`):
- **Education by station, family and need** (`education_weights`, `station`). A child's station when they come of age
  (the heir, with no elder brother or sister of their people alive; a younger son; a daughter; one of no house) sets
  the starting weights from their people's custom (`UPBRINGING`: a human heir to arms and rule, a younger son to arms
  or the church and the law, a daughter to household, estate, letters and piety). Their nature (`NATURE`), gifts,
  each parent's best attribute (half again: one weight among several), a parent's work and office (`PARENT_WORK`), a
  merchant house, the household that fostered them, a court tutor and the realm's need (a war, a debt) move them, and
  one draw chooses (until rules 32 one draw for each of the five attributes).
- **Fostering** (`foster`, `foster_homes`, `Character::fostered`). At seven for humans, and the same share of childhood
  for the others, a noble child may be sent to their liege's household, a kinsman's or an ally's or a friend's (a
  greater household likelier): half of human children go where a household will take them (`FOSTERING`). They learn
  there as well as from their parents, their education leans to the household's, the parents and its head remember it,
  and the child and the whole house hold each other dear for life (+15 both ways in `opinion`, `FOSTER_BOND`). The
  forgetting keeps the foster parents of the living, since the bond reads their house.
- **Paths chosen** (`path_weights`, `next_path`). At the first perk and after each path is finished, the next path of
  the focus is drawn by fit and need: Majesty for a ruler of low legitimacy, Commerce for a merchant or a lord of
  market towns, Medicine for the compassionate or in a plague year, Chivalry for the brave, Family for many children
  to marry, Fear for a cruel ruler, Schemes for an ambitious schemer, Shadows for the wary and the spymaster, and so
  on; every path keeps a weight. A played person orders it (`agency`, the order `path`, `Hand::path`). Majesty now adds
  its value to the legitimacy a ruler drifts toward (`govern_year`) and Shadows two points a perk to the guard against
  plots (`plots`); the other unread effects are left for their own change.
- **The pace** (`perk_points`). 175 points a perk in the first path and a quarter more for each path finished: about
  20 years of titled life for the first path, 47 for the second, 58 to begin the third and 79 for all nine. The
  long-lived gain points at the pace they grow up (`ADULT[0] / ADULT[p]`), so all nine take a dwarf about 150 years and
  an elf about 250.
- **The calibration book** prints seven new rows (human nobles raised in intrigue; heirs at arms or to rule; younger
  sons at arms and to learning; daughters to household and estate; nobles raised in another house; lifestyle paths no
  one has finished) and two tables (education by station, with the fostered share; the people who finished each path).
  `worlds_stay_inside_the_calibration_bands` holds every world of 300 years to finishing all fifteen paths and the
  twelve worlds' pooled shares to their bands.

New draws: one for the education (five before), one for fostering and one for its household where a household would
take a child, and one for each new path. New saved fields: `Character::fostered` and `Hand::path`
(`SNAPSHOT_FORMAT` 24). The fostered field is one byte a person on disk for those raised at home, and it is read by
the education, the youth year, `opinion` both ways and the forgetting, shown on the character sheet and in the
details, and held by the calibration book.

**What moved, against rules 31.** The 36 worlds (twelve seeds at 480 x 270 for 300 years, plain / nudge 1 / nudge 2),
medians unless said.

| Measure | Rules 31 | Rules 32 |
|---|---|---|
| Human nobles raised in intrigue, % | 31.9 | 4.1 |
| Human heirs at arms or to rule; younger sons at arms; daughters to household and estate, % | 18.7; 9.3; 56.6 | 67.8; 52.3; 92.7 |
| Nobles educated in a parent's best attribute, % (pooled) | 90.2 | 37.5 |
| Human nobles born in the world raised in another house, % | - | 44.5 |
| Titled nobles with three perks; a second path begun; a third begun, % (pooled) | 32; 11.7; 1.5 | 46; 28.6; 3.7 |
| Paths no one finished, a world | 3.5 | 0 |
| All nine perks in 36 worlds: humans, elves, dwarves, orcs | 0, 47, 29, 0 | 55, 10, 248, 39 |
| Human rulers murdered, per 100 years of finished reigns | 1.41 | 1.17 |
| Finished human reigns ending in murder, % | 21.9 | 21.0 |

`ageforge stats --spread` moves 19 measures of about a hundred (chance alone about ten). The new lines told (lives,
culture, heart, minor, chronicle entries) rise; human rulers' murders (paired mean 0.925, 95% 0.86 to 1.00) and the
realms founded (0.963) fall; the named people alive at year 300 rise by a seventh (1.14, 1.05 to 1.23), with the
largest town, town wealth and wars declared a little up. Over the 36 worlds, 15% fewer nobles were executed (3,682 to
3,113: fewer plotters to uncover, with intrigue a rare education and half the nobility raised in their liege's or a
kinsman's house) and 18% fewer died of blood curses (8,795 to 7,199, from 195 and 211 curses: a measure that swings
widely between worlds); 23% more nobles are alive at year 300 (20,165 to 24,870). The snapshot is 3.4% larger (geometric
mean), with more people in it. Every demographic band holds.

Tests (`tests/upbringing.rs`): heirs, younger sons and daughters are raised for their station and intrigue is rare;
the younger child becomes the heir when the elder dies; nature, family and need move the weights (a deceitful
spymaster's child, a brave or zealous one, a merchant's, a fostered one, a realm at war); noble children are fostered
in other noble houses of their people and bound to them both ways; a liege is among the households that would take a
vassal's child; the first paths spread over all three; need and nature choose the path (Majesty, Chivalry, Commerce,
Fear, Schemes, Medicine, Faith); a played person's order is followed, refused for a finished path or a child, and kept
in the snapshot; the pace's arithmetic; Majesty moves legitimacy by a tenth of its value a year.

### The courts' marriage market (rules 36, 0.36.0, snapshot format 28)

**Most court marriages were to spouses made up for the match (#75 part 2).** Over 300 years a world's courts married
off their kin about 1,360 times, and about 69% of the time to a person made from nothing by `make_character`, given a
house of their own and wed the same year: 85% of all houses were founded so, by people with no parents, no siblings and
no life before the wedding. Only 22 marriages a world crossed a border: a seeker looked abroad on a draw of 15%, at one
court drawn at random, which usually had no one free. Yet at each spouse made up, a median of 28 nobles free to wed
lived in realms at peace with the seeker's. And the old rule barred a match with anyone of one's own house, however
distant: partitions put one house on many thrones, and 96% of the nobles a wider pool found near a seeker were of it.

**Now** (`dynasty.rs`; `research/2026-12-09-marriage-market/`):
- **One wide pool, searched in rings** (`marriage_market`, `match_ring`). The year's market lists the nobles free to wed
  by realm and sex, and which realms' lands touch, once a year (one pass over the living and one over the map's
  owners), so a pool is gathered realm by realm and never from every adult. A seeker looks in their own realm's houses;
  then in those of the realms it can marry into, allied, bordering or of its faith; then in any other realm at peace
  with it and not hostile (relation above -30, the old floor). Only their own people (a marriage between peoples is the
  heart's, #77), and only a match of an age with them: a husband up to 15 years older, a wife up to 5, scaled by each
  people's fertile years (`MATCH_HUSBAND_OLDER`, `MATCH_WIFE_OLDER`; the English kings' marriages ran so).
- **Scored as before, with the alliance beside it** (`find_match`, `alliance_worth`): the house mind's weights, and for
  a match into another realm's court the worth of the alliance, 100 (in renown) for a neighbour as mighty, twice the
  other's share of the two realms' might, half for a realm afar (`ALLIANCE_WORTH`). Such a match is an "**Alliance.**",
  told and warming the realms by 25, as before.
- **Blood, not house, bars a match** (`blood_kin`): in each ring a match outside the fourth degree comes first (no
  common forebear within four generations, the Fourth Lateran Council's rule, `KIN_DEGREES`), then the ring's kin of
  the third and fourth degrees by dispensation (`KIN_DISPENSED`), never first cousins. Searching every ring outside
  the degrees before any dispensation was tried: more courts wed abroad, took the matches realms with none at home
  needed, and more spouses were made up (9.3% of human court spouses against 7.5% searched ring by ring, in a trial).
- **The last resort has kin** (`lesser_match`): only when no ring has a match does a court wed a child of its realm's
  settled townsfolk. In the seat and then the most peopled towns, the couple of most standing (gold) among the
  townsfolk not yet met who could have had a child of the age sought are met (`folk::meet_folk`, their own dice), wed to
  each other and given the child: grown (a spouse made up used to be as young as eight beside a young orc), living in
  their town, of an origin from the father's trade (`folk::trade_origin`), founding a house as made-up spouses did. The
  chronicle tells it ("With no match of rank to be had, ... weds ..., daughter of ... the innkeeper of ...", or beside a
  remarriage, whose child they are). A realm with no such couple does without that year. A court that waited for a
  match of rank until its seeker was 25 was tried: marriages fell by two fifths and births with them, and as many
  spouses were made up in the end.
- **Counted:** `State::court_weddings` (snapshot format 24) counts each people's court marriages by kind (at home, an
  alliance, another house abroad, a townsfolk child, no one found; and those by dispensation). `metrics.json` gives
  court marriages, marriages between realms, alliances, spouses made up, seekers unwed and marriages by dispensation;
  the calibration book has rows for the human courts' marriages with another realm (band 30-70%) and spouses made up
  (0-5%), and a parameter line.

New draws: the 15% draw to look abroad and the realm drawn are gone; there is a draw of luck, and a widow's draw, for
each match weighed in each ring tried; the last resort keeps the made-up spouse's draw of their birth and adds the
parents' love for the child (`heart_on_birth`).

**What moved, against rules 31.** The 36 worlds (twelve seeds at 480 x 270 for 300 years, plain / nudge 1 / nudge 2),
medians; the courts' kinds are new counts:

| Measure | Rules 31 | Rules 32 |
|---|---|---|
| Court marriages, a world | 1,360.5 / 1,363 / 1,430.5 | 1,317 / 1,326 / 1,332 |
| With a house of another realm | 22 / 22.5 / 24.5 | 704 / 678 / 775.5 |
| Of them alliances (into the royal family) | the same | 125.5 / 120.5 / 129.5 |
| Spouses made up | 939.5 / 933 / 994.5 | 185 / 210.5 / 213 |
| Human court marriages with another realm, % (band 30-70) | | 56.7 / 56.0 / 57.7 |
| Human court spouses made up, % (band 0-5) | | 8.9 / 9.8 / 9.1 |
| Kin wed by dispensation | | 497.5 / 437 / 436.5 |
| Houses at year 300 | 1,097 / 1,083 / 1,149 | 401 / 405.5 / 416 |
| Children per married woman (band 4.5-7) | 4.93 / 5.14 / 5.32 | 6.66 / 6.71 / 6.32 |
| Remarriages, % (20-35) | 23.7 / 24.5 / 24.7 | 21.6 / 22.3 / 23.3 |
| Age at death from 20 (44-52) | 48.6 / 49.1 / 48.1 | 47.6 / 47.7 / 47.4 |
| Deaths before 15, % (38-55) | 47.5 / 48.0 / 48.3 | 49.2 / 48.4 / 49.1 |
| People alive at 300 | 1,016 / 1,026 / 1,096 | 1,100 / 1,146 / 1,126 |

The made-up spouses missed their band: at the last resort most seekers have no noble of their people and of an age in
any realm at peace with theirs, because the world's nobility is its courts and a few houses beside them, with no lesser
nobility to marry into (#74 steps 1 and 2 would add it). Elves (about half townsfolk children) and dwarves (about two
fifths) show it most; orcs an eighth. Every made-up spouse now has two parents, met townsfolk wed to each other, who may
have more children: the spouse's brothers and sisters, commoners of the town.

Children per married woman rose within the band, pooled over the plain worlds as the test pools them from 5.02 to
6.69: under rules 31, mothers wed to a made-up husband (within five years of their age) had their first child at 22 to
24 and six to seven children, and those wed to the realm's nobles, sought at any age, at 26 to 30 and four and a half
to six; now every match is of an age. More children in a life mean more deaths in childbed: the age at death past
twenty fell a year. `ageforge stats --spread` also moves houses (0.37 times), works (1.24: the gifted are born more often
to the gifted), heroes alive (1.06: more princes errant), houses with minds (1.09), people alive (1.09), realms founded
(0.93), realm gold (1.71, a wide interval) and the chronicle (heart 1.20 and politics 1.07: the new lines).

`dynasty.rs`'s tests hold each step: the rings hold only free nobles of the right realms, people and ages, and an
alliance's worth only for a court; an alliance decides between matches alike; fourth cousins of one house wed, third
cousins only by dispensation and first cousins never; with no match of rank a court weds a townsfolk child with two
parents, met and wed, who could have had them, and a realm with no town does without; and over a grown world the counts
agree with the chronicle and the metrics.

Tests mended for the new history: `tests/world.rs` (fingerprint), `tests/snapshot.rs` (layout) and `game/tests/cli.rs`
(the books on record) store their new values. Two tests that lean on one world fail, each on a fault of its own
system that the new history shows, and are left for that system: `tests/talk.rs`'s
`the_same_speaker_does_not_say_a_line_twice` (seed 68's first resident is now Rosa of Harford, a commoner of no house
or trade, whose "more" lines on the weather run dry: a line said twice in 95, and searching 1,024 draws at the repeat
found no line unheard) and `tests/trade.rs`'s `a_shut_road_raises_the_price_beyond_it` (seed 1:
with the greatest salt seller shut, salt is 14% cheaper in the rest of the world, a price that falls as want goes
unmet).

### Lordships that pass to heirs, and granted titles that found houses (rules 37, 0.37.0, snapshot format 29)

**The bottom rung of the ladder was never family land (#74 steps 1 and 2).** `lords_year` dropped a lordship when its
lord died, and only the council was ever granted one: on the twelve plain worlds of rules 31 the crowns made a median of
1,661 grants a world in 300 years, yet only 16.7% of the towns that are not a realm's seat had a lord at year 300, and
59% of those lords were of no house. A lord of no house founded none, so land never made a family, and the houses that
came to thrones after year 0 were consorts made up for marriages at court (14.8% of the years on thrones, 75 of 353
thrones at year 300) and houses made at a crowning for a ruler who had none (10.6%, 62 thrones), not houses that rose.

**Now** (`governance.rs`; `research/2026-12-09-lordships-and-houses/`):
- A dead lord's lordship passes to their heir (`heir_of`), failing them down the eldest line of their descendants and
  then to their brothers' and sisters' lines (`lord_heir`): someone of their people alive in the town's realm, holding
  fewer than three lordships (`LORDSHIPS_MOST`, the old cap), and never its ruler. With no one it falls to the crown, and
  the chronicle says so. A lord gone to another realm loses theirs, as before; a lord who takes a throne gives their land
  to the crown (`crown`), so a ruler is never judged as a lord of their own realm; a fallen town is no one's lordship.
- Treason: a plotter put to death, a victim of the purges and an executed faction leader forfeit their lands to the
  crown (`forfeit`), told, and their heir has none of them. (The leader's cause now reads "for leading an independence
  faction", where it read "a independence".)
- A ruler of arbitrary temper (cruel, greedy, paranoid or arbitrary, and neither just nor honest) takes a lordship
  without cause from the lord of another house they hate most, at rivalry or worse, on 10% a year (`revoke_year`): an act
  against the great (`ACT_REVOCATION`, weighed by temper), and the lord and their kin remember "took my family's land"
  (-50), as a family's throne taken is remembered.
- The crown gives one vacant lordship a year on 30% odds, as before, to the most renowned of the council and of the
  realm's heroes of renown 200 (`KNIGHT_RENOWN`, the duchy rule's), a hero "knighted for their deeds" and granted it "for
  service against" the greatest beast they slew (`knighted_for`). A crown in need (owing more than its lenders will
  carry) or with a greedy ruler sells it instead to the realm's richest merchant, at twenty years of what it takes from
  the town (`YEARS_PURCHASE`, the late medieval English price of land): gold to the crown's purse, booked as "lordships
  sold".
- Anyone of no house who comes to hold a lordship or a duchy founds a house named for its seat (`landed_house`), with
  the title's prestige (`LORDSHIP_PRESTIGE` 10, `DUCHY_PRESTIGE` 25), and their family of no house (a spouse, the
  children and theirs) takes its name; a house gains the prestige with each title granted or bought. A merchant house
  that gains land keeps its name and its past and is told as landed. Every lord is of a house now, so their children are
  born noble and stand in the marriage market and the pools that take houses.

New saved state (snapshot format 24): `House::landed`, the year a house first held land (shown in `dynasties.md`, read
when a merchant house is told as landed, measured by a world band), and `State::lordship_routes`, the lordships that
changed hands by each way. New draws: the revocation's roll, for a ruler of that temper who hates a lord; the grants'
draws now run over the heroes too; and `new_house`'s calling for a founder with no legacy. `memory.rs` no longer frees
the name of a forgotten house while a town still bears it, now that houses are named for towns. A new invariant: a
standing town's lord holds it among their lordships, and a living lord's lordships name them their lord.

**The reader #74 asked for.** `State::house_began` reads how each house began from its record (year 0, a branch, a
consort with no parents, made at a crowning, a merchant house, or founded on land by a knighted hero, a merchant who
bought, or anyone else granted or heir to a title), `house_table` sums their houses, rulers, years on thrones (all and the
last hundred) and thrones held. `metrics.json` keeps them by kind (`houses_*`, `thrones_*`, `throne_years_pct_*`), with
the houses founded by heroes and merchants and how many came to rule, the chronicle's "new dynasty" and "nobody raised
up", the lordships held and their lords of a house, and each way a lordship changed hands; `calibration.md` prints them
under "Houses, thrones and land", and a world band, houses of land that died out within a century of first holding it,
30-60% (Perroy's Forez, McFarlane's English nobility).

**What moved.** The 36 worlds (twelve seeds at 480 x 270 for 300 years, plain / nudge 1 / nudge 2) against rules 31;
the base read with the same reader from its snapshots. Sums over the twelve plain worlds:

| How the house began | Houses | Ever ruled | Years on thrones | Last 100 years | Thrones at 300 |
|---|---|---|---|---|---|
| Founding houses (year 0) | 768 / 768 | 476 / 460 | 70.1% / 67.2% | 60.3% / 57.8% | 195 / 197 |
| Branches | 651 / 482 | 155 / 109 | 4.3% / 2.8% | 4.2% / 3.4% | 20 / 16 |
| Consorts made up | 10,955 / 9,584 | 655 / 451 | 14.8% / 9.7% | 19.4% / 10.8% | 75 / 35 |
| Made at a crowning | 405 / 176 | 405 / 176 | 10.6% / 3.7% | 15.8% / 6.1% | 62 / 21 |
| Merchant houses (risen on a market) | 38 / 19 | 3 / 0 | 0.1% / 0.0% | 0.3% / 0.0% | 1 / 0 |
| On land, a hero knighted | - / 200 | - / 6 | - / 0.2% | - / 0.2% | - / 1 |
| On land, a merchant who bought | - / 513 | - / 66 | - / 0.9% | - / 1.2% | - / 4 |
| On land, granted or inherited | - / 5,410 | - / 606 | - / 15.5% | - / 20.4% | - / 88 |

Rules 31 / rules 32. Nobodies raised up out of the ruin of a realm fell from 302 to 173 (median 23.5 to 13.5 a world);
crownings told as a new dynasty rose from 1,751 to 2,036; merchant houses that came to rule from 3 to 66, hero houses
from 8 to 6 (heroes stay out of the succession pools until #74 step 4). Lordships held at year 300 rose from 16.7% to
23.7% of the towns that are not seats (medians), every lord now of a house; a world's lordships changed hands a median of
1,432 times by grant, 81 to knighted heroes, 145 by purchase, 690 by inheritance, 1,052 to the crown, 29 by forfeit and 3
without cause. The nudged worlds read alike (n1 / n2: houses of land hold 72 / 71 thrones, bought houses 9 / 6,
nobodies 124 / 161).

`ageforge stats --spread` moves 20 measures of about a hundred (chance alone moves about ten). With paired intervals
clear of no change: houses up 29% (the houses of land), politics events up 23% and minor events up 6% (the new lines),
crowns' gold up 73% (the purchases: with sales turned off it is 20% below the base and population still up, so the
gold is the merchants' hoards moved to the crowns and the people are not), people born down 8% (fewer consorts and
nobodies made up), realms founded down 7%, dungeon delves up 18%, and elven regicide up into its scaled band. Population
is up 6.5% (interval 1.00 to 1.13) and growth 5% (0.44, inside 0.3-0.7); every calibration band's median stands inside
its band, and the counts of worlds outside are about the base's. The snapshot is 2% smaller, and `ageforge verify` replays
a 300-year world of the final build to the byte.

**A finding for the marriage units (#75 part 2, #74 step 5).** The new band reads 89% (88-91 in every plain world)
against 30-60: houses of land die out within a century because most of the people the crown rewards never marry. Of
711 lordships that fell to the crown at a death on seed 1 before the heir's line walk, 554 were held by lords with no
child and no spouse (358 with no parents either: specialists made at need who sit on the council), median age 52; the
line walk to grandchildren and collaterals brought inheritances from 559 to 780 there. The rest waits for a marriage
market that reaches the landed: lords now enter the love circle by their house, but most come to land past the age.

Tests (`governance.rs`): a dead lord's land goes to their heir and into the heir's titles; the heir is found down the
line (a dead son's daughter), across it (a brother), past the cap, and never the ruler; with no heir the land falls to
the crown and is told; a traitor's lands are forfeit and the heir has none; a crowned lord's land goes to the crown; a
cruel ruler who hates a lord takes their land at twice the act's weight, and the lord and their children remember it,
while a just ruler never does; a renowned hero is knighted, granted, and founds a house named for the town with its
prestige and origin; a crown in debt sells to the richest merchant (the price to the purse and the books, the merchant
house keeping its name and told as landed) while a solvent crown grants to its council instead; a granted lordship and a
granted duchy found houses, the grantee's child takes the name, a second house for one seat is named for its founder, and
a house gains a title's prestige; a grown world keeps the cap, a house for every lord, the two-way invariant and a reader
that counts every house and throne.

Tests mended for the new history, none by moving a seed:
- `tests/hands.rs`: the work a played writer was ordered to write is found by its kind (seed 8's writer also made a lay
  for a passing).
- `tests/lots.rs`: the second embargo is laid between two realms that still stand (seed 7's Chiefdom of Kardun falls in
  the five years).
- `tests/plague.rs`: the search for ships between two lands at year 250 reads seeds 1 to 24 (none of 1 to 12 sails then;
  15 and 17 do, as 2, 5 and 7 did under rules 31).
- `tests/world.rs`: every people's ambition mind is asked to have chosen in 120 years, not 80 (seed 7's elves first
  choose between 100 and 110; at 80 years the elves had chosen none in two of seeds 1-9 under rules 31 and five now).
- `tests/talk.rs`: the two counts of troubles and lines run in seed 57's first year from 150 on with no town starving and
  200 grown people (its year 150 is now a great famine, 34 of 53 towns, with half the notables of rules 31; year 280).
- `tests/trade.rs`: beyond a shut salt seller the rise may show in towns a fifth dearer or in the price the people pay (seed
  6's seller carries 31% of the salt: two towns of 54 pay a fifth more and the people's price rises 18%).
- `game/tests/titles.rs` read the summary's realm with its rank in brackets ("the Lynhaven Tribe (tribe)"), which no
  world of the four had shown at year 300 until a tribe stood there.

### Disease has a nature (rules 38, 0.38.0, snapshot format 30)

**A return of the plague was a drawn number, and every sickness was the same** (#75 part 6, #76 phase 7). Under rules
33 a great pestilence's return drew its toll inside its historical band (`RETURN_DEATHS`, divided by the half of a town
it reached), from any town in the world; immunity was one share for every sickness, faded 4% a year; and a named person
died of a sickness only where it killed fifty and a draw of three in ten allowed, at the same chance at every age. Over
the 36 worlds of rules 33, the first return's named dead were 18% children against 17% at the first coming, and a great
pestilence killing two fifths of a realm's people left its labourers' wage flat (-1% a head), its upper class's income a
head 41% higher and its land 41% dearer a head. Research note: `research/2026-12-09-disease/README.md`.

**Now each sickness has a nature** (`disease.rs`; `populace.rs`'s plague moved there).
- **Kinds** (`KINDS`; `Epidemic.kind` by name): the plague (along trade with the rats, all ages, 40-60% of the sick dying,
  its survivors immune), the flux (children twice as likely to die, the well-fed least; in hungry towns and in the camps
  of besieging hosts, `CAMP_FLUX`, which lose its dead and half its sick), the pox (a third again for children, its
  survivors immune for life) and the sweating sickness (grown men and the well-off, burning out in its one summer). Each
  goes by roads and sea legs as readily as its nature says, and at its own pace: the plague three towns a year (Sicily in
  October 1347, England by June 1348, Scandinavia by 1350), so a great pestilence's first coming lasts about five years.
- **Immunity in each town** (`Town.immune` for the plague, `Town.pox_immune`, and `Town.struck`, the year each last
  passed): the share of the living who survived it, fading only as they die and children are born (the people's birth
  rate times `LIVE`, 2.8% a year for humans). `open_to` splits a town's open people into children and grown by who was
  born since it last came. A return is the same sickness (its first coming's fatality and strength), breaks out among
  the towns its last wave struck, and falls on those born since; the named take their chance by the same reckoning,
  their age, sex and station. In a town the pestilence had never reached a return is its first coming
  (`Epidemic.fresh`), and the bands measure the returns among those who had known it.
- **Responses.** The well-off flee where a sickness kills 2% of the open (`FLEE_AT`): most of them are spared, the town
  loses a quarter of a year's income and the sickness goes the more readily to its near towns. A town that knows the
  plague and keeps a council may keep quarantine (`Town.quarantine`, `QUARANTINE_LEARN`): half the sickness that would
  pass into it is held off (`Epidemic.held`) and its pest house keeps a fifth of its own open from sickening. Masters of
  restoration heal their own town first. A town that loses a twentieth may blame a faith not its own or its crown's
  (`blame`, through `society.rs`'s new `persecute`), killing or driving out half its followers there (`Epidemic.blamed`);
  `Realm.persecuting`, set once and never read before, now stands while a ruler persecutes and makes blame readier.
- **The record.** `Epidemic.young`, `men` and `rich`: its dead children, grown men and well-off. The chronicle tells a
  return that took mostly the children born since it last came.
- **The aftermath** (`economy.rs` `labour_year`): a town's houses empty beyond the tenth that stand empty in an ordinary
  year are hands wanting (`want_of_hands`); its rent falls by that share and less of the land's other wealth is taken.
  A crown of lords that a pestilence struck in the last three years, whose towns want 15% of their hands, may bind its
  labourers to the old wages (`Realm.labour_law`, `State.labour_laws`; the Ordinance of 1349): it holds back half the
  fall in rent, sours the hands (`moods_year`) and is a rising's cause ("the labour laws"), and lapses when the hands
  wanted fall under 5%.
- **Books.** The history's epidemics say each one's kind, its dead by age, sex and station, the faiths blamed and the
  quarantines that held it off; `calibration.md` has the returns among those who had known it, the children among a
  return's dead (band 50 to 90%: Siena's 9% in 1348 and 88.5% in 1383), small epidemics by kind, towns blaming a faith,
  quarantine, and labour laws. The later returns' band is 5 to 20% (it was 5 to 10 with no source; Gottfried gives
  1471 10-15% and 1479-80 up to 20%). `metrics.json` has `epidemics_flux`, `epidemics_pox`, `epidemics_sweat`,
  `plague_immune`, `pox_immune`, `towns_quarantined`, `quarantine_held`, `towns_blamed`, `labour_laws`,
  `labour_laws_standing`, `hands_wanting` and the band `return_children_pct`.

**What moved, against rules 33.** The same 36 worlds at year 300 (12 seeds, nudges 0 to 2). Thirteen of them drew a
great pestilence under rules 34 (nineteen under rules 33; it is a draw of 0.4% a year from year 150).

| Measure | Rules 33 | Rules 34 |
|---|---|---|
| Great pestilence, % of the people reached (band 35 to 55) | median 44.9; 19 of 19 inside | 44.7; 13 of 13 inside |
| Its first return (band 10 to 20) | 15.8; 9 of 16 inside | 14.0; 10 of 12 inside |
| Its second return (band 10 to 15) | 10.4; 4 of 14 inside | 9.9; 5 of 12 inside |
| Its later returns (band 5 to 20; was 5 to 10) | 7.0 | 15.0; 7 of 9 inside |
| Children among a return's dead (band 50 to 90) | - | 83.4; 10 of 12 inside |
| Named dead under 15: first coming / first return / later returns | 17% / 18% / 24% | 16% / 50% / 53% |
| Years a great pestilence's first coming lasts | 10 to 24 | 4 (median) |
| Deaths before 15 / infant deaths / age at death from 20 | 48.7 / 27.4 / 48.6 | 48.6 / 27.4 / 48.4 (all 36 inside) |
| Growth, % a year (band 0.3 to 0.7) | 0.48; 36 inside | 0.49; 35 inside (one at 0.29) |
| Epidemics a world | 7 to 12 | about 55 (the flux 47, the pox 2.6, the sweat 0.6 on average) |
| Towns keeping quarantine, passages held off, towns that blamed a faith, labour laws (means) | - | 12, 31, 18, 2.4 |

A controlled pestilence (each of seeds 1 to 6 grown to year 150, copied, a great pestilence set loose at its greatest
human town in one copy, both grown 30 years; the towns it reached, medians): rules 33: labourers' wage -1.2% in years
3 to 8 after and +2.3% in years 10 to 20, upper class's income a head +41% and +40%, land a head +41% and +9%; rules 34:
wage +3.6% and +6.2%, upper class +12% and +16%, land -13% and -9.5%.

`ageforge stats --spread` flags 9 measures of 146 (by chance alone about fifteen): epidemics up (5.9, nearly all the
flux in camps); bankruptcies, the trade's share of income and the nature and people events a little up; heroes alive,
elven rulers murdered and the dragons' adults and elders slain down. People at year 300 (0.99, 0.93 to 1.06) and growth
(0.98) do not move here. In an earlier judging of this change, before the stores' fix below, twenty-two worlds drew a
great pestilence: people at year 300 fell (0.91, 0.85 to 0.97) and growth (0.92), with three worlds under the growth
band, the price of returns that take what immunity leaves them; risings fell (0.76) and the largest host (0.74).

**The stores' order (a fault found here).** Merchants sold their grain into their own town before the market met
(`stores_sell`, rules 24), and a town that then sold its grain could starve with their stock in hand: seed 7 at 120 x 68
under rules 34, year 242, Lorlind (37 people) ate short with 1.78 loads in its merchants' store, and `tests/stores.rs`
caught it. The merchants now sell back into their town what the market has left it lacking, just before it eats
(`economy.rs` `town_year`, booked as sold).

**What is left.** The lords' income a head still rises after a pestilence (+12 to +28%): their shares of trade, craft,
mines and the arcane are fixed slices of a pie that fewer heads now share, and most human realms at year 150 are tribes
or clans with little rent to fall. A labour market whose class shares answer to scarcity would be a change of its own.
Where many worlds draw a great pestilence, growth can fall under its band (three of 36 in the earlier judging): the
returns take what immunity leaves them, and the record's own England stood near half its 1348 people for a century
after.

`core/tests/disease.rs`: a town is open to a sickness by who was born since it came; a return falls on the young, kills
fewer of those it reaches than its first coming did, breaks out among the towns it last struck, and the well-off are
fewer of the dead than of the people; quarantine everywhere holds a sickness to fewer towns and counts what it held off;
wages rise and land falls after a great pestilence against the same world without it; a labour law pays less and sours
the hands where hands are wanting; a town struck hard blames a faith not its own; each kind takes whom its nature says
(the sweat in one summer, the plague and the pox leaving the immune). `core/tests/plague.rs`'s outbreak is the flux now
(a town a year, no immunity). Tests mended for the new history: `fates.rs`'s spymaster test counts a line naming one
person twice as a fault only where no namesake was alive that year (seed 3 now has two orc rogues named Garza at one
court in year 167); `herds.rs` reads cloth's reach against grain's over six years (seed 4's year 101 sent grain four
links, cloth three); `talk.rs` records a question it sets by hand as asked, as the speaker's own asking does (the speaker
asked it again); `trade.rs` looks for a great salt seller among the first twenty-four worlds (one of sixteen had one). `SNAPSHOT_FORMAT` is 26 (`Town.pox_immune`, `struck`, `quarantine`; `Epidemic.kind`,
`young`, `men`, `rich`, `blamed`, `held`, `fresh`; `Realm.labour_law`; `State.labour_laws`); the golden world and the
books are stored under rules 34.

### Risings led by their own, heard before they rise, and turned on the right foe (rules 39, 0.39.0, snapshot format 31)

**Risings ran high, and their leaders came from nowhere.** On twelve seeds with nudges 1 and 2 (rules 34), risings ran
at a median of 8.2 a century against the record's two to five (28 of 36 worlds over five, one at 29), and every one of
the 1,004 leaders the worlds raised was made on the spot with no parents. Regrown year by year with each rising's
mood terms logged, the worlds showed why: the tax was never above 0.25 at a rising; three in ten came in a town an enemy
held, which then marched on its own crown; 59% in towns of another people, 89% while their realm was at war; and the
grievance never moved, so a town that rose stayed under the rising line for ten years. Every one of the 153 risings
that won was afterwards treated as crushed (`rebels_win` left its host undone): 129 of their leaders were hanged, a
commune's new consul among them, and the crown that had yielded was made a tyrant for putting it down. And a crushed
town's thirty years were lifted the moment its host broke (the towns that joined it kept theirs): 46 towns rose again
within five years.

**Now a rising's leader is one of its town's own** (`populace::rising_leader`): a named commoner of the town with kin
and a grievance (kin hanged or executed by the crown, or fallen in its wars), or a settled townsperson not yet met with
a household among the town's other townsfolk, drawn by what moves them (`GRIEVANCES`: a soldier home from the wars
while war is near, a working townsperson in debt, the innkeeper, smith or miller who speaks for the town, a hedge
priest). A townsperson drawn is met with that household (`folk::meet_household`): a spouse near their age, a grown
child, or else a parent, from the town's townsfolk, wed and joined as kin with the love of kin from their own dice. The
kin hear of the rising, and remember its end as the kin of the murdered remember a murder: a leader hanged leaves kin
who remember who hanged them ("hanged my kin", then the hanging's grief and vendetta), a rising crushed is held
against the crown that crushed it. A town with no one to lead it rises with no one at its head.

**And the drivers are answered by what was missing.** A rising that wins is done: no hanging, no tyranny. A crushed
town keeps its thirty years, as its neighbours did. Short of rising the commons petition their crown (`petition`, a
town under -5 at most once in five years), heard by its ruler's temper, its house's leaning on relief, its treasury
and a good lord's word, never by a tyrant: relief eases the town's taxes to 0.6 for five years (its people keep more,
the crown takes less, and its mood takes the relief a realm's easing gives), and a town of another people asks
instead that its customs and faith be confirmed, which a crown that tolerates other faiths may grant (its faith no
grievance and its strangers' rule half one while it stays with that crown; a new crown is bound by neither). A town an
enemy holds rises against the enemy (`rise_against`): put down if the occupiers' host is within reach, else the
occupiers are driven out of it and of the angry towns near it they hold. Nothing turns the chance of rising down.

**New saved state** (snapshot layout 27): `Town::petitioned`, `eased`, `customs`; `State::rising_leaders` (each
rising's leader, grievance and end) and `petitions`. **New rows**: risings per century as a band (2 to 5); risings by
cause, their leaders by grievance and with kin, how they ended, and the petitions, in the calibration book's events;
the same in `metrics.json`. The realms book names each rising's leader and end.

Judged on twelve seeds with nudges 1 and 2 (`research/2026-12-09-risings/`): risings fall from 1,148 to 709 (paired
0.66, 0.56 to 0.77), a median of 5.7 a century where it was 8.2 and at most 17.3 where it was 29.0; 15 worlds of 36
inside two to five (8), 25 at 7.5 or under (16). All 709 are led by one of their town's own with kin (707 met as
townsfolk with their households, 2 named townspeople), by what moved them debt 40%, standing in the town 28%, hedge
priests 23%, soldiers home from the wars 8%. 37% are against occupiers; none is won and then crushed (153 were); no
town rises again within thirty years (172 did); and a town that rose is back to -8 ten years on where it stayed at
-16. Petitions: 5,620 heard with relief, 2,274 customs confirmed, 37,835 refused. Every other band holds within main's
drift; `stats --spread` flags 22 measures of about 200, among them the petitions in the chronicle and, a knock-on, wars
declared up 12% (1.04 to 1.22): grown with each change switched off in turn, wars follow risings inversely (a crown
that raises fewer hosts against its own people keeps its gold and men for its neighbours). What still drives the high
worlds is war and conquest: 93% of risings come while their realm is at war and 42% in towns of another people.
`tests/risings.rs` holds the rules: a rising is led by one of its own who comes with kin and names no one made for it;
the kin of a hanged leader remember the hanging and the town keeps its day; a rising that wins is not crushed; a town
an enemy holds rises against the enemy, driving them out or put down by their host; a crown hears petitions by its
temper and a tyrant none; a crown that tolerates no other faith confirms no other people's customs; an eased town is
relieved, and a new crown is bound by neither.

### Guilds belong to towns, and trades are entered by apprenticeship (rules 40, 0.40.0, snapshot format 32)

**Guilds were one of each kind for each people, and the specialists' year made its specialists from nothing.** A
people's smiths in every town belonged to one guild, with no masters or apprentices, no privileges and no place in
their towns; its purse took 5% of its members' gold each year and was never spent (the merchants' held 0.9 million gold
at year 300). The specialists' year filled a post with a person made out of thin air whenever no kin of the trade, or
no one whose ambition it was, took it up: on twelve seeds with nudges 1 and 2, 2,970 people a world (median) were made
so in 300 years, 88.5% of all who took up a trade and 62% of everyone made with no parents after year 0 (4,768).
Their makers had no house, so they never married: kin took up only 3% of the posts.

**Now a chapter of a trade stands in each town with hands enough of it** (`guilds.rs`, `Chapter`): the smiths (20
metalworkers, a fifth of its craftsmen), the merchants (20 of its traders, less those its seat's grain feeds about the
court) and the weavers (the 40 weavers and fullers that kept rules 30's Weavers' Guild, which is now this chapter). Its
rank and file are counted, not named; its named roll is the world's people of the trade who live there (its masters,
the most skilled its warden), its journeymen and its apprentices. It takes the children of its town at 12 to 14 (each
people's years scaled by its coming of age), a master's child first, no child of a ruling court, one place for each
named master and one more, three at most; they serve seven years, learning the trade's skills, and come out
journeymen. Masters pay a twentieth of their gold in dues and every hand a quarterage; a tenth of the purse is spent in
the town each year. A chapter that has stood ten years buys privileges of its town's lord or its crown (a crown's fee
goes to the treasury, a lord's to the lord): the searchers' mark (a smith's work is surer; a cloth's seal makes the
looms work a tenth more), the monopoly (a quarter laid on wares of its trade brought into the town, and a fiftieth on
every ware where the merchants hold it: the town's people buy and use less of them, and the fee is the guild's rent)
and a price rule (its good fetches a fifth more). A new lord or crown must be paid half to confirm them, freely in a
chartered town. Chapters strike (their good fallen to two thirds of its usual price, privileges lately taken, a
surtax; not again within ten years), halving their trade's making the next year: a harsh lord breaks the strike,
fines the purse, takes the privileges and jails the warden, any other gives way. Towns whose chapters hold two
privileges refuse a surtax now and then (their taxes go unpaid that year; a harsh crown strips their guilds), and a
town of 2,000 whose chapters hold three buys a charter from a crown in debt that rules by written law: a fixed farm of
four fifths of its taxes, its guildsmen on its council, its privileges confirmed freely, broken by a tyrant or a new
crown. In a war for a throne the guilds back whoever granted their privileges, or the claimant of the house that did,
or their town's lord, and the winner confirms or takes them.
The drapers and the weavers of a town quarrel over cloth; a league port's merchants hold no monopoly against the
league. The chapters are the guild circles of rules 31, and a quarrel between two of one chapter is settled by its
wardens. The people-wide smiths' and merchants' guilds are retired (a world founded before keeps their names and
gold), and the other guilds' chests are spent in their people's seat, as a chapter's is.

**The specialists' year makes no one.** A post goes to a master's child of the trade (or a great merchant house's
own, its factor), then a journeyman of a chapter of the trade in the realm, then one whose ambition it was, then a
townsperson of the realm whose own work leads to it, met with their household (`guilds::FOLK_ROUTE`: a smith, a
peddler or chandler for a merchant, an acolyte for a priest, a herbalist for an alchemist, a port's carpenter for a
shipwright, a sailor for a captain, a hunter or drover for a tamer; the most prosperous), and only then the realm's
person without a trade most skilled at it (not of the court, landed, a hero, a ruler or bound to another
chapter; thieves, assassins and bandits of a criminal bent; a realm with a port sends its new shipwrights and
captains to it); with no one, the post stays empty that year, counted, and a realm with none of a trade says so once
in 25 years. `State::from_nothing` counts the people made with no parents after year 0 by the module that asked for
them (`make_character` reads its caller's place, drawing nothing): the metrics carry `parentless_made` and one count
for each reason.

**New saved state** (snapshot layout 27): `State::chapters`, `guild_books` (the masters by each way in, posts left
empty, apprentices bound and served, privileges granted and taken, strikes, refusals, charters) and `from_nothing`;
`Town::charter`. **New rows**: the share of new masters of the guild trades who served an apprenticeship (London's
freemen: 27% early in the fourteenth century, almost 90% by the sixteenth) and the chapters' hands as a share of their
towns' people (guild masters of every trade were 5-13% of a town). The society book lists the chapters, how masters
came in and the chartered towns; the land book's weavers' table and the town page read the chapters.
`research/2026-12-09-guilds/` holds the history and the measures.

Judged on twelve seeds with nudges 1 and 2: no one is made for a trade (people made with no parents after year 0
fall from 4,768 to 1,857 a world, the rest being the made-up spouses, heroes, clans, tribes and pirates of other parts).
Masters came in by apprenticeship 365, as a master's child 518, by ambition 112.5 and from the realm's people 1,416, and
posts stood empty 3,435.5 times; 38.2% of the guild trades' new masters served an apprenticeship. Chapters 105 a world
(62 holding privileges), 31.5 named apprentices and 46.5 journeymen at year 300; 73.5 strikes, 7.5 surtaxes refused,
6.5 charters bought and 156 backings in a war for a throne over the 36 worlds. With fewer specialists (194 alive at
year 300 against 334) the world names fewer people (0.72 of main's alive, 0.75 ever born) and holds fewer items (0.78),
faiths founded (0.81) and crimes told (0.60). People's gold is up 11% (lords are paid for privileges). Battles rose
7% and wars declared 5%; ablations on the same 36 worlds did not trace it to the empty posts, to nobles taking up
trades, to charters, refusals or the burghers' anger, to the guilds' market effects, to their backing in wars for a
throne, or to the retirement of the people-wide guilds (each left battles 8-12% up); paying a crown's fees into its
ruler's own purse had raised people's gold by 27% and wars by 8%, and a crown's fee now goes to its treasury. Every
calibration band holds: children per married woman fell 4% (4.99), age at death from 20 is 47.7; population, town
wealth, the markets and the cloth trade are inside main's spread. A 300-year world costs less with fewer named
people: 7.0 against 8.7 seconds of processor time (seed 1) and 8.65 against 9.76 (seed 5), and its snapshot is 25.1 MB
against 27.0 MB (median of 36); `verify` passes on a 300-year world.

**Integrated on rules 39, two further changes** (`research/2026-12-09-guilds/` "Integrated as rules 40"). The
townsfolk's route above: without it the posts went to the younger members of noble houses, and merchant houses fell
from 39.5 to 5.5 a world; with it they stand at 40 (masters from the townsfolk 916.5 a world, from the realm 1,314.5,
born to it 1,221, apprenticed 409, by ambition 224.5). And plotters placed where they live (`dynasty.rs` `plots`): kin
of the ruling house who live away from the ruler's seat reach the ruler as a renowned lord does (`PLOT_AFAR`), in
their danger and in the crowd of plotters, where the whole house had counted as at court. The guilds alone had raised
the murders of human kings from 1.70 to 2.09 a hundred years of finished reigns; placed, they stand at 1.55.

### A second seller, and a cut-off town's asks (rules 41, 0.41.0, snapshot format 33)

**A town bought each good from one seller, and a relay cut off from its seller grew cheaper** (#85, #83). Each town sent
to the one cheapest seller it had heard of; where many sell in small lots every town of a region chose the same one,
which ran dry while the rest of the supply went unsold, and the next year the herd moved on. Measured on the 36 worlds of
rules 33 at year 300 (one more year dissected from each `world.snap`): of the want that went without, 73% (salt, fish)
to 91% (meat) was of towns whose one seller ran dry, while makers no one sent to held spare equal to all of it (salt) or
twice it (fish, meat); a third of the salt makers sold nothing and the pans made half what they could, their unsold
salt at the cap; one salt seller had 49% of the buyers at the median. And a price reads what is asked of it: a town that
passed salt on and had none left to spare was asked by no one, and its price fell with the asks it could no longer meet
while its own want went unmet (with every salt maker shut, 12 of 373 towns in eight worlds grew cheaper in a year they
were less supplied than the open world, by up to 49%). Research note: `research/2026-12-09-markets-many-sellers/README.md`.

**The word told again** (`trade.rs`, the seasons). The year's word is as it was, and so is each town's first seller.
After a season's sending, where towns were left lacking (`LACKING`: a tenth of a season's use or more) by sellers that had
too little to spare, the word of a victual or a staple (`everyday`: grain, fish, meat, salt, cloth) is told again: from
the sellers that still have some, starting from what every place heard in the year's word (a place whose way still leads
to a seller with spare keeps it, the others hear again), and only by roads and harbours with room left for a bulky good
that season (a town whose carts to the nearest seller are all hired hears of another). Each town left lacking sends to
the seller it names, if it is a new one: a second seller in a season, and a third in the next (`AGAIN`, `SELLERS`). A
seller that is short itself and heard of none cheaper joins too. A town sends to its sellers in turn, each for what it
still lacks of what it fills to at that seller's price (`cover_at`), so a dearer seller is sent for less. The first seller
is asked for all of a town's want and each later one for its share of what was sent for; the want that went without is
read by a seller only where it was dry for that town. The books are kept a purchase at a time (each its own way, tolls,
carriage and lane); `Market.from` and the criers name the seller a town bought the most from.

**A cut-off town's asks** (`Market.asks`, snapshot format 26: what other towns asked of it). While a town's own want goes
unmet or its stock falls, what others asked of it does not fall: what they no longer ask stays in what is asked of it as
want that went without, and what is asked of it (`demand`) does not fall while it keeps such asks, until it is supplied
again. A market that lost its shipments rose on the knowledge that no more was coming (Fudge, on Baltic grain).

**Tried and dropped.** Every place keeping the three cheapest offers of different sellers (the word told once, three
deep): the word cost 7.5 times as much and the markets read 45.6% of the year in the budget test (limit 28%), and the three
cheapest were often all small sellers drained by the same herd. Telling the word again for every good: 28.0 to 31.8%.
Once a year: 24% but weak (fish +0.02, meat +0.04, salt +0.11 against the base, per world). A worklist that told only the
drained regions: slower, the drained regions being large. Asks that faded by `SMOOTH` a year: cut the falls but left
some (a town's demand settling onto its own want), and the stock-fall trigger was added for a town that still ate its
stock the year its buyers left.

**What moved, against rules 33.** The same 36 worlds at year 300, medians plain / nudge 1 / nudge 2.

| Measure | Rules 33 | Rules 34 |
|---|---|---|
| Fish: want met | 39% / 40% / 32% | 46% / 44% / 48% |
| Fish: world price over base | 1.29 / 1.33 / 1.36 | 1.34 / 1.28 / 1.23 |
| Meat: want met | 11% / 8% / 7% | 14% / 22% / 12% |
| Meat: world price over base | 2.29 / 2.10 / 2.28 | 2.42 / 2.28 / 2.87 |
| Salt: want met | 33% / 30% / 29% | 49% / 53% / 56% |
| Salt: world price over base | 3.81 / 3.80 / 4.08 | 2.65 / 2.48 / 2.17 |
| Salt made / sold between towns, loads (year 301) | 2,316 / 1,875 / 2,384; 1,874 / 1,531 / 1,604 | 3,712 / 4,025 / 4,174; 3,297 / 3,158 / 3,532 |
| Salt: the busiest seller's share of buyers | 25% / 25% / 26% | 18% / 16% / 16% |
| Meat sold between towns, loads (year 301) | 107 / 114 / 180 | 317 / 256 / 357 |
| "Salt doubles in price" lines a world | 34 / 36 / 36 | 57 / 63 / 65 |
| Food grown a head (band 0.9 to 1.05) | 1.005 / 1.020 / 0.990 | 1.007 / 1.007 / 0.975 |
| Growth, % a year (band 0.3 to 0.7) | 0.473 / 0.464 / 0.514 | 0.499 / 0.492 / 0.542 |
| Famines | 5.5 / 8 / 6.5 | 6.5 / 5.5 / 6.5 |
| People | 244,879 / 242,364 / 261,101 | 269,707 / 263,762 / 294,648 |

Per world against its twin (the mean of 36, bootstrap over seeds): want met at year 300 up 0.197 for salt (0.152 to
0.241), 0.102 for fish (0.034 to 0.182) and 0.060 for meat (-0.004 to 0.122). `ageforge stats --spread`: every calibration
band inside the base's spread but children per mother (5.12 to 5.15 against 5.01 to 5.07; paired 1.02, 0.99 to 1.05);
food per head 1.00, famines 1.07 (0.87 to 1.29), growth up (1.07, 1.03 to 1.11), people up (1.10, 1.04 to 1.16), loads
sold up (1.33), trade's worth up (1.49), town wealth up (1.21), merchants' purses up (1.19), trade's share of income up
(1.38). The added salt-doubling lines are told with their causes, mostly sieges (124 to 204 in the plain worlds), roads
shut by war (122 to 161) and blockades (14 to 51): salt goes farther, so a war cuts more towns off it, and a town cut off
no longer grows cheaper. The budget test reads 26.1% and 25.9% (rules 33: 18.9%; limit 28%).

**What is left.** Meat's want met still turns on its supply: a hungry town wants 100 to 470 loads of meat and the makers
near it make 2 to 60, so a better market moves meat but cannot make it. A region's lacking towns are all named the same
seller in a re-telling and the first few drain it; a town with no coin buys nothing whatever it is told; and fish from
coasts with no lane to the towns that want it stays unsold. The idle spare within eight links of a town that went without
fell but did not vanish.

`core/tests/trade.rs`: `a_town_buys_a_good_of_more_than_one_seller_when_the_first_runs_dry` (some town sold a victual or
staple though it was no buyer's main seller, never another good; under rules 33 every seller was some buyer's named
seller); `a_town_others_came_to_grows_no_cheaper_while_it_goes_short` (every salt maker shut twelve years: a town others
asked salt of at the start is never cheaper than the year before while short; with the asks kept and without, from the
same worlds over twelve seeds, 0 and 148 of 391 town-years). `a_shut_road_raises_the_price_beyond_it` is held in every world again, and
mended to look for what it needs: no seller carries half the salt sold any more (the greatest 19% to 40% at year 200),
so the gods shut as many of the greatest as carry three quarters (three to six towns; with half the rest covered all in
seed 6); a seller standing is chosen (rules 33's seed 2 shut a town that had fallen, and moved no price); the towns that
sold salt at any time in the open world are left out (one holding eight years of its want behind the shut road grew
cheaper with its own want met); and the claim in each world is the median town that only buys, no cheaper (1.00 to
2.71), with three towns or more a fifth dearer (12 to 47), while the price weighted by people rises more than a fifth at
the median across the worlds (2.28): one great town's place in the queue at the sellers left can swing a world's weighted
mean (seed 15: Aelvanna, 4,691 people, met 8% of its want open and 34% shut). `SNAPSHOT_FORMAT` is 26 (`Market.asks`);
the golden world and the books are stored under rules 34.

### Claims as data, and duchies that are titles (rules 42, 0.42.0, snapshot format 34)

**No one held a claim, and a duchy was a name with a holder (#74 step 3, #76 phase 1).** A person carried titles as
words for the chronicle and a list of duchies, but no claim the rules could read: marrying an heiress gave the husband
and the children nothing, and a claim through one's mother, the commonest road to a crown in the period, could not
happen. A duchy had six fields (`name`, `holder`, `kt`, `since`, `land`, `ctrl`) and the three rules 31 gave it: no law,
no record of who held it, nothing owed or granted, no people. A dead duke's heir was `heir_of` whatever the land, so a
childless duke's widow took his duchy and a daughter took it before her younger brothers everywhere; and the crown's
seat's duchy and a duchy fallen vacant left their old holder still counting it among their duchies.

**Claims** (`claims.rs`; `research/2026-12-09-claims-and-duchies/`). A claim is a record (`Claim`): the title (a
lordship, a duchy or a kingdom title, `Title`), strong or weak, how it came (blood, marriage, holding, grant, forged), the
parent it came through, the generations it has come down, and since when. Only the living who have claims keep them, in
a side table by person (`State::claims`), at most `CLAIMS_MOST` (8) each, the weakest pruned (weak before strong, one that
lapses before one that lasts, further down before nearer, the lesser title, the newer).
- Blood: a child is born to both parents' claims (`claims_at_birth`), and a holder's children (and a dead child's
  children) have their claim from the year's pass. Through a father always, through a mother only where the title's law
  lets women inherit: under an agnatic law a claim through a mother is weak, as the French held in 1328. A claim stays
  strong to the holder's grandchildren (`STRONG_DEPTH`), is weak beyond, and none reaches past the great-grandchildren
  (`FADE`, the tanist's kin of one great-grandfather) unless renewed: a weak claimant wed to one who holds the title or has
  a strong claim on it has theirs renewed. A claimant's claims pass to their children at their death.
- Marriage: the spouse of a holder or of a strong claimant has a weak claim while the marriage lasts (Philip II, 1554-58).
- Holding: most of a duchy's towns (its lordships), or most of a kingdom title's duchies, give a weak claim, strong after
  `titles::PRESCRIPTION` (30) years, the Theodosian prescription; a weak one ends with the holding. A lord whose land a
  crown takes without cause keeps a strong claim on it.
- Grant: a crown that goes to war to put a claimant on a throne grants them a claim on the crown it fights for
  (`grant_claim`), as the popes granted Sicily (1263) before Charles of Anjou won it (1266).
- Forged: a scheming ruler (ambitious or deceitful, neither honest nor just) with a spymaster or a loremaster sets the
  chancery to forge a claim on a rival's nearest duchy on 3% a year (`forge_year`): half a year's revenue at once, three
  years' work, then uncovered on about three tries in ten (more against a watchful spymaster), which costs the house 25
  prestige and the goodwill of the title's holder and of the crown wronged (and 20 of relation), and is told; otherwise a
  weak forged claim, told.
Nothing reads claims to choose who succeeds yet (#74 step 4). The titles book shows them, a played person's dispatch
tells them in words ("Through your mother you have a weak claim on ..."), `metrics.json` and `calibration.md` count them.

**Duchies as titles** (`titles.rs`, `war.rs`, `governance.rs`, `stewardship.rs`, `economy.rs`):
- Lands by right are the towns that lie in the duchy, whoever holds them; a seat (`Duchy::seat`): the town it is named
  for, after its fall the most peopled. The lord of the seat is the first the crown grants a vacant duchy to.
- A law (`law`, `women`): the custom of its people when it is granted (`custom_of`: humans primogeniture with daughters
  after sons, elves seniority, dwarves partible among the sons with no woman inheriting, orcs tanistry among the men of the
  kin; a theocracy's and a republic's elective). A dead duke's duchy goes by it (`duchy_heir`, `heir_by_law`: the line
  of descent, sons first; the eldest, ablest or most esteemed of the house), and so do the lordships of its lands
  (`lord_heir`: under a partible law the sons share them, the next to the son who holds fewest); a widow or widower
  inherits nothing (until rules 38 a childless lord's spouse did). A house that has held a duchy `PRESCRIPTION` years
  keeps it when the holder's own line fails (`house_heir`).
- Holders through time (`holders`, `Tenure`): who, from and to when, how gained (granted, inherited, held by the crown,
  the house's by long holding) and how ended (died, revoked, parted from it, bought out, taken by the crown, crowned,
  gathered back). Every change of holder goes through `hold_duchy`, which keeps each holder's list in step (an invariant
  now checks both ways); the crown holds its seat's duchy as its own without listing it, as before.
- What the holder owes (`State::owed`, `war.rs`): the shares of its towns' taxes and levy that reach the crown, less what its autonomy
  keeps (as rules 31) and, under a charter of this crown, a quarter more of its taxes for its exemption and a tenth for
  its own courts (`EXEMPT_TAX`, `COURTS_TAX`); the realm's take (`limits_year`) is its towns' shares. Its holder owes
  counsel: a vassal duke weighs `COUNSEL` (2) more for a council seat (Magna Carta, clause 14). Privileges by charter
  (`privileges`): the charter of rights of rules 31 grants its own courts and the exemption; a market charter, which a
  crown grants on 3% a year (twice with an agenda of trade or in need) to the wealthiest vassal duchy without one, its
  towns paying a year of the crown's tax from them, is worth one market more to their trade (`MARKET_TRADE`).
- Its people and faith (`people`, `faith`): those of most of its towns' people, each year. A duke of a duchy whose
  people or faith is not the crown's thinks `APART` (10) less of it.
- De jure drift (`drift`): a duchy held by a crown that does not hold the kingdom title it lies in belongs to that crown's
  own kingdom title after `DRIFT_YEARS` (100, the canon law's longest prescription) of its unbroken hold, told.
- A titles book (`titles.md`): each duchy's seat, lands, kingdom title and drift, law, people and standing (wealth,
  buildings, autonomy), holder and their house's years, what it owes, its privileges, its holders and the claims on it;
  the kingdom titles and their claims; the claims of the living counted.

New saved state (snapshot format 30): `State::claims`; `Duchy::seat`, `law`, `women`, `holders`, `privileges`, `drift`,
`people`, `faith` (a world saved before begins its record and its law at its next year); `Realm::forgery`. New draws: the
forgeries' (one to start, one at the end), the market charters', and the grants' draw over a seat's lord alone.

**What moved.** The 36 worlds (twelve seeds at 480 x 270 for 300 years, plain / nudge 1 / nudge 2) against rules 37:
`ageforge stats --spread` moves 19 medians of about two hundred measures (chance alone moves about one in ten). With
paired intervals clear of no change: lordships inherited down 9% and fallen to the crown up 10% (the law of the land: no
spouse inherits, agnatic lands pass over daughters); thrones held by founding houses at year 300 up 15%; myths down 16%
(fewer curses at dramatic deaths: blood curses 294 to 245, cursed lands 189 to 162 over the 36 worlds); the highest level
down 3%, shut trade links up 11%, dragon kills down. Every calibration band's median stands where it stood (houses of land
that died out within a century 83.9% against 82.5%, its band 30-60 as before). Forced loans rose from 31 to 67 over the 36
worlds (22 worlds with one against 16; two worlds hold 22): the counsel rule seats vassal dukes (6.0% of the seats held
on four seeds' councils, 4.2% before) and the stewards are less able (stewardship 11.6 to 10.8, collection 0.972 to
0.961). The median snapshot grows 1.1% (42.26 to 42.41 MB); `ageforge verify` replays a 300-year world to the byte.

Claims on the twelve plain worlds (medians a world): 12,539 claims held by 1,845 of the 2,265 living, 36% strong; 12,082
by blood, 512 by marriage, 8.5 by holding; 1,735 on kingdom titles; 10 forged charters brought out and 3.5 forgeries
uncovered; 59.5 market charters; 1,191 duchy tenures, 37% of the vassals' by inheritance. Laws over the twelve: 390
duchies of primogeniture, 203 partible, 75 seniority, 317 tanistry, 1 elective; women inherit in 466 of 986. Duchies
drifted to another kingdom title: 8 in all.

**Cost.** On seed 1 at 480 x 270 the titles phase takes 4.3% of the year's processor time (0.74% on rules 37; seeds 2 and
3 read 0.77% and 0.82% before), most of it the claims' year, which was made cheaper once measured (a lapse is checked against the marriage that upholds it, not a
set of the year's offers, and only the claims that changed are sorted again); births and deaths carry claims on.
`tests/budget.rs`: seed 3's first century 7.3 and 7.5 yardsticks against 7.6 and 7.1 on rules 37 by turns, the second 9.7
against 10.1 and 9.8; it keeps 4,900 people at year 200 (5,355 on rules 37).

Tests: `tests/claims.rs` (blood by the duchy's law, strong through a father and weak through a mother under an agnatic
law; strong to the grandchildren, weak to the great-grandchildren, none below, renewed by marriage; bounded at eight,
strongest kept, kept only by the living, passed to the children at a death, a widower's by marriage ended; a holder's
spouse's weak claim; holding most of a duchy's towns, strong after 30 years, a weak one ending with the holding; holding
most of a kingdom title's duchies; forgeries costing gold and time, made or uncovered with the shame; a granted claim; a
grown world's claims in order and back from its snapshot, counted in the metrics and told in a dispatch); `titles.rs` (a
duchy passes by primogeniture, sons first, a daughter only where women inherit, by seniority, tanistry and election, and
its record says so; a house that held it 35 years keeps it and one of 25 does not; partible lordships shared; drift only
after 100 years and the count restarted when the hold is lost; lands, holder and record kept through a partition's and an
independence's secession and a reunion; a market charter paid by the towns to the crown; a vassal duke seated for
counsel); `war.rs` (the realm's take by its duchies' shares; a claimant war's grant); `immersion.rs` (a dispatch tells
titles and claims).

Tests mended for the new history, none by moving a seed:
- `governance.rs`: a lord's heir is the law's heir, not the eldest child of either sex, and the line test sets its town's
  law (and passes over the dead son's daughter for her great-uncle under an agnatic law).
- `tests/herds.rs`: cloth is sold past the next town; seed 4's history now carries grain three links and cloth two, so
  cloth going at least as far as grain was a world's fact, not a rule's.
- `tests/talk.rs`: the first of the townsfolk not yet met is met (seed 66's innkeeper is met by year 100 now, as the
  parent of a spouse taken from the townsfolk).

### Hosts and their wars: regiments by pay, the seasons, ransom, allies, exhaustion and terms (rules 43, 0.43.0, snapshot format 35)

**Armies ran large (#75 part 5), and wars were thin (#76 phase 6).** On the twelve plain worlds of rules 37 the field
host (six tenths of every realm's levy and every regiment it keeps, over all their people) had a median of 0.574%, and
the largest host among realms of 5,000 or more 1.197%, past the record's 1% in seven worlds, up to 3.57%. Read with
`examples/hosts.rs`: no realm's levy was above 0.41% of its people; every overrun was men-at-arms. In the largest-host
realm of each world outside the band the regiments' upkeep was 1.2 to 8 times the crown's taxes. A regiment was bought
every year the treasury held 120 gold and four times what was kept, so a windfall paid a standing army for decades (the
Duchy of Oxmere sold two soulstones for 1,350 gold each, then bought a regiment every year: upkeep 162 a year on taxes of
18); regiments went only when the treasury was twice a year's taxes in debt, and a coinless crown's debt was floored, so
its unpaid men stayed for ever. Hosts were raised once a war and stood until it ended; the levies never went home;
nothing was paid in the field, no one was taken prisoner; every decisive war ended at a score of 100, never of
exhaustion, and every truce ran fifteen years.

**Now** (`hosts.rs`; `research/2026-12-09-armies-and-wars/`):
- Regiments by pay: one a year, only while the wages of all a crown keeps fit what its ordinary revenue (taxes, customs,
  tribute, royalties) left it last year after its buildings' upkeep and its interest (`free_revenue`), and never while
  it owes its soldiers. What it cannot pay is `Realm::arrears` (a coinless crown's debt past its floor, a crown's debts its
  lenders refuse): paid first from the treasury; of the unpaid, half desert each year; a year unpaid, the regiments
  mutiny, seize the realm's richest town, take their pay from it and go to the free companies. Regiments lost in the
  field are lost to the realm (`disband`).
- The free companies (`State::companies`, by landmass): regiments paid off and companies let go, a fifth going home each
  year; a crown at war hires as many as its treasury beyond a year's wages can pay for a year, at twice a regiment's
  wage, paid by the season; unpaid, half desert, and two seasons owed they plunder the country they stand in and go.
- The muster (`muster`): six tenths of the levy as far as the granaries can send it out with a season's food (and the
  levy itself follows the year's food); the regiments, the strongholds' watch, the hired, up to six landed nobles by
  name, and for a war over land a siege train (an engine to ten paid men, at most twelve; 5% a siege each, two cells a
  season slower).
- The seasons (`war::armies_year`): spring calls the realms at war out again; at the harvest the levies go home unless
  kept (before a town, in a last stand, or with an enemy host on their land), and the men kept are hands the next harvest
  lacks (`Realm::kept`, read in `economy::town_year`); in winter a host at home before no town goes into quarters.
- Supply and sickness (`feed`): purveyance from the realm's granaries at home, bought abroad at peace, foraged in enemy
  land (a tenth of a town's granary and beasts a season, twice before a town); the unfed half leave or die; sickness 3%
  to 6% a season, half again before a town, more in swamp, mountain and desert. `State::host_losses` counts battle,
  hunger and sickness; a world band holds the last two at 50-95% of all (Harfleur against Agincourt).
- Battle and the chevauchée: a host seeks battle only with a fifth's edge (`BATTLE_EDGE`); a host in enemy land that
  neither fought nor besieged harries the country (`raid`): a third of the granary burned and a tenth of the wealth taken
  (the beasts it drives off are its forage), the town's `raided_year` set (the townsfolk and talk read it), a score of 3.
- Prisoners (`State::captives`): a pitched battle's beaten nobles taken (up to 30% at a rout) or killed; a town taken
  yields its lord, a seat its ruler three times in ten. Ransom: two years of the crown's revenue for a ruler (Richard I), as
  many years of their towns' revenue for a noble; the captive's purse first, then the realm's (for a ruler, into debt as
  far as its lenders go). A captive may die in the keep; a ruler held is a moment of weakness (`war::weakness`).
- Wars (`call_allies`, `exhaustion`, `sues`, `peace_terms`, `break_truce`): each side calls the realms bound to it by
  marriage or tribute, which fight for a duchy of their own or for their ally; the score counts every battle (a host's or
  the frontier's), siege, occupation and raid of either side and its allies; each side's exhaustion (years, losses,
  uncarried debt and arrears, towns held by the foe) makes a side past 70 sue (its foe wins on terms if 20 ahead, else a
  white peace) and two past 50 make a peace of exhaustion. Terms: land and gold as before; a truce of 15 years after a war
  won, 5 to 15 after exhaustion; a hostage from the loser's ruling family for its years; a white peace frees the
  prisoners and may be sealed by a marriage. A ruler owed vengeance, or an ambitious, hot-headed one with twice the
  other's host, may break a truce: forsworn, 15 legitimacy lost, ill thought of, unanswered by allies for 20 years, and
  their hostages put to death. `State::war_book` keeps each war that ends; `realms.md` prints the last forty, the wars now
  with allies and exhaustion, each host's make-up and the captives.

New saved state (snapshot format 30): on `War` the allies, exhaustion, what each side won and lost and the ransoms; on
`Army` its levies, hired, the paid men it mustered, its nobles, siege train, food and what its companies are owed; on
`Realm` its arrears, the levies it kept past the harvest and the year it was last forsworn; on `State` the captives, the
free companies, the hosts' losses by cause, the war book and the war counts (`hosts::TAKEN` and on). New draws: the
allies' answers, the capture and death of beaten nobles, a seat's ruler taken, the captives' deaths, a truce broken, a
marriage sealing a peace. `war::end_war_how`, `war::contact` and the hosts' functions are public for the tests. New
invariants: a host's levies and hired are part of its men and its nobles exist; a war's allies and a captive's realms
exist, exhaustion is 0 to 100, no one is held twice. `metrics.json` gains the war counts, the hosts' losses, captives
and hostages held, the free companies, the regiments kept, the wars by how they ended, the median war and the ransoms.

**What moved.** The 36 worlds (twelve seeds at 480 x 270 for 300 years, plain / nudge 1 / nudge 2) against rules 37:
- The field host is inside 0.3-0.6% in 36 of 36 worlds (19 before), median 0.420% (0.324-0.512); the largest host inside
  0.3-1% in 30 of 36 (12 before), median 0.745% (0.428-1.175). The few above are small rich realms paying for their
  regiments out of their own ordinary revenue (a dwarf hold of 6,610 people with taxes of 16 gold a thousand).
- Hosts lost 64-75% of their men to hunger and sickness (median 70.5%), inside the new band in all 36.
- Battles between hosts: pitched x0.58, skirmishes x1.39 (a host seeks battle only with an edge); towns taken by siege
  x0.39 (545 to 180-220 a world: smaller hosts, half the year without the levies, winter quarters, shorter wars); about
  800 raids a world; wars declared x1.16 and the chronicle x1.20 (shorter truces, the ends and terms told).
- Wars ended (medians a world): 242 won by the attacker, 228 by the defender, 208 white peaces, 280 of all ended when a
  side was worn out; median war 8 years; 388 hostages, 1 peace marriage, 8 truces broken, 166 allies answering.
- Nobles taken: 399 a world (363 ransomed, 19.5 dead in captivity), 2,975 gold of ransoms paid in wars.
- Crowns no longer turn windfalls into standing armies: their gold x2.8 at year 300, realms in debt x0.66, bankruptcies
  x0.64; regiments kept a median of 31 a world. No mutiny and no desertion in the 36 worlds: crowns now stay within their
  means, and the tests drive the unpaid paths.
- Population x1.09 (growth 0.545 a year on the plain worlds, inside its band), herds x1.09, wool x1.13 and cloth made
  x1.12, frays of humans and orcs x0.64 and x0.78 (wars end in truces more often, and fewer towns change hands); risings
  x0.83 (not flagged); every other calibration band as before.
- Processor time: a 300-year world in 7.65 s, as before (7.65 s, seed 3, back to back); the snapshot 42.2 MB against
  42.4 MB.

Faults the suite found in the new rules, fixed before judging:
- `tests/trade.rs`: granaries drawn on by their share were left at -5.6e-17 (`hosts::take_grain` now clamps at nought).
- `tests/herds.rs`: a raid drove off the country's beasts on top of the host's forage that season, so a war-torn
  country's herds were taken twice; seed 3's small world fell to 1.6% of its food from meat, and meat and wool grew dear.
  A raid now burns grain and carries off wealth; the beasts it takes are its forage.

Tests mended because a changed history no longer gave them what they looked for:
- `governance.rs`: the knighted hero and the crown that grants instead of selling (world 8) met a renowned hero of that
  realm who took the grants; the test's person is now the realm's most renowned. The land taken without cause (world 7)
  counted revocations from nothing; it now counts from what the world had.
- `tests/talk.rs`: seed 66's seat had met its innkeeper in one history; the test now takes a town whose innkeeper no one
  has met.
- `tests/trade.rs`: no world of the sixteen kept a salt seller of half the trade at year 200; the shut road is now
  tried on a seller of two fifths, and its claims hold.

### A world founded as its player sets it, limits that hold for its life, and lands of the player's own (rules 45, 0.45.0, snapshot format 36)

**A world was founded one way.** `State::new_world` took a seed and a size. A third of the map was land in six to eight
landmasses, each people was given eight seats, two peoples shared the largest continent, and none of it could be set;
the years the chronicle remembers were a number in the state that no command and no form reached. The land was always
the seed's.

**Now** (`settings.rs`): `WorldSettings` holds eighteen settings in five groups, and `State::new_world_with(width,
height, state, inc, &settings, land)` founds a world under them, on the seed's land or on one given. `new_world` is that
call under `WorldSettings::default()` with no land. `FIELDS` is the one list of what there is to set (key, label, group,
kind and range): the record, the command line and the new-world form are all drawn from it, and `set` is the one check
of a value whichever door it came through. Where each setting acts:
- `land_pct` (15 to 60, plain 33): the cut of the elevation that is land (`geography::shape`). The rim and the
  channels between landmasses stay sea, so the map holds a little less (32.3 to 32.6% at 33, 42.0 to 42.5% at 45).
- `landmasses` (1 to 16, or 0 for the seed's 6 to 8): the count the land is shaped from. The seed's draw is still made.
- `island_chains` (none, normal, many): none of the chains the seed drew, all of them, or twice as many.
- `rainfall`, `mountains` (three words each): the quantiles that make a cell desert, forest or swamp, and hills or
  mountain. No draw is added or taken.
- `magic_pct` (25 to 300): the mana of every cell, before it is held to 0..1 (`geography::finish`).
- `seats` (0 to 16 for each people, not all 0): the seats a people is given at most (`place_capitals`). A people given
  none is absent, and its turn in the order is still drawn.
- `homelands` (shared, apart, together): which land each people is seated on (below).
- `seat_pop_pct` (25 to 400): the people of each first seat, beside its draw (`found_kingdoms`).
- `towns` (1 to 32, or 0 for as the land allows): the towns each realm begins with, at most (`economy::settle_to`).
- `resources_pct` (0 to 300): the chance of each resource in each cell. Every cell is still drawn for.
- `ruins_pct` (0 to 400): how many ruins are placed. `wildlife_pct` (25 to 150): the first herds, beside their draw.
- `max_realms`, `monsters_pct`, `dragons_pct`, `weather`: the limits (below).
- `memory_years` (200 to 10,000, or 0 for everything): `State::memory_years`, which the snapshot has kept since
  format 4.

**The plain world is the world it was.** A share is whole parts of a hundred and `share(100)` is exactly 1.0, so every
number a setting stands beside is multiplied by one and is the same to the bit. The counts are whole-number forms that
give the old count at a hundred (`n * 100 / 100`, and `(cap * scale * 100).div_ceil(100)` for the most monsters of a
kind the world holds). A count of nought leaves what the seed drew. No draw is added, taken or moved. `GOLDEN` and the
twenty hashes of `ON_RECORD` are rules 44's but for the version, and twenty plain worlds (thirteen seeds, 16 x 16 to 480
x 270, 6 to 300 years) have one fingerprint under rules 44 and under this build, at the founding and after their years:
the chronicle, every town's people and place, every realm's gold, every person's level and realm, the weights of the
three kinds of mind, the whole map, and the state of both generators.

**The limits** (`settings::Limits`, in `State`; snapshot format 36, `limits (since 36 = Default::default())`) are the
part of the settings that goes on acting after the founding. A world read from a snapshot is held to them without its
record being read, and a snapshot older than 36 opens with the plain world's (`core/tests/data/before-limits.snap` is a
rules-44 snapshot the suite opens).
- `max_realms` (2 to 500, or 0 for no limit). `State::realm_room` is asked wherever a rule makes a realm: a faction
  pressing independence, the crowns or the inheritance divided at a succession (`titles.rs`), a duchy let go by an
  overstretched crown, a realm that frays or a horde that breaks at its ruler's death, and a risen town made a free
  commune (`war.rs`). Each asks after any draw in the same condition, so a capped world makes the draws an uncapped one
  makes at that point. A partition gives out no more lands than there is room for (`realm_room_left`). A played
  person's seizing of a town is refused before its draw, with both numbers, and nothing is spent. The gods are not held
  to it (`god_act` "break_realm"). A world founded with more realms than its cap keeps them and makes none until fewer
  than the cap stand. `State::realm_cap_holds` is the invariant, and the tests of the cap call it after every year. It
  is not in `check_invariants`, because a world the gods broke past its cap is not at fault.
- `monsters_pct` (0 to 300): for every kind of the wilds but the dragon, the chance of one appearing and the most the
  world holds (so many for each continent and great isle, rounded up, so only nought means none); the chance of a
  calamity rising (`Limits::calamity_pct`, the same number); of a calamity or a legend's spreading darkness calling a
  monster up; of a great ruin spilling one, and the sixty that may be loose from the ruins; and of a Sundering.
  `dragons_pct` is the dragons' share of the first of these. Neither reaches what the gods set loose, the sea's beasts,
  the great beasts of the herds, a legend's villain come again, the young of monsters alive, a rider's dragon gone wild,
  or the demons of a Sundering once it is open.
- `weather` (mild, normal, harsh): the chance of a mountain veiling the sun (`eruption_pct` 50, 100, 200) and how hard
  a year's warmth and rain swing (`weather_pct` 70, 100, 140; `climate::year`, multiplied last).

**Homelands.** *Shared* is the plain world: the first two peoples the seed draws share the largest continent and the
other two have the next two (where there are fewer continents those left over share the last, and a people given no
seats leaves its place empty). *Together* seats all of them on the largest. *Apart* gives each people that is present a
land of its own: the largest lands that are continents or great isles, in the order the peoples were drawn, and where
there are fewer such lands than peoples those left over share the last. It counts great isles because a small map of
many islands has one continent or none, and four peoples sent to one land crowd some of them out of the world.

**Starting towns** (`economy::settle_to`). At 0 the founding is the plain world's three rounds. Above 0, round by round,
each realm holding fewer than the number sends one village out from its largest town that can spare one and has an open
site in reach (`open_site`, as the years use it). A village goes with a fifth of its town and never fewer than
`VILLAGE_LEAST` (100), and a town sends one only if as many stay behind, so neither is small enough for its first lean
years to empty (a town of fewer than 15 is abandoned). The number is therefore a ceiling, and at 1 no village is
founded.

**A land of the player's own** (`geography::make_world(h, w, rng, set, given)`). The seed's own land is drawn first and
set aside, so the generator stands where it would have, and the given land takes its place: `rimmed` makes the two cells
at every edge sea, as the seed's lands have them, and anything that is not one of the seven terrains sea. `finish` (the
mana, the landmasses and their names, the coasts and the seas) then reads it as it would the seed's. So a land written
out and given back unedited founds the very world it was written from, and an edited one differs where it was edited and
in what follows from that. The five settings that only shape the seed's land (`SHAPING`) are put back to the plain
world's on a given land (`on_given_land`): they would shape nothing there and still move the dice. The run and the form
say which were left out. Two of the five, `landmasses` and `island_chains`, change how many draws the shaping takes
(`SHAPING_DRAWS`), so a land grown under either and given back is the same land and founds another world; a land grown
under the other three founds the world it was grown in. `map export` says so of a land grown under either of the two,
and `a_land_grown_under_settings_given_back_is_the_same_land_and_not_always_the_same_world` holds both halves. A
founding comes through any land: one with no land in it, with no room for a seat, all sea or all mountain
(`place_ruins`, `place_capitals`, `tongues.rs`), and the game refuses a world with no realm, with the reason.

In the game (`landfile.rs`) a land is one still PNG, of any colour type, or a grid of letters, 16 to 4096 cells a side,
in a regular file of at most 128 MB. Its size is judged from the header or by counting its rows, before room is made for
a cell. A pixel is read as the nearest of the seven colours, the strays are counted and the commonest shown, and a pixel
more than half transparent is sea. `ageforge map check FILE` says what the game reads in a file: its size, its share of
land and its landmasses, the places where land meets other land only at a corner and is a landmass apart there (land
is joined edge to edge, so a coast one pixel wide on the slant is a string of isles; the first such place is named),
what the rim of sea took, and the strays, with a word on soft brushes past one pixel in fifty. `ageforge map export`
writes a seed's land or a world's, as a picture that carries the seven colours as its palette or as letters. A world
keeps its land as `terrain.png`, and its record names it by a checksum of its cells (`cells_hash`: the height, the width
and every cell, so the same land saved by another program has the same mark). `--fresh` never removes a land file: it
uses it again, sets it aside as `terrain.kept.png` (numbered when that name is taken), or leaves it and says so.

A drawn land can hold far more landmasses than a seed grows (30 to 90 in the worlds measured, at every size), and the
founding's cost in them is linear. At the form's largest size, 1600 x 1600, a grown world is founded in 3.3 s (202 MB
at its peak) and one on a continent among 596,000 one-cell isles in 10.8 s (278 MB); at the command line's largest,
4096 x 4096, 26.5 s (1.2 GB) against 83.0 s (1.8 GB) on 3.9 million isles. The years after are no slower (the first
year 0.4 s against 0.3 s, and 5.8 s against 2.2 s). The difference is the naming: there are twenty names for an isle,
and every isle past the twentieth makes its hundred tries at a free one, as a grown world's isles do (7.6 s for 596,000
isles, 54.6 s for 3.9 million). The tries are left as they are, because a grown world's draws depend on them. No cap is
put on a land's landmasses; `map check` says so of a land with more than 200 isles.

**The record, the books and the commands.** `meta.json` carries only the settings that differ from the plain world's
(`settings`), and a land of its own as `map: {file, cells}`; a plain world's record is as it was. A default is part of
the rules: one changed is a change of rules, with its bump, so a record of differences goes on naming the world it was
written of. `a_record_written_under_rules_45_is_still_read` holds a record of all eighteen settings, key for key and
value for value, so a setting renamed or kept another way fails there before it locks a world out. A key or a value this
build does not know is refused (`from_meta`), never passed over, and what a refusal says back of a value is cut to 60
characters with its control characters shown as escapes (`settings::given`). A run that names a seed, a size, settings
or a land resumes only a world founded under the same (until now a seed or a size that was not the world's was passed
over); `--fresh` starts it again under the new, and under those alone. The snapshot's tag binds the settings and the
land's checksum, so a snapshot is not read for a record it was not made from. The founding run prints what the world was
`founded with`, `summary.md` has a `Founded with:` line and `metrics.json` the `settings` and the `map` checksum, and
`ageforge stats` names how each side was founded when either holds a world that is not plain. `ageforge settings` prints
`FIELDS` and the presets. `run`, `verify` and `map export` refuse a flag they do not take, a flag written as
`--flag=value`, a word that follows no flag, a value that is empty or begins with `--`, and a flag of their own,
`--preset` or `--settings` given twice (`--set` and the six short forms may be repeated, and the last stands). Until now
`run` passed over what it did not know and founded a plain world, and `--dir ""` (a variable never set, in a script)
made the world in the folder the game was started in, over what was there. The new-world form (`ui/new_world.rs`)
scrolls, keeps what is in it when closed, says under the land box what the file is and which settings it leaves out, and
founds the world on the frame after **Create**, with the keys pressed meanwhile thrown away.

**A fault in the food accounting, found by these tests.** `a_world_without_elves_holds_together_for_three_centuries`
(seed 3, seats 8, 0, 8, 8, 240 x 135) broke the invariant `fed <= food` in year 153. A market sells from its stock,
which holds what it was sent in years past with this year's, so in a year it can sell more than is on its town's table:
Burdelve's sold 174.2 of meat (138.3 carried over, 69.7 made that year) against a table of 164.0, and
`economy::town_year` clamped the table at nought, taking with it the 0.98 the town had bought. The town then ate food it
did not have. The fault is older than the settings: seven plain worlds at 480 x 270 over 300 years oversell twice
(seed 5 in year 222, seed 6 in year 299), each time in a town that had bought nothing, so nothing showed. **Now** the
table is left holding what the town bought (`.max(s.fed)` for `.max(0.0)`), which is the old result to the bit except in
the town-years that broke the invariant. Left as it is: a market's old stock is still charged against this year's
table, so a sale from stock can bare a town that offered only its spare.

**The presets, measured** (`examples/settings.rs`; three seeds at 240 x 135 for 300 years, lowest to highest):

| Preset | Land | Realms founded | Towns | People | Realms at 300 | Most at once | Towns at 300 | People at 300 | Monsters | Dragons |
|---|---|---|---|---|---|---|---|---|---|---|
| standard | 32.3-32.6% | 28-30 | 85-98 | 43,000-57,000 | 17-18 | 29-31 | 155-223 | 82,000-120,000 | 57-126 | 1-4 |
| crowded | 36.8-37.3% | 29-37 | 140-215 | 77,000-87,000 | 12-24 | 30-37 | 175-250 | 87,000-147,000 | 47-112 | 1-3 |
| sparse | 27.7-27.8% | 8 | 14-15 | 7,800-9,600 | 4-14 | 8-15 | 62-159 | 41,000-79,000 | 97-171 | 3 |
| many-small-realms | 32.3-32.6% | 29-38 | 51-69 | 24,000-32,000 | 20-22 | 29-38 | 153-228 | 41,000-141,000 | 56-117 | 2-6 |
| few-great-realms | 32.3-32.6% | 4 | 71-73 | 21,000-25,000 | 8-12 | 12 | 130-203 | 48,000-98,000 | 49-111 | 2-3 |
| archipelago | 24.4-24.8% | 14-22 | 51-67 | 30,000-34,000 | 10-17 | 16-23 | 123-126 | 46,000-52,000 | 127-183 | 3-5 |
| one-great-land | 42.0-42.5% | 21-28 | 55-90 | 25,000-53,000 | 7-19 | 21-28 | 104-261 | 56,000-169,000 | 60-146 | 3-4 |
| wild-and-magical | 32.3-32.6% | 28-31 | 78-96 | 41,000-55,000 | 15-18 | 28-31 | 158-211 | 57,000-91,000 | 148-235 | 1-4 |

A map of 240 x 135 has no room for eight seats of every people, so the plain world founds 28 to 30 realms there and
the larger numbers of seats are ceilings it does not reach. `few-great-realms` grows from 4 realms to its cap of 12 in
all three worlds and never passes it. The monsters alive at year 300 follow their share: 57 to 126 in the plain world,
97 to 171 at 150% (`sparse`) and 148 to 235 at 200% (`wild-and-magical`).

**Proved.**
- The cap, place by place (`every_way_a_world_makes_a_realm_is_refused_at_the_cap`): four worlds at 240 x 135 (seeds
  1, 3, 8 and 10, 150 to 500 years) are run without a cap, and every year in which the chronicle tells of a realm in
  the making is run again from the year before under a cap of two. The capped year makes no realm and tells of none.
  Until the first place the cap is asked the two years are one year, draw for draw, so where the free world's first
  such line tells of a realm made, the capped world came to the same place in the same state and was refused there.
  All seven ways are met so (independence, a duchy let go, a horde breaking, a realm fraying, the crowns divided, the
  inheritance divided, a free commune), and a way never met first in a year fails the test as proving nothing. Each of
  the six guards (a horde and a fray share one) was then taken out in turn on a copy of the tree: the test passes with
  all six in place and fails with any one gone.
- The calamity (`a_calamity_strikes_as_often_as_the_monsters_share_allows`): each year past 150 of two plain worlds at
  120 x 68 (seeds 1 and 8, 320 years) is run again from the year before with the calamities' share at nought and at
  three times. At nought none rises in any year. At three times one rises in every year the plain world was struck (5
  under these rules; the test prints the count and asks for three) and in 3 more (it asks for one).
- 131 new tests: 66 in the core (`tests/settings.rs` 20, `settings_founding.rs` 28, `settings_limits.rs` 18), 57 in the
  game's units (the land reader 16, the form 27, the session 10, and one each for the command line, the kit, the stats
  and the books) and 8 at the command line (`game/tests/cli.rs`).

**Rules 45; replay.** The golden world and its books are as they were; only the version moves. A plain world of rules
44 replays to the same history unless one of its markets oversold in a year its town had bought food.

### Six sweeps: what was broken, what was slow, what was out of its band, and one history whatever a world remembers (rules 46, 0.46.0, snapshot format 36)

Six passes over the game as it stood at rules 45: worlds run hard and broken on purpose, the newest systems read line
by line, the year profiled, the calibration bands measured again, the bands that were out brought back, and a second
pass over what the first five left. What each found, and what is now.

**A made spouse is grown, and as old as their own people count it.** A clan's or a tribe's member is wed to a spouse
made for them (`shinobi_year`, `tongues_year`), born in the member's birth year give or take five. The spouse is of
the realm's people, which need not be the member's, and nothing kept them grown: an elf of two hundred in a human
realm was wed to a human born two centuries ago, and a member of sixteen to a made spouse of eleven. **Now**
`made_spouse_born` gives the spouse the member's age in their own people's years (by `LIFESPAN`), never short of
`ADULT`. Of one people and both grown, the year is the one it always was, and nothing more is drawn.

**The returned dead keep the living in order.** `bring_back` pushed the one returned onto the end of `living`. Dead a
year or more, they came before the last of the living, and `rebuild_living`, which adds every living id past the
last, then listed everyone born since twice. **Now** they are entered in id order, as `raise_dead` enters them.

**A flood spoils the granary and leaves none owing.** A wet year keeps `1 - 0.08 * (rain - 1.1)` of the granary, which
is below nought past a rain of 13.6: the granary then owed grain. No world at 480 x 270 has been seen to reach it; a
small map's weather does within centuries (4 of 12 worlds at 16 x 16 in 600 years). **Now** the keep is never below
nought.

**The dead are refused the acts of the living.** Edit (god) opens on anyone the People tab lists, the dead included,
and a crown, a marriage, a love, the hero's calling, a relic, the Concord or a striking down given to the dead went
through: the chronicle crowned a man dead for years, and a successor took the throne the next year. **Now**
`living_subjects` refuses them ("X is dead; raise them from the dead first"), and a person set down in a realm that is
no more is refused too. The rest of the edits stay open to the dead as to the living.

**The dead are not wed.** A realm's courts seek matches for its court and its landed families: the lords of its
towns, the holders of its duchies and their grown children (rules 37). A lord or a duke who dies is named by their land
until an heir takes it, and nothing asked whether a seeker lived: the dead one drew for a match with the rest, and was
wed. In twelve worlds of 120 x 68 over 300 years 19 of the dead were wed to the living, each in the year after they
died (Wilmer of seed 1, dead in year 21, wed Adine in 22). **Now** `marriages` passes over the dead. It was found in
reading who reads the dead, for the forgetting below.

**A being set down is not past its span.** The gods' `create_character` (a seat's design, a preset, a scenario's
cast) makes a person of the age asked, and drew their span as a newborn's: within a tenth of their people's, longer or
shorter by what the design and chance gave the body. Nothing asked whether a body with that span could have reached
that age. A king designed at 65 was made sickly, with 52 years to live; Fluder Paradyne, designed at 250 with long
life and elder blood, is given 263 to 322 years, and 236 when chance makes him frail. Past its span a being dies of
old age at a fifth a year and more, and past 1.3 times it in the year it is seated. **Now** a span is no shorter than
the age the being is made at. The presets' test read the span the world had drawn, and passed or failed by the draw;
it reads the design against the shortest span its line gives, and a second test makes a sickly, frail human of 500.

**Only a living journeyman without a trade is made a master.** A realm's post is filled first from the journeymen of
its chapters (`take_up`), and the rolls are cleaned in the chapters' year, after it: a journeyman who had died since,
or taken a trade, a hero's road or a crown, was still on the roll and was made a master. Six worlds at 240 x 135 over
400 years held 551 dead journeymen on a roll at a year's end, and 12 of them were given a trade the year after
(Bolgrath of seed 3, dead in 235, took up a merchant's trade in 236). **Now** the journeyman must be alive, grown,
without a trade, no hero and no ruler, as the roll itself asks. Two more of the same reading: the ambition route
looked for the first member whose ambition the post was and gave up when that one was bound, where a free member
further on wanted it too (**now** it looks among the free); and an apprentice who took up a trade before their term
was out (a master's child of age) stayed on the roll and was "made a journeyman" years later (343 year-ends in three
worlds; **now** the roll keeps an apprentice only while they have no trade).

**A crushed faction weighs each duke once.** Rules 26 set the price of a faction crushed at ten of tyranny for each
duke stripped of a title. `titles::resolve` ran over the faction's duchies, one entry for each, so a duke of three
duchies cost thirty, bore three grudges, and a leader of two duchies was tried twice. **Now** every duchy is taken
and each duke is weighed, wronged and tried once. It is rare (it names 14 of 1,149 tyrants in 36 worlds) and is not
what held the tyranny bars out.

**Risings over the labour laws are counted.** `populace::rise` raises a town over "the labour laws" (rules 34), and
neither the metrics nor the calibration book's row of causes had a place for it, so the causes summed short of the
risings (15 such risings in 39 worlds). **Now** `risings_over_labour_laws` is a number of the world and the cause is
in the row where one happened.

**The year is cheaper, and the same year.** A profile of seed 1 over 1,000 years (146,349 samples) put a tenth of
the year in the townsfolk path of rules 40: `folk_of` looked each place of a town up in `folk_met` by walking all of
it, and walked all the living for the names worn in the town, once for every town of a realm for every post left
unfilled. Seven changes, none of which draws, orders or rounds anything differently:
- `folk_met` is found by an index kept in the scratch (never saved), used only while it covers all of `folk_met`;
- the names worn in each town come from one pass over the living for a whole search (`names_at_home`,
  `folk_of_among`), where each town had its own pass;
- `princes_errant` counts a realm's heroes when the first courtier fit to leave is found, where it counted every
  realm's every year;
- `spawn_heroes`, `pool`, `specialists_year` and `hearts_year` each make one pass over the living where they made
  one for each realm, or two.
Proved on five worlds (seeds 1 to 4 at 300 years and seed 1 at 1,000, 480 x 270): `world.snap`, the books, the
metrics and the maps are the same bytes before and after. The years alone cost 5.4, 6.4 and 8.5% less processor time
over 300 years (seeds 1, 2 and 3, three pairs each, medians), and the saving grows with a world's age (18.6% over
seed 1's thousand years, measured unpaired).

**The spymaster's watch is one roll a realm-year.** Until rules 46 `dynasty::plots` rolled the spymaster's uncovering
(0.002 for each point of their intrigue) once for every plotter every year, and every plotter found out and put to
death added `ACT_EXECUTION` (20) to the ruler's tyranny. Rules 30 had folded the murder roll into one a year and left
this one to each plotter, and once rules 35 to 37 tripled the plotters (more nobles, cadets landed in their own
lordships) a crowded court gave up several a year. In 36 plain worlds of 300 years (seeds 1 to 12, nudges 0 to 2,
480 x 270) 26,784 plots were uncovered and 13,099 plotters put to death, and the executions were 79 to 80% of all the
tyranny the crowns' acts earned. **Now** the watch is one roll for the court, which more plotters raise as they raise
the murder roll (`uncover_odds`: the crowd's reach under a square root, `PLOT_CROWD`), and the one found out is picked
by how dangerous they are, among the plotters who are neither the spymaster, nor the one who just struck, nor a hired
blade. The same 36 worlds uncover 6,658 plots and put 3,188 plotters to death (58 to 62% of the acts' tyranny). A
watch finds a plot, not each conspirator in it: the plots the Tudor crown is recorded as uncovering between 1485 and
1603 come to one a decade or so. Weighing a plotter's death less than a faction leader's was measured as well. It
brought the bars in too and left the uncoverings growing with the plotters, so the next rule to grow the courts would
have undone it.

**The acts of a crown under a regent are the regent's.** Until rules 46 `governance::grow_tyranny` charged every act
to the crowned ruler, and in a regency that was the child: 74 of the 1,437 rulers called a tyrant in the 36 worlds
were under age when it was said (the youngest was two), and a child ruler stood at tyranny 100 in 19 of the worlds.
**Now** `ruling_hand` names the regent while a living regent rules for a crowned child, and the hand that is charged
is the hand whose temper decides. The regent is charged with the crown's acts (`add_tyranny`, `tyrant_act`,
`rising_crushed`), and the regent's temper decides them: the purge (which spares the crown's house and the regent's
own), the sparing of a plotter, the forced loan, land taken without cause, a town burnt in war, the watch's hanging,
the reformers fought or yielded to, the crown's law raised (`hand_has`). A regent found out plotting is judged on the
crowned ruler's temper, and that death is the child's to answer for; a ruler's own working of ruin is their own, child
or not (`own_tyranny`). The realm feels the tyranny of the hand that rules it (`felt_tyranny`): risings, the towns'
mood, petitions, the grievance of the great, liberty factions and charters held or broken read the regent's under a
regency, while the people's opinion of the child, the child's legitimacy and the child's name stay the child's. The
child's own tyranny only fades, and a charter lowers the regent's. In the 36 worlds no child is called a tyrant now,
the highest tyranny a child ruler reaches is 21, and three regents are called tyrants. The record's minorities read
the same way: the rebels of 1381 rose for "King Richard and the true commons" against his council, Rouen and Paris in
1382 against the taxes of Charles VI's uncles, the Fronde against Anne of Austria and Mazarin. Left as they were: a
regent's tyranny stands as it stood when the regency ends, and the grudges of a crushed faction are still held against
the crowned ruler.

**The people rise over new levies, not old ones.** Until rules 46 a town's peasants were grieved by the whole of their
realm's tax (`tax_now`, which each level of crown law raises by 0.05 and which never fell back but by a charter), and
they rose "over the taxes" wherever it passed 0.3, which only a republic or a realm of officials at the third level
could pass. So a world's risings grew with the age of its crowns: none over the taxes for six hundred years, then up
to 211 a century, and the tax term of the mood alone fell by 12 points between year 100 and year 1,000. **Now** a
level of crown law raised is a new levy for a generation (`civics::LEVY_YEARS`, 25 years, kept as the kinds "levy 2"
to "levy 5" among the realm's waits, so no field is added), and after that it is custom. The people feel their
government's own rate and the levies still new to them (`civics::felt_tax`), with a crisis surtax on top as before,
while the crown takes the whole of `tax_now` as before; they rise over the taxes under a new levy or a surtax. The
risings of 1381 and 1525 came on new levies.

**A market's old stock is taken off the table of the year it was kept.** Until rules 46 a market's whole sale of grain
and meat was taken off its town's table in the year it was sold, while the stock it sold from held what it had carried
from years past (meat keeps a half, fish seven tenths, grain nothing), stock no table had ever paid for: the town had
eaten its unsold offer and the market kept a copy. In twelve worlds of 300 years such a sale was larger than the
whole table in 5 town-years, which rules 45 met by leaving the town what it bought, and the charge passed the town's
whole offer in 61,302 town-years; 44% of all the meat sold was more than its town offered that year. **Now** the
market keeps a ledger of each food (`trade::MarketFood`): what it draws comes first from what it carried in, and of
this year's, what is sold or kept at the year's end leaves its town's table now and a later sale of it leaves none;
what the town uses of the old stock goes on its table, and of fish only what it bought, since a port's own salted
catch was never on it. What leaves a table is never more than the town offered this year, so `fed <= food` holds by
construction and the clamp of rules 45 is gone. The market now holds off the tables about half of each year's unsold
spare meat (about 560,000 loads a world in 300 years, against 83,000 sold), all of it from food above 1.06 of the
town's need, and a year's trade is worth less by the copies that are no longer sold (239 against 296 in those twelve
worlds).

**The bands, measured again.** The 36 plain worlds of 300 years (seeds 1 to 12 at nudges 0, 1 and 2, 480 x 270),
medians by nudge, under rules 45 and now:

| Measure | Band | Rules 45 | Rules 46 |
|---|---|---|---|
| Reigns reaching tyranny 40 | 2-5% | 8.75 / 8.32 / 9.27 | 3.56 / 3.07 / 3.00 |
| Reigns reaching tyranny 60 | 1-3% | 5.40 / 4.72 / 5.37 | 1.31 / 1.24 / 1.05 |
| Rulers called a tyrant, a world-century | 1.5-5 | 13.7 / 13.5 / 15.3 | 3.17 / 2.33 / 2.17 |
| Reform wars, a world-century | 0.5-2 | 3.50 / 3.00 / 4.50 | 1.50 / 1.00 / 1.33 |
| Charters, a world-century | 1-3 | 3.00 / 2.67 / 4.00 | 1.17 / 0.83 / 1.33 |
| Risings a century | 2-5 | 7.17 / 7.17 / 4.50 | 2.00 / 2.67 / 3.33 |
| Growth, % a year | 0.3-0.7 | 0.492 / 0.546 / 0.508 | 0.487 / 0.565 / 0.523 |
| Human rulers murdered, a hundred ruler-years | 0.5-1.5 | 1.79 / 1.80 / 1.76 | 1.69 / 1.75 / 1.70 |
| Orc rulers murdered, a hundred ruler-years | 0.68-2.05 | 2.35 / 2.62 / 2.29 | 2.33 / 2.39 / 2.61 |
| Human reigns ended in murder | 10-22% | 27.1 / 26.1 / 26.0 | 25.9 / 28.2 / 26.6 |

- The tyranny bars are inside at every nudge but one (charters at nudge 1). World by world, 28 of the 36 read 1.5 to 5
  tyrants a world-century where one did, and 19 read 0.5 to 2 reform wars where 5 did.
- The risings fall from 811 to 319 in the 36 worlds: against occupiers 96, over bread 68, their lord 62, the taxes 44,
  a tyrant 37, the plague 9 and the labour laws 3, where they were a tyrant 464, occupiers 128, their lord 104, bread
  94, the plague 13, the labour laws 8 and the taxes none. They now sit low in their band: 18 worlds read 2 to 5 a
  century (13 did), 12 read fewer and 6 more (1 and 22).
- Over a thousand years the risings still grow with the towns, and far less: seeds 1 to 3 told 6.4, 47.7 and 16.3 a
  century against 80.6, 116.0 and 82.4. The band is read on a world of 300 years and is not scaled to a world's towns.
  In seed 2 two centuries told 150 and 118, most of them against a tyrant.
- Out before and out now: the murders of human and orc rulers, and the human reigns that end in one. The murder roll
  is rules 30's, one a realm-year, and nothing measured here moved it.
- Two measures moved the wrong way and are not tuned here. Food grown per head reads 1.034 at the median of the 36
  worlds against 1.020, and 14 worlds read above the band's 1.05 where 6 did. The tyranny rules alone move it as far
  (1.040) with no food rule touched: a calmer world grows more to the head. Human court marriages made with a house of
  another realm read 24.3% against 27.8% (band 30 to 70; 6 worlds inside against 13).

**One history, whatever a world remembers.** The opening comment of `roll.rs` promised that a world which forgets
grows the same as one that remembers everything. It did not. On 240 x 135 worlds a memory of 200 years parted from a
memory of none in year 221 (seed 1), 214 (2), 230 (3), 245 (4) and 237 (7), and a memory of 1,000 in year 1024 (seed
1) and 1028 (4). The forgetting decided more than what was kept. A forgotten person's name was given back, so a later
house or town was named otherwise. Ruins, dead beasts, lost works, houses and the ties of gone realms went on the
world's memory, and the rules still read them. The place of a fallen town or a gone realm was taken again sooner
under a shorter memory. And about 45 readers took a forgotten person's shade for the dead themselves. **Now**
- what the rules read of a world's furniture goes on the world's own clock (`State::horizon`): `HORIZON`, 1,000
  years, whatever a shorter memory, and the memory itself where that is longer, because the dead and the records a
  world still holds name a town by its place on the roll, and a town set down in that place would be given them;
- the dead some rule still reads are kept alike under every memory (`State::kept_dead`): the forebears of the living
  to the fourth generation (three until now) and the nearest dead kin of the living; those who reigned over a realm
  that stands; the dead lord of a standing town and the holder of a duchy; the maker of each work the world still has;
  the maker, the enchanter and the last bearer of each thing the world holds; the master of each guild; the founder
  of a house that has no mind yet; the heads of the households that raised the living; and the last to die of each
  house, and the last to die who named each town and realm, within the clock;
- a forgotten person's name is not given back (it was never taken for them), and the record of townsfolk met is
  bounded by those remembered (seed 1 at a memory of 1,000: 4,692 entries at 3,000 years against 10,476), which
  changes no world;
- a calamity's record is kept by the year it ended, where it went by the year the calamity rose, so the century of
  them a maker reads for a subject (`works::subject_for`) is whole under every memory;
- `memory_years` decides only how many other people, things and records a world keeps.

The promise is now: every memory from 200 to 1,000 years grows one history, and a longer memory, or none (which keeps
everything, its furniture too), grows that history for its first 1,000 years. It is measured in lockstep: two worlds
of one seed at 240 x 135 grown a year at a time, their random streams held against each other after every phase of the
year and a print of every living person, realm and town at each year's end. On the whole of rules 46, 27 such runs and
no parting: 200 years against 1,000 for 1,300 years on each of seeds 1 to 12 and for 3,000 on seeds 1, 4 and 6; 200
against none for 1,000 years on seeds 1 to 8; 500 against 200 for 1,300 (seed 1) and 500 against 1,000 for 2,000 (seed
2); 5,000 against none for 1,300 (seed 4) and for 2,000 (seed 1). The probe that ran them walks the year phase by
phase and is not in the tree; `examples/memory.rs` is the same lockstep by the year.

Two of the keeping rules were first written so that they could lapse and return, and the lockstep on the whole of
rules 46 found one of them: the maker, the enchanter and the last bearer of a thing were kept while it lay in a market
or a treasury, where they are read. In seed 1 an enchanter died in year 206; a warhammer of theirs went out in heroes'
hands and came back to a treasury in 426. A memory of 200 had let the enchanter go the year before; a memory of 1,000
still had them, and kept them whenever the hammer lay in a treasury. In year 1240 they still named the town they were
born in, long fallen, whose place the other world gave to a new town. They are kept now wherever the thing lies in the
world's keeping, a hand, a market, a treasury, a ruin, a hoard, a legend or a curse, and the maker of a lost work is
kept until the world lets the work go, since a lost work is found again when its ruin is cleared.

One record went by the wrong year, and it took twelve seeds to find where five had not. Seed 6's Nephemnon, the
Unmaker, risen before year 275, sank back into slumber in 456. The forgetting of 475 let its record go under a memory
of 200 years, because the record was dated by the rising. In 494 a maker had that slumber to tell of under a memory of
1,000 years and nothing to tell of under one of 200: the one world drew for its subject, the other took its ruler's
likeness without a draw, and the two were apart from there.

Left open. `dynasty::primo_heir` climbs and descends a line with no depth limit, so the four generations kept cover
the climb and not every descent. One called back from the dead, which a working can do sixty years on and more,
brings their forebears and nearest kin back among those kept, and a memory of 200 may have let some go. Two readers in
`game/src/books.rs` (a house's tenure, and a book's list of the dead) read whoever is remembered, so a book may differ
where the world does not. Memories under the settings' least of 200 years, which only `State::memory_years` can set,
still part (40 against 1,000 in years 327 to 355, in `works::subject_for`).

**The game's side.**
- **Nothing is written through a link, and a file is whole or as it was** (`files.rs`). The record, the snapshot, the
  books, the maps, the numbers and the seats were written straight over their names, so a write cut short left half
  a file, and a name that was a link to a file elsewhere had that file written over. **Now** a whole file is written
  new beside its name and moved over it, which replaces a link and never follows one; a file that only grows (the
  chronicle between rewrites, a seat's journal and log) is not opened through a link, and on Unix the file opened is
  checked to be the one named; a folder that is a link takes nothing. A chronicle whose name has become a link is
  written afresh in its place. A fresh start removes what a cut-short write left beside a file, and leaves a linked
  `maps` folder alone.
- **A founding that cannot be written leaves the folder as it was.** The record is written last, and when any of it
  fails everything written for the world is taken out again, a land of the player's own that was set aside is put
  back under its name, and the refusal names the folder.
- **A record that cannot be written is told.** `Session::save` passed a failed write over: on a full disk the years
  ran on and nothing said the record had stopped following them. **Now** the reason is kept until a write succeeds,
  the end of a run of years says it in place of "the books and the map are written", and `ageforge run` ends in
  failure.
- **`ageforge verify` says what is wrong with a damaged world**: a `meta.json` that cannot be read or is not a
  world's, a step of the record it cannot read (before the snapshot is judged), a world with no snapshot.
- **A world's name is shown plain.** A record is a file anyone may have written, and its name went to the screen and
  into the chronicle's title as it stood. Control characters in it are now shown as their escapes.
- **Small things:** a regent who has died is not shown on the realm's page (the rules keep one when no grown
  successor is to be had); a filled box of a form keeps its name on its border (a bare "1" and "120" said nothing of
  what they were); a measure of nothing is written `0.0`, where an empty sum was written `-0.0`.

**Tests that rested on a seed now look, or build.** Each of these had chosen a world in which the thing it proves
happened, and the fixes above moved the worlds: the test then failed with nothing wrong in the rule. None rests on one
world now.
- A question asked back (`tests/talk.rs`): the pair's sitting had closed in the chosen world, and the test put its
  question to a closed sitting. It looks over twelve worlds, asks only while the two still sit, and proves its three
  answers each where a sitting lasts for it.
- Friendship (`tests/hands.rs`): it was read after forty years of courting, by when the friends had parted. It is read
  in the year it is won, on both sides.
- A charter won (`titles.rs`): a duchy of the chosen realm was restless, and a restless duchy seeks independence (rules
  31), not liberty. The fixture calms the realm's duchies, as it already settled the rest.
- A sickness over the sea (`tests/plague.rs`): on maps of 120 x 68 ships sail between two lands by year 250 in 15 of 96
  worlds (19 of 96 under rules 45), and in none of the 24 the test tried. It grows its worlds at 240 x 135, where two
  of the first six do within 125 years, and shuts the harbours on the same world read back, not on a second growing.
- A free commune at the cap (`tests/settings_limits.rs`): the rarest way a realm is made was waited for in 1,250 years
  of four worlds, and under these rules never came first in a year. `a_town_that_frees_itself_is_refused_at_the_cap`
  raises by hand every town of two hundred souls and more in a world's eightieth year (`State::rise`, ten times its
  people rallied) and runs each year that frees one again under the cap. It reads worlds three at a time until three
  have shown it: six under these rules, where 11 of 20 towns raised, 13 of 32, none of 25 (seed 8), 7 of 27, 11 of 17
  and 2 of 26 freed themselves and were refused at the cap. The six other ways are looked for four worlds at a time
  until each is met: eight under these rules (a duchy let go in peace came first in no year of the first four), where
  a demand for independence was refused as the first of a year 17 times, a duchy let go in peace 3, a horde breaking
  40, a realm fraying at a succession 3, the crowns divided 55 and the inheritance divided 173.
- A calamity by its share (`tests/settings_limits.rs`): a land is struck in four years of a thousand, so two worlds of
  320 years are struck twice or thrice between them, or not at all. The test runs two worlds at a time until the plain
  world has been struck and the tripled alone: the first two under these rules, struck in 1 year plain and in 4 more
  at three times. A year is run at nought only where a share struck (where
  none did, the year at nought is the plain year over again). The plain world of 300 years is no longer asked for a
  calamity of its own.
- Cloth sold far, and what fish and meat cost (`tests/herds.rs`): the first rested on seed 4's cloth going two links
  in the twenty years after its hundredth, the second on seeds 1 and 6 each. The first reads seeds 1 to 8 until one
  weaves, sells and sends its cloth two links (under these rules they send it 3, 0, 2, 4, 2, 3, 3 and 6 links, and with
  no wool at the looms none weaves). The second asks it of the middle world of six: fish is sold between towns and
  meat offered in all six, fish at 0.45 to 0.69 times its base and meat at 1.93 to 2.31.
- A granted title and a moment of weakness (unit tests in `governance.rs` and `titles.rs`): the first took seed 9's
  first realm of two towns, which holds no duchy under these rules, and whichever commoners it offered; a house is
  styled as its people style theirs, so a second grantee of another people was named otherwise. It looks over worlds
  for a realm with a town beyond its seat, a duchy and someone of no house, and makes its further grantees of the first
  one's people. The realm the second's fixture finds is a warband under these rules, whose chief was not renowned
  enough to hold all he held, a weakness of another kind than the one the test weighs: the fixture gives the ruler
  that renown, and their freedom.
- A trade entered by apprenticeship, and a monopoly's price (`tests/guilds.rs`): the seat's smiths had filled their
  places in the chosen world's own history (two apprentices to one master), and the child the test set down was
  bound by no one. The test founds the chapters anew and sends the seat's own children to the realm's next town, so
  the child set down is the only one of an age to be bound. The monopoly's fee bit in none of the four towns of seed 3
  that buy arms (where arms land cheap a fee of a quarter leaves them cheap enough that no one buys fewer): the test
  reads worlds until it bites in one, and holds in every town it reads that the fee makes arms cheaper nowhere.
- The villages a number of towns founds (`tests/settings_founding.rs`): it asked that none of them empty in ten
  years, and the crowded preset sets a hundred and fifty-three down, one of them (seed 3's Aldgate) in a wyvern's
  range on land that feeds five in six of it. It stood at 17 people in year 9 under rules 45 and is abandoned in year
  10 under rules 46. The test now asks that three in four stand, as before, and that no more than one in fifty empty,
  which is none in a world of fewer.
- A world held to its limits, saved and read back (`tests/settings_limits.rs`): the round trip is now held in every
  world tried, and the world that shows the cap acting on both sides of the save is looked for. Seed 3 stays at its
  cap from its 35th year to its 60th under these rules and makes no realm; the sixth world tried (seed 6) refuses a
  realm before the save, is full for 13 years after it and makes one once it has room.

**Proved.**
- One history (`tests/memory.rs`): `a_world_grows_the_same_whatever_it_forgets` grows seeds 1 and 4 at 120 x 68 under
  a memory of 200 years and under none, 260 years in lockstep, and holds the dice, the living and who they are, every
  realm's ruler, gold and treasury and every town's people in each year. Until rules 46 seed 1 parted in year 251 and
  seed 4 in 217. Three more hold the rules it rests on: the place of a fallen town, the dead a thing or a work names,
  and a calamity's record. `examples/memory.rs` is the lockstep by the year for any seeds, size, span and pair of
  memories; given a memory under the least a player can set it tells of the parting (40 against 1,000 at 120 x 68:
  seed 4's dice in year 432, and seed 6's realms and towns in 398 with the dice still as one).
- 40 new tests: 29 in the core (12 beside the rules they hold, in `dynasty.rs`, `governance.rs` and `titles.rs`, and 17
  in `tests/`: memory 4, guilds 3, risings 3, trade 2, and one each for the acts, the presets, the limits, the
  spellbook and the stores) and 11 in the game's units (the session 5, the files 4, the books 1, the stats 1).

**Rules 46; replay.** The golden world (seed 3, 40 years at 120 x 68) grows differently and is stored again, as are
the books on record. The snapshot's lists are as they were (format 36): a world saved under rules 45 opens from its
snapshot and grows on under rules 46, and its past stays as it was written.

## Built in Rust only

Systems added after the port live only in the Rust world; the Python engine has no counterpart to check them against.

- `lives.rs`: origins, ambitions and life stories.
- `mind.rs` and `minds.rs` (rules 3): the guilds' Q-networks, the houses' doctrines and the peoples' ambition
  minds. They draw only on `State::mind_rng`, a generator of their own, so the size of a network never reshuffles
  the rest of a world: the networks' first weights, every change to a house's mind, and a guild's choice to try a
  deed at random. Two choices beside the networks still draw on the world's `rng`, as they did before there were
  networks: picking an ambition from the weights a people's mind gives (`lives::choose_ambition`) and a guild's
  pick of a skill branch (`heroes::pick_branch`). A house mind's policy weights are pulled 0.6% towards zero at each
  change, so a long line of minds keeps its spread instead of walking out to doctrines pinned at the ends of their
  range. An ambition not yet
  reached counts as unmet when its holder dies, and glory is reached at 400 renown (it was 1,500, which almost no one
  ever had). A lesson is taught on what the choice saw (kept on the character as `ambition_seen`); an ambition held
  at its floor can still be lifted, each step is clipped, and each lesson pulls the mind 0.2% back towards its seeded
  table, so the easiest ambition leads (21-42% of choices over 2,000 years) without crowding out the rest.
- `explain.rs`: any mind told in words. `State::explain(MindOf::House(h))` and its five siblings (`Realm`, `Guild`,
  `Hero`, `People`, `Person`) answer with an `Explanation`: what the mind sees, its leanings strongest first, what
  it chose, why, and what it has learnt. A reason is found by asking the network again with one thing it sees put
  back to the ordinary. The module only reads: it takes no `&mut`, draws on neither generator, and the snapshot of
  a world is the same bytes before and after (`tests/world.rs`). The numbers a house's leaning moves (the bars for
  relief, tax relief and thrift, the weight of forced loans, the chances of war and peace) are constants in
  `minds.rs`, read by `stewardship.rs` and `war.rs` and told by `explain.rs`, so what a player is told is what the
  rules do. Field names of `Mlp`, `HouseMind`, `AmbitionMind` and `HeroGuild` are part of the snapshot layout and
  are not to be renamed without raising `SNAPSHOT_FORMAT`.
- Crown finance (rules 3): a default is a settlement that leaves half the debt and costs the towns' coin, the
  lenders remember for 25 years, austerity strips the court and pays off regiments, a crisis surtax compounds, and
  monuments, indemnities and dragon tribute are bounded by credit. The Python twin keeps the old rules.
- Magic tiers (rules 3): a tier gained by levelling, a gift or an item is recorded (the port had dropped the check
  on level-up), and the magic gate asks talent 4.5, 5 and 6 at levels 22, 27 and 27 for the fourth, fifth and sixth
  tiers. The Python twin has the same change.
- Great pandemics (rules 3): at most one in 300 years (it was 120), so about one in 550, against the record of one in
  500-800 years in a region. The Python twin has the same change.
- `works.rs`: art, books, heirlooms and monuments, made only by the `artistic` (a new ordinary gene, 1.5% of births).
- Housing and food strain (`economy.rs`): houses decay and are built only as fast as a town's builders, wealth and
  timber or stone allow; crowding lowers births, raises deaths and drives people out; a harvest loses its seed grain
  (yields of three to four and a half to one, by field rotation) and the share eaten by beasts, rats and mould before
  anyone eats, and fertility follows what is eaten. Over 300 to 400 years on 3 seeds the world ends a third to a half as populous,
  with famines in their historical range (8-11 killing over 1,000).
- Settlement (rules 5, `economy.rs`): a town harvests no more than 1.15 times what its people eat (`Town.land_food`
  keeps the whole harvest its land could give), and births and deaths follow what is eaten, granary included. A seat
  takes 15% of its realm's grain on its landmass into its own store (`Town.seat_grain`). The greatest town of each
  landmass, once it holds 3,000, is its grain market and buys up to half the other towns' spare grain, as much as it
  needs. Past 2,000 people a town's deaths rise by 30% for each e-fold of its size (the urban graveyard), so great towns
  grow by people coming in: each year the young leave lean towns
  for better-fed ones in reach, for their seat while it has bread, and for the market. New towns hive off where land is
  short, at least five tiles from another, and before the first year each seat sends its people out to villages about it
  until no town of it is large. On 12 seeds over 300 years
  every median sits in its historical range: growth 0.37-0.57% a year, food per head 0.985, 4.9% of people in towns of
  over 10,000. The Python twin keeps the old rules, so the reference check reports these measures as changed.

- Markets (`goods.rs`, `trade.rs`; rules 5 still, snapshot format 3): every living town is a market for 27 goods
  (`goods::GOODS`: a table of this crate's own, not generated from the Python data). Each year a seller asks its
  price, word of what a good would cost landed is told four times along the open roads, quays and sea lanes, and
  each town short of a good buys from the cheapest seller it has heard of, up to eight links away, over two
  seasons. A seller is priced on its own want and the want of every town that sent to it, and prices move a third
  of the way to the year's each year. **The markets are dark:** they are called from `town_year` after the realm's
  carts and before the towns eat, they draw no random number and they write only `State.trade`, so the golden
  fingerprint did not move and the rules version did not rise. Each effect on the world is a rules version of its
  own: money came first (rules 10, above), then strategic supply (rules 12), then food (rules 13), then the
  chronicle (rules 14, words only), then comforts and materials (rules 15), then merchant houses and trade leagues
  (rules 16), then lots and the gods' market acts (rules 17), then plague along the lanes (rules 18), then coin
  (rules 19).
  Trade is built in Rust only, by the operator's decision of 3 December 2026: the Python twin has no markets and
  is not to be given them, so the reference check has nothing to set these beside.

## Python bugs found while porting

The Rust world fixed these in rules 3; the Python reference still has them, so its numbers for them are the old
behaviour.

- **Fixed in Rust:** **starting relations are indexed by realm, not by people** (`world.Realm.__init__`): `relation` is seeded
  from `BASE_REL` (people against people) as a 4x4 table, but every table of war and peace is indexed by realm
  id. So realms 0-3 start with the Human/Elf/Dwarf/Orc relations whatever their peoples are, and every later
  tribe starts at 0 with everyone. The intent is plainly per people: seed `relation[a][b]` from
  `BASE_REL[people(a)][people(b)]` for every pair of realms.
- **Fixed:** `dynasty.dynasty_year` crashed (`KeyError: None` in `council`) when a ruler died in a plot and the
  crown passed to someone already ruling elsewhere: the second `succeed` call lacked the extinct check the first
  one has. Found on seed 3 near year 200.
- **Fixed in Rust:** **diplomacy pairs every realm only with realms 0-3** (`world.Realm.diplomacy`): the inner loop is
  `for j in range(i + 1, 4)`, so relations drift, border wars break out and wars end by weariness only between the
  first four realm ids and the rest; every other pair reaches war only through `statecraft.ambitions_year`. It
  should be `range(i + 1, self.npol)`.
- **Fixed in Rust:** **dead code in factions** (`titles.factions_year`): the faction's strength is scaled by its leader's martial
  skill and by how long its grievances have hardened, but only after `ratio` is computed, and `fp` is never read
  again, so neither has any effect. Rust now scales before the ratio.

### Fighters' strength by rank, dragons that weigh a foe, and the lines no disease touches (rules 44, 0.44.0, snapshot format 35)

Staging the New World presets (`presets/scenarios/overlord-new-world.json`) for a thousand years showed three faults in
the first 111 years (`research/2026-12-09-new-world-1000/`).

**A fighter of the hundredth level rated as one ordinary dragon.** A caster's strength (`cr`) is 12 times 1.9 to the
power of their tier; a fighter's was twice their fighting levels and prowess to the power 1.2. Inside the world's own
levels (none past 38, tiers 4 to 6) the two kept pace, and the world was calibrated there; past them the caster ran
away. Albedo (level 100, all arms) rated 7,092 and Shalltear Bloodfallen 8,861, against Ainz Ooal Gown's 395,757 and
under Fluder Paradyne's 7,242 (a caster of the fortieth level); the Platinum Dragon Lord rated 5,878, as one adult dragon
(an adult's guard is 2,700 to 10,500, an elder's 13,500 to 63,000). He drove an elder off with a band in year 6, and it
came back for him alone in year 50 and hunted him down.

**Now a fighter's arts grow by rank as a caster's spells grow by tier** (`power.rs`):
- `martial_tier` mirrors `tier`: the levels of each calling counted by how much it fights (at most one each), nine to a
  rank, within the martial gate (`power_gate(c, true)`: three to six by the world's own measure, ten for one made by
  the gods' hand);
- a fighter's arts are 12 times 1.9 to the power of that rank, times their most martial calling's weight, as a caster's
  magic is; their strength is the greater of their raw might and their arts. Inside the world's levels raw might is the
  greater (a level-38 warrior: 372 against 219), so its people fight as they did. At the hundredth level Albedo rates
  about 103,000, Shalltear 146,000 and the Conqueror 209,000, among the casters (91,000 to 1,000,000 by their gear).

**A dragon hunted one stronger than itself.** A grudge come due sent a dragon back to the town it blamed, and after
the one who hurt it, whatever their strength. **Now a dragon weighs them first** (`dragons.rs`): while the one it holds
to blame lives on its land and would outmatch it (their strength above its guard), it keeps its grudge and its
distance, and weighs them again in ten years.

**The year's death roll never asked what a being was.** `RACES` names what each line of beings from beyond the world is
immune to, and the siege camp's flux already spared a commander whose line no disease touches; the yearly roll did not.
It also scaled age by the line's span (a human's 75 years over the line's), and an ageless line is given a span of a
million years, so a grown demon, lich or succubus stood in its first year for ever and took an infant's chance of death
(0.045 a year, more in poor health), named illness. Three of the Six Great Gods died "of illness" within eleven years of
being set down: Surshana, a lich, at 111; the God of Fire, one of the elemental-born (a span of 3,000 years), at 501;
Kikotenshin Nekonyan, one of the fae-born, at 505. Every one of their lines is immune to disease. **Now** (`dynasty.rs`):
- a being whose line is immune to disease dies of no sickness (in infancy, in childhood or of illness): only old age
  ends them, and an ageless line not even that;
- a grown person is past the perils of the cradle whatever their line's span: their scaled age is at least the first
  stretch's five years, so a grown succubus (ageless, and not immune) takes the young's hazard (0.011), not an infant's.
  Of the world's own peoples only elves of long-lived or elder blood (spans of 780 and 1,800 years, grown at 50) stood
  there, until 52 or 120; they are spared it too.

Strength still does not weigh on fortune (rules 27).

**The presets.** Four were older than their line lives and would have died of their years in the first one they were
seated: Fluder Paradyne and Rigrit Bers Caurau are over two hundred in the story, so they carry elder blood (the
world's one way past a human span, three times as long); the scenario stages Fluder at year 550 aged 100, so that he is
250 when Nazarick comes in 700, as the Nazarick-era files have him; the Beast-Lord (the werebeasts live 300 years) is 100,
not 500; Cocytus (the hive-kin, 300) is 200, not 350. The presets named the Platinum Dragon Lord's line "the dragons",
which the world had none of, and he was set down among the dragon-blooded (dragon-kin of a 1,500-year span, not immune
to disease) and died of illness in year 23 of the second run. He is now of a new line, **the true dragons**: the eldest
of dragons, ageless, immune to disease, mind and poison, whose calling is Dragon-blooded (as the world's own dragons,
which never sicken). He is of the hundredth level, with that calling (10), and his arms reach the tenth rank (he rates
above the strongest elder an ordinary dragon can be). A played person of a racial line is told the line they are of
(`agency::hand_view`: "of the liches"), not the people they were set down among ("of the Humans"). `core/tests/presets.rs` holds every
design within its line's span, and the presets' fighters of the hundredth level at the tenth rank, above that elder and
among the casters.

**Judged** on the twelve plain seeds (480 x 270, 300 years) against rules 43, with rules 43 nudged once as the measure
of chance: rules 44 moves fewer medians than the nudge does (97 of 251 by more than 5% against 131, and 27 by more than
25% against 43). Infant deaths are 26.5% of births (26.7% under rules 43), the mean age at death of those reaching 20 is
47.4 (47.4), dragons came back for a grudge 14 times (17; nudged, 13) and hunted down the one they blamed 6 times (6; 2).

**Rules 44; replay.** The golden world and its books are as they were (seed 3 holds no god-made being, no fighter past
the world's levels and no dragon whose grudge falls on one stronger than it); only the version moves. A world that
holds any of them replays to a different history from then.

### Deaths and the strong (rules 27, 0.27.0)

**A killing deed never looked at whom it killed.** An execution for a plot, a purge, the watch's gallows, a deposing,
bounty hunters and the gallows of a crushed rising were each a roll that ended a life whatever its strength; a
commander's death in battle, a sinking flagship and a lost succession war were fixed chances. Only fights (monsters,
duels, battles' hit points, the shinobi's needle) weighed strength. An agent played an elven archmage of the tenth
circle (combat rating 121,068, against a crown's force near 1,500) and she was executed in her 47th year for a plot she
never made: plots were attributed by nature to every famous ambitious courtier, played people included
(`research/2026-12-07-ithriel/`).

**Now every killing deed weighs the victim's strength against the force sent** (`fates.rs`). The chance of coming
through is the strength ratio squared over one more:
- an arrest for death sends the crown's force (`crown_force`: 250 retainers, 40 for each measure of the army, and the
  marshal's own rating); the victim submits, flees (their strength doubled) or fights, and one who flees goes into
  exile in another realm, giving up their council seat, duchies and lordships; one who fights free stays and the ruler
  loses face; a deposed ruler who comes through keeps only their life (`come_for`);
- an attempt in the dark (a plotter, a regent, the Quiet Hand) weighs the victim against the killer's strength times
  twelve (`attempt_on`); the shinobi's needle already weighed strength and is unchanged;
- a death in the field (a commander, a ruler leading the host, a succession war's loser, an admiral, a shinobi on a
  mission) is divided by one plus the square of the strength over 500 (`peril`).

Unplayed people answer by temperament: the brave and the wrathful fight; the craven, the paranoid and the ambitious
flee; the rest submit. A played person answers as their hand says (the order `stance`) and plots only by choice (the
order `plot`). Fortune (age, illness, childbirth, plague, storms, curses) is unchanged.

### The spymaster's own plot, and a played person's offices (rules 28, 0.28.0)

**A spymaster could uncover their own plot.** `dynasty::plots` counted every famous or royal courtier who was
ambitious, held a grudge or disliked the ruler as a plotter, the spymaster included, and then let the spymaster
uncover any plotter, themselves included: "Ithriel, spymaster of the Sylvan Court of Yseorien, uncovers a plot;
Ithriel is put to death." The ruler then spared or executed them. The agent playing Ithriel was seated as spymaster in
203 without being told (a played person's view carried no offices), "uncovered" her own plot in 223 (spared on a hook)
and in 247 (executed), and read both as the work of a namesake.

**Now a spymaster does not uncover their own plot**; they may still plot, and murder, like anyone. Leaving them out
of the plotters altogether was measured first and cut the rulers murdered by a tenth (judged on twelve paired seeds:
`research/2026-12-07-ithriel/rules-28-judgement/`). A played person's view now carries the seats they hold at a court
and the offices they have held (`agency::hand_view`, `offices`), and an immersive dispatch says them.

### Acts of the played (snapshot format 17; no rules change)

A played person had a handful of standing orders: a hero's deed, a ruler's leanings, war and peace, an ambition, a
stance and a plot. Everything else in their life happened to them. `acts.rs` gives them their own hands: 28 acts
through the world's own rules. They can befriend, court, marry, teach, slander, duel or murder (opinion, love,
marriage, the odds of strength, a realm's justice), and travel, donate, build or fund (towns, buildings, treasuries).
They can ask for or give up a council seat, take the town they live in (a new realm), or rise for the throne (the
world's own succession war). They can write works that are copied and read (`works`), study until a breakthrough
deepens their gift, forge, enchant, and buy, steal or win a named relic. A hero can hunt a named beast or delve a
named ruin, and anyone can change their faith. A year holds three acts; writing and study run on through the years
(`hands_year`). `hand_view` carries `around`: the people they know, beasts, ruins, relics, the market, towns, faiths,
the council, their works and undertaking, the source of what acts are about. A world nobody plays never reaches
the module: the golden fingerprint is unchanged. The hand's new fields and `Pursuit` raise the snapshot to format 17.

### The spellbook (snapshot format 18; no rules change)

Magic had tiers, schools, eleven spell names a school (for "the first cast in the history of the world") and its
strength in a fight. `spells.rs` gives it a catalogue and effects, after the research in
`research/2026-12-07-tiered-magic/`.

**The catalogue.** 2,126 spells, the world's own, built from 86 kinds of effect. Each kind has its own tier range
(cantrip to the tenth circle, and workings beyond the circles), the schools that hold it and what it is cast on. It is
crossed with the schools' elements and named in each school's own words.

**Knowing and paying.** A caster knows about three spells a level, ten for each measure of talent and thirty more for
a genius: the strongest of each kind first. A year's mana grows with level, talent and circle, and a spell costs the
square of its tier. Six enhancements multiply the cost. Workings beyond the circles cost years of life and come again
after seven years.

**Effects.** Each lands where the world keeps what it changes:
- harm, death and drain, through the odds of strength;
- conditions and dooms, as marks;
- boons that change strength in every fight (`fates`, the acts);
- wards against death that turn any death once;
- healing and restoration;
- revival (at the cost of a tenth of the raised's levels) and resurrection;
- summons and lasting undead as companions;
- teleports and gates;
- scrying of people, places and things, the reading of minds, and foresight;
- charm, domination and the altering of memory;
- wards, walls, veils, sanctuary and null fields on towns (their guard in raids);
- dispelling, stopped time and hastened work;
- rain, fertility, blight, earthquakes and fire from the sky;
- food and fortresses;
- the sealing of beasts;
- the workings on a realm's wars and towns.

Hostile workings may be traced to their caster, and the realm's justice follows.

**Who casts.** Played casters cast with the `cast` act and learn with `learn`. A world where no one casts holds no
marks and is unchanged (golden fingerprint as before). Snapshot format 18 (`State::spell_marks`; `Hand`: mana, learnt
spells, the last working beyond the circles).

### Callings and the racial lines of beings from beyond (no rules change)

Thirty-six classes beyond the world's first twenty (`callings_table.rs`, generated from `tools/gen_callings.py`):
- **Basic callings,** up to 15 levels: Sentinel, Duelist, Berserker, Lancer, Elementalist, Enchanter, Oracle,
  Geomancer, Hexer, Medium, Monk, Bard, Beastmaster, Assassin, Alchemist, Artificer, Scribe, Commander.
- **Advanced,** up to 10: Templar, Inquisitor, Stormcaller, Pyromancer, Chronomancer, Diviner, Illusionist, Soulbinder,
  Gravewarden, Warden, Spellsword, Runecarver, Plaguelord.
- **Rare,** up to 5: Starcaller, Dawnbringer, Worldsinger, Thousand-Hands, Kingbreaker, Lorekeeper.
- **Racial callings** for ten lines of beings from beyond the world: the restless dead (Barrow-Wight, Grave Lord,
  Hollow King), the night-blooded, fiends, angels, oozes, hive-folk, elementals, dragon-kin, the fae and living
  engines.

Each calling has branches of perks and a capstone like every class, and asks conditions drawn from the world's facts.
The world's own people never draw a calling by birth or rise into one by themselves, so a world nobody plays is
unchanged. A played person takes one up with `train`; a made character may be designed with them, each within its
rank's levels.

A being from beyond the world carries its line (`Character::marks`), is immune to some workings and open to others
(`spells` reads it), and the restless dead are undead. Made characters shed the branches and capstones of the
classes chance gave them on the way to their designed level (found in the Vaelith run).

**More racial lines (same change set as the wanderer presets).** The liches (Lich-born, Archlich, Lich-Emperor), the
vampires (Vampire, Vampire Lord, Elder Vampire), the demons (Demon, Greater Demon, Arch-Fiend), the succubi, the dark
elves, the hungry dead (ghouls), the wraiths, the doppelgangers, the werebeasts, the gargoyles and the arachne. Each
has its immunities and weaknesses; a line's immunity to a named working (the dark elves' to enchanted sleep) is read
by the spellbook too. Eight wanderer presets play them.

### Talk and requests (snapshot format 21; no rules change)

A played person can now hold a conversation (`talk.rs`). Conversations and requests are Rust-only systems, built on
the state the port already carries.

**The grammar.** What people say is composed from a grammar of authored fragments (`core/data/talk/*.talk`):
- **Sections.** Each symbol holds sections under a header with criteria. Criteria cover the speaker's traits,
  station, people, mood, age and calling, how they stand to the listener, and the topic's own facts. A section with
  more criteria is preferred over a plainer one when both fit.
- **Slots.** Fragments fill slots from the world: the beast's name, the ruin's guardian, the ruler, the war's foe.
- **Choice.** Each pick hashes the speaker, listener, topic, year and the number of times the topic has come up
  between them, so a conversation replays exactly and a topic raised again reads differently. Text draws nothing from
  the world's dice.
- **Census.** `Grammar::census` counts the fragments and the distinct lines they compose. The test
  `talk::many_distinct_lines_are_said_in_a_living_world` counts the lines actually said to real people in a grown
  world. `tools/talk_check.py` checks a grammar file against the authoring rules. `tools/gen_talk_core.py` writes
  `core.talk`, which says how each topic composes its fragments.

**Conversations** (`talk`, a free act; eight a year):
- **Topics.** Forty-four, each read from the world's facts; one the speaker does not know is answered with a
  referral to someone who would. The spymaster knows plots, the marshal war, the loremaster ruins, the court mage
  magic, a hero beasts and relics, a merchant trade.
- **Approaches.** Persuade, reason, inspire, deceive, probe, intimidate, flatter, comfort and threaten are speech
  checks (`dialogue::speech_checks_for`). Bribe is paid in gold. A win moves the speaker's heart. On their own topics
  it also draws out a hidden fact (where a beast lairs, what guards a ruin, who bears a relic, who plots), which is
  kept in `Hand::known`.

**Requests** (`requests.rs`, `State::requests`):
- **Needs.** People ask for help with needs read from the world. There are seventeen kinds, after Doran and
  Parberry's motivations.
- **Terms.** A request is offered on terms; it can be accepted, declined or haggled (a persuasion check).
- **Settlement.** Each taken request carries a marker and a deadline, and the world settles it. Acts settle it
  through the requests hooks in `acts::act`, deeds through `requests_year`, and the state of the world through
  `check_requests`.
- **Return.** The one who asked pays on return, from their own purse or their realm's. They remember it, and their
  friends hear of it. They may send the taker on to a friend with a trouble.
- **Failure.** A request not done by its deadline fails and is remembered; one whose asker or target is gone is void.

**Golden world unchanged.** A world without played persons holds no requests and no talk, and the golden
fingerprint is as before. Snapshot format 21 adds `State::requests` and the `Hand` fields `talks_year`,
`talks_used`, `talked`, `hooks` and `known`.

### Living conversations (snapshot format 22; no rules change)

Talk grew from one exchange to a conversation, read the player's own words, met the townsfolk, and gave people
varied troubles. All of it is Rust-only, and none of it draws on the world's dice except the speech checks that were
there before.

**Sittings** (`sitting.rs`, `Hand::sitting`):
- **Exchanges.** A talk with someone not already in conversation with the player opens a sitting: a greeting, and one of the year's eight
  conversations. Later talks with them go on with it at no cost, until the player takes their leave (`leave`, or
  words of farewell) or the other's patience runs out. A sitting holds at most eight exchanges.
- **Patience.** It is read from the other's opinion of the player, how close they are, their traits, mood and station.
  An exchange spends about one; rudeness, insults and threats spend more, and courtesy, thanks and talk of what is on
  their mind give some back.
- **Asking back.** At the end of an exchange the other may ask something (`ASKS`: who they are, what brings them,
  where from, news, the ruler, the faith, the war, the beast, family, their own trouble, advice, a deed of the
  player's the world knows of, a stay). The answer, in the player's next words, is read and weighed against the
  speaker's own mind (`answered`), remembered, and said back; a yes to hearing their trouble brings it out as a request.

**Hearing** (`hear.rs`, `State::hear`): the player's words are read by rule, against the world's own names.
- **Acts.** Thanks, apologies, insults, threats, praise, flirting, sympathy, promises, offers of help, questions,
  yes and no, a name given, a home named, and a deed claimed. A claim is weighed against the world: a beast still
  living was not slain by them.
- **Names.** Any name in the words, written with a capital, is looked up among the living and lately dead, towns,
  realms, beasts, ruins, relics, faiths, books and spells. The talk then turns to that very thing
  (`topic_facts_on`): the beast asked after rather than the nearest, the town or realm named (new topics `place` and
  `realm`), the person named as the speaker knows them (`subj:` kin, councillor, outlaw, stranger and more). A name
  that is nothing the speaker knows is answered as such.

**Townsfolk** (`folk.rs`): every living town has its townsfolk, 6 to 28 by the square root of its people, each with a
trade read from what the town has (a harbour, a mine, a school, poverty, famine near). Who they are is a function of
the town and the year alone. Met in conversation, one becomes a named person (`meet_folk`), made by
`make_character` from a generator of their own, with the world's dice put back as they were. They then live as the
named do. `Character::trade` holds their trade, `State::folk_met` the places taken.

**Requests:** twelve new kinds (deliver, reconcile, collect, heal, protect, learn, seek, news, offering, vouch, mourn,
dowry), each read from the world and settled by it.
- **Urgency.** It is weighed per person: a beast troubles most those it raided, those it lairs near, and those whose
  living is in the wild.
- **Raising a trouble.** One under `RAISED_AT` is asked only of friends, kin and those the speaker is warm to.
- **Signs.** The game's hint after every talk is gone. Someone with a pressing trouble may show a sign of it
  (`narr.trouble.*`), or, trusting the player, ask whether they would hear it.

**Seams.** Every line now knows the speaker's household (`fam:`), the listener's sex (`lsex:`) and a townsperson's
trade (`trade:`). `{craft}` is an activity and `{trade}` a person. `tools/talk_check.py` errors on a line that claims
what its section does not guarantee, on `a {slot}`, and on words from after the world's time.

**The table.** A program that says `"converse": true` in its orders holds a conversation there and then. The game
sends `talk` and the program answers `speak`, and each answer becomes a `talk` order in the record. The world is not
held while the program thinks.

**Golden world unchanged.** A world without played persons holds no sittings and meets no townsfolk, and the golden
fingerprint is as before. Snapshot format 22 adds `Character::trade`, `Hand::sitting` and `State::folk_met`.

### A voice, and conversations that follow their thread (snapshot format 23; no rules change)

Talk keeps the thread of a conversation, answers in one turn, weighs what is claimed, and can be given a voice: a
program that reads the player's words and says the replies in natural speech. All of it is Rust-only (and Python for
the voice program), and none of it draws on the world's dice.

**Beats** (`beats.rs`). `talk()` builds an exchange as beats: narration, the player's words, the other's lines each
with what it does (`react.*`, `answer.*`, `topic.*`, `need.*`, `ask.*`, `repair.*`, `news.*`, `farewell`...), and the
game's notes. The other's lines are said in one breath, under one name, with the notes after them. The last exchange
of each played person is kept in `Scratch::talks` (never in a snapshot) for the voice.

**The thread** (`Sitting::thread`, `sitting::Thread`):
- **Continuers.** Words that only ask the other to go on ("go on", "tell me more", "and then?", or the other's own words
  given back as a question) resume the thread. A pronoun question with nothing named ("where is it?") is about the
  thread's focus.
- **A trouble.** A request on the thread is opened out (`say.need.more.<kind>`), then pressed (`say.need.pressed`).
  "Go on" never accepts it. A request left unanswered while the talk goes elsewhere is brought back once
  (`say.thread.back`).
- **A topic.** More of it and what the speaker knows beyond (reveals), then, gone on with past that, `say.thread.done`.
- **Obligations first.** A question of theirs met with "go on" is put again once (`say.ask.again`); met so again, it
  is let go, and patience spent. To "would you hear my trouble?" a "go on" is a yes.

**One turn** (`react_to_words`). Every act of the player's words moves the heart, but the reply answers them in one
line: two acts or more together (`say.heard.multi`), else the weightiest. A closing (leave, or words of farewell) is one
line, read on the acts with it and any grudge (`heard:`, `grudge:`, `closing:`).

**Repairs** (`sitting::repair`). At most one an exchange, said first:
- a name unlike the one given this speaker before (`Hand::known_as`);
- new here and from here, both said in one sitting (`Sitting::claims`);
- a claim to come from the speaker's own town, false, to one who knows its faces (a small town, or an innkeeper,
  watchman, gravedigger, midwife, acolyte, stablehand, ferryman, beggar, lord or priest of it);
- a claim of the world (a death, a life, a war, a peace, a ruler), weighed against what the speaker would know. True
  news they did not have is remembered as news.

**Seams.**
- Deadlines are said in words (`voice::deadline_words`).
- `local:` is tagged on every line, and visitor tips are held to `local:no`.
- No line is said twice to the same ears while another is left (`Hand::heard_lines`, the last 600).
- A topic's line names something real of the world where one can be had (`talk::grounded_line`).
- An argument's appeals to what the listener cares about weigh a little on persuade, reason and inspire (at most two
  points on the check).

**The voice** (`voice.rs` in core and game; `tools/agents/voice.py`).
- **A reading** of the player's words travels in the talk order as `reading`. It is written into the record with the
  order, and merged with what the rules hear (`State::apply_reading`): names through the world's own index, acts
  filtered, every field bounded.
- **A voicing** of the plan (`State::voice_plan`) is checked (`State::check_voiced`: sums, names, the question asked
  back, length, words of another age). When it passes, it is written into the record as `["voice", {...}]` after the
  order; replay passes over that entry. The world's own words are said when there is no voice, or when it is slow,
  silent or refused.

**Rules unchanged; replay.**
- RULES_VERSION stays 29. A world without played persons holds no sittings, and the golden fingerprint is as before.
- Talk orders recorded since #70 may replay to different words, as with #72; only worlds grown since then hold any.
- A recorded reading replays exactly, for it is an input.
- Snapshot format 23 adds `Hand::heard_lines` and `Hand::known_as`, and `Sitting::said`, `thread`, `claims`, `nagged`
  and `reminded`.
