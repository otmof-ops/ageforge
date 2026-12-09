# Engineering large reproducible simulations

This family covers how long-running simulations stay fast as they age, stay identical from run to run and from machine
to machine, and show their own failures. It includes grand strategy games tuning a daily tick (Crusader Kings III,
Stellaris), lockstep games that must never diverge (Factorio, OpenTTD, Age of Empires, Realms of Ruin), databases that
test by deterministic simulation (TigerBeetle, FoundationDB), the numeric promises of Rust itself, and two standards
that touch Ageforge at its edges: GEDCOM 7 for family trees and Inspect AI for runs that seat agents. Ageforge has the
same core problem. It makes one sequential pass of about 50 phases per year (`core/src/engine.rs`, `run_years`) over
hundreds of thousands of people for centuries, and it promises that a seed plus a record of outside acts replays byte
for byte.

## The projects

### Crusader Kings III (All Under Heaven and By God Alone performance work)
Paradox Development Studio, 2020 to now. Live: By God Alone released 30 Sep 2026 (1.20 "Crozier"), Silk & Silver and
1.21 "Florin" released 17 Nov 2026, latest patch 1.21.1 in Dec 2026 ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=250&maxlength=150&feeds=steam_community_announcements)).

A dynasty game simulating thousands of characters on a daily tick. Two diaries set out how the team keeps that tick
cheap.

- **Split tick.** Each day runs a parallel "pre-update" in which nothing observable changes (AI decisions and income are
  computed independently, and appointment scoring "can be safely done in parallel on all people at once"), then a
  sequential step that applies observable changes in a deterministic order for multiplayer. The tick takes under 20 ms
  on a PC with about 20 logical cores ([Dev Diary
  187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements)).
- **Tiered frequencies.** Each day processes about a thirtieth of the people. About 550 kinds of AI action have
  frequencies set by tier, and barons try to build only every three years, which saves an estimated 0.5 to 1 ms per
  tick. The stated cost is that monthly events no longer fire at predictable times ([Dev Diary
  187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements)).
- **Fewer forgettable characters instead of a cap.** The team cut the sources of random characters who linger in courts
  and kept characters with history for longer. It roughly halved a succession candidate pool of about 4,000, and it
  removed the opinion cache because computing opinions on the fly was faster ([Dev Diary
  187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements)).
- **Regressions found by profiling.** A realm-law check rose from about 1,500 to about 850,000 calls a month and was
  fixed by restructuring the script. In a separate case, removing a funding check that ran before the monthly gate cut
  that process to a quarter of its cost. Long lists are now trimmed in batches ([By God Alone Dev Diary
  #6](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1788868800&feeds=steam_community_announcements)).
- **Measurement.** Daily 100-year runs on a 32-processor, 64 GB machine and on an 8-core, 16 GB machine, profiling of
  endgame saves, low-spec spot checks and a Script Profiler ([Dev Diary
  187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements)).
  The main metric is the average time per day over 100 years from 1066, with fixed hardware, settings and seed, measured
  on a 2012 eight-core reference machine. Overnight runs cover 600 to 1,000 years. A day costs a bit over 1.5 times more
  in the 1160s than in the 1070s ([BGA
  #6](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1788868800&feeds=steam_community_announcements)).

What they learnt: the target was relative, "not be more than marginally slower than our previous release", after early
builds measured 1.5 times the degradation of Khans of the Steppe ([Dev Diary
187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements)).
Moving a crash-prone parallel task onto one thread cost about 4% overall. Making the allocator thread-safe and reusing
objects then nearly halved the time spent in that part of the tick ([BGA
#6](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1788868800&feeds=steam_community_announcements)).

Where it meets Ageforge: Ageforge already keeps commoners as town populations (`engine.rs` sums `t.pop`), so only
thousands of characters are named. It has neither the parallel and sequential split nor tiered frequencies. On a yearly
tick, staggering work means staggering it across years, and that changes outcomes. `core/tests/budget.rs` fails a build
when growth exceeds its limit, where CK3 watches overnight runs.

### Stellaris (4.0 pop groups, 4.3 performance release)
Paradox Development Studio, 2016 to now. Live: 4.5 "Cygnus" released Sep 2026 and was patched to 4.5.4 (Nov 2026). Dev
diaries continue, with #444 in Dec 2026 ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=100&maxlength=200&feeds=steam_community_announcements)).

A space strategy game that used to simulate every pop against every job.

- **Pop groups.** Pops are grouped by species, strata, ethics and faction, and a group's size is scaled so that 100
  units equal one old pop. Jobs are filled from Workforce and production is computed once per planet. The worked example
  gives 612 alloys a month, the same as the old system. "Our primary desire with these changes is to improve late-game
  performance" ([Dev Diary
  #370](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1739448100&feeds=steam_community_announcements),
  Feb 2025).
- **Fractions, not splits.** Announced for the 4.3 open beta: groups are no longer split by ethics or faction, and
  `pop_ethic_percentage` records the shares instead. This "dramatically reduces the number of pop groups in the late
  game". The change broke saves ([Dev Diary
  #411](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1772107300&feeds=steam_community_announcements),
  26 Feb 2026).
- **Code work and measurement.** Modifiers are now recalculated on pulses. Economic threading tracks dependencies, and
  modifier threading reuses memory, which made the experimental branch about 4% faster. The method uses
  `-gamestatetimer` (a tab-separated log, filtered to seconds per year), incremental saves, `-loadrandomseed`, fixed
  settings and a named machine. 3.14 started at 30.52 s per year and 4.3 at 11.54 s. 4.3 slowed to 30.52 s only by 2269,
  when 3.14 was at 44.63 s ([Dev Diary
  #410](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1770292900&feeds=steam_community_announcements)).

What they learnt: 3.14 "had hit the limits on how far we could go with optimization". The model change (pop groups,
fewer ships) made further gains possible, alongside the code work. Version differences prevent direct comparison of
runs, and the fixed seed only reduces divergence ([Dev Diary
#410](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1770292900&feeds=steam_community_announcements)).

Where it meets Ageforge: Ageforge started with the aggregate representation Stellaris moved to in 2025 (lower, middle
and upper classes per town). If towns gain sub-cohorts such as faith or culture, the lesson from #411 is to keep shares
inside one record. `engine.rs` already times every phase into `State.phase_times`, but nothing in `game/src` reads it,
and `snapshot.rs` writes it into the snapshot, so wall-clock numbers there may make two snapshots of the same world
differ. Ageforge has no published per-year timing log.

### Factorio (optimisation and desync write-ups)
Wube Software. Live (2.0 and Space Age).

A factory game run in deterministic lockstep: every peer simulates every tick, and any divergence is a desync.

- **Deferred side effects.** Belts were multithreaded by grouping transport lines that never interact. Threads queue
  wake-ups for inserters, and the main thread applies the queue in a fixed order, which keeps the game deterministic.
  Belt time in megabases fell from 4 ms to 1.6 ms ([FFF #364](https://factorio.com/blog/post/fff-364)).
- **Threading only what reads.** Combinators were threaded because they only read data (131 s to about 8.2 s). The
  selector combinator was the exception to "relatively easy", because under threading it could no longer use a global
  random generator. Threading electric networks was rejected: the work was memory-bound, so time fell only from 0.5 ms
  to 0.39 ms while CPU use rose from 0.5% to 15%. Idle roboports switch off, cutting a test save from 1 ms to 0.025 ms
  per tick ([FFF #421](https://factorio.com/blog/post/fff-421)).
- **Tools.** `--benchmark` with `--benchmark-verbose` gives per-tick nanoseconds per update category ([command line
  parameters](https://wiki.factorio.com/Command_line_parameters)). Heavy mode saves and loads every tick and compares
  the two states. A desync report carries both the client's and the server's world, and the difference only points where
  to look ([Desynchronization](https://wiki.factorio.com/Desynchronization)).
- **Two desync hunts.** In one, the Lua serialiser wrote a nil placeholder, which deleted a key and changed iteration
  order after a load. In another, a group's speed cache was not saved and was recomputed differently on load. The fix
  was for units to notify their group, because removing the code that exposed the bug "would only treat the symptom"
  ([FFF-340](https://factorio.com/blog/post/fff-340)). A chunk-generation desync that depended on core count had lain
  dormant since July 2017. It needed four conditions to meet and was reproduced on one machine by "pretending I had less
  CPU cores than I did". Local reproduction is put at 90 to 95% of bug-fixing time
  ([FFF-415](https://factorio.com/blog/post/fff-415)).

Where it meets Ageforge: `snapshot.rs` writes hashed collections in key order and refuses to compile a struct field
missing from its list, which rules out the FFF-340 class. The core has no threads, so the FFF-415 class cannot occur
today. It would become possible if speed work adds threads. Ageforge reopens a world every 10 years in its snapshot test
but does not do Factorio's every-step form.

### Veloren rtsim
Veloren contributors, rewrite active 2023 to now. Active, data format version 11.

The low-resolution simulation of an open-source Rust voxel RPG. It keeps NPCs, factions, sites and the economy running
where no player is near.

- Each NPC is either Loaded or Simulated. Simulated NPCs move in straight lines, and their queued actions are discarded
  ("TODO: simulate important NPC actions (like attacking)")
  ([simulate_npcs.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/rule/simulate_npcs.rs)).
- Distant entities get throttled tick rates. Eight rules bind handlers to events over "simple tables mapping object IDs
  to the flat data structures they point to"
  ([lib.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/lib.rs)).
- State is versioned MessagePack. The version is raised only to force a hard purge, and a mismatched load returns the
  old data in an error rather than migrating it
  ([data/mod.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/data/mod.rs)).

Where it meets Ageforge: Veloren uses the same language and the same flat id-indexed tables as `people.rs` and
`roll.rs`. Ageforge is ahead on saves, because its snapshot reads older layouts where rtsim throws history away.

### Data-Oriented Design (book)
Richard Fabian, online edition dated 2018-10-08. Free reduced edition.

- **Existential processing.** Table membership replaces flags such as isDead, so an update visits only the rows that
  exist ([chapter 4](https://www.dataorienteddesign.com/dodbook/node4.html)).
- **Collective level of detail and mementos.** A group entity implies its members, and the book claims this cuts
  workload "by an order of magnitude". An entity that drops in detail leaves a small, lossy memento. A just-in-time
  memento stores nothing and regenerates details from a seed unique to the entity ([chapter
  6](https://www.dataorienteddesign.com/dodbook/node6.html)).

The chapter argues that a lossy record is enough: it suffices to note roughly what fraction of the windows were broken
([chapter 6](https://www.dataorienteddesign.com/dodbook/node6.html)). Where it meets Ageforge: `State.living` is already
existential processing for people. Towns are still filtered by an `alive` flag on each pass. A forgotten person reads as
one blank shade (`roll.rs`), which is a memento with no content.

### OpenTTD desync debugging
OpenTTD developers, 2004 to now. Active.

A joining client gets a savegame and then only commands, stamped to network frames. The server periodically sends the
game's random generator state as a checksum. One desync "was only noticed by the checksum after 20 game years". `-d
desync=2` recomputes caches every tick and logs any difference. `desync=3` also writes periodic saves, so a replay can
be bisected between the last save that replays cleanly and the first that fails. The doc names three causes: a savegame
that does not describe the whole state; non-deterministic behaviour, through a cache mismatch or undefined behaviour
such as sorting with equal keys; and state changed where it should not be
([desync.md](https://github.com/OpenTTD/OpenTTD/blob/master/docs/desync.md)).

Where it meets Ageforge: `ageforge verify` compares every byte, which is stronger than a checksum, but like OpenTTD it
says only that two worlds differ, not where.

### Age of Empires: 1500 Archers on a 28.8
Paul Bettner and Mark Terrano, Ensemble Studios, GDC 2001. Classic postmortem.

The team checksummed "the world, the objects, the pathfinding, targeting and every other system". The code path had to
match on every machine. Things inside the simulation that needed to be random without changing it (random terrain
sounds) were handled by saving the generator and re-seeding it with the last random number. For RTS3, sync macros tagged
by system recorded every random call with a description, `__FILE__` and `__LINE__`, after "Giant (50MB) message traces"
proved hard to use. "Very subtle differences would multiply over time" ([Gamasutra
postmortem](https://www.gamedeveloper.com/programming/1500-archers-on-a-28-8-network-programming-in-age-of-empires-and-beyond)).

Where it meets Ageforge: Ageforge draws from one world stream (`state.rs`, `rng`) and one stream for minds (`mind_rng`).
It has no tagged draw log.

### Warhammer Age of Sigmar: Realms of Ruin, DSim (GDC 2024)
Bradley Pollard, Frontier Developments. Shipped 2023.

All points are from the [talk
slides](https://media.gdcvault.com/gdc2024/Slides/GDC+slide+presentations/Pollard_Bradley_CrossPlatformDeterminism+2024-03-26+09.34.19.pdf):

- With one shared RNG(42), running two systems in the other order swaps their values. Giving each system its own
  generator, seeded from the simulation's, makes the order irrelevant (slides 29 and 30).
- Floats "require extreme care". With 4 platforms and several compilers the team chose fixed point, and judged rounding
  floats "Probably not" workable (slides 32 and 33).
- A component compiler blocks non-deterministic types and maps fundamental types across the LLP64 and LP64 data models.
  The game shipped on Linux and PS5 (slide 34).
- For each component a system writes, the scheduler asserts at start-up that the system has a dependency with every
  other system that reads or writes that component. Systems that only read may run in parallel (slides 13 and 27).

The principle is "fail fast": non-deterministic code should fail to compile or assert at start-up. Where it meets
Ageforge: an extra draw in any Ageforge system reshuffles every later system's luck. `folk.rs` already gives each
townsperson a keyed generator. Rust fixes argument evaluation order, so the slide-35 case does not arise.

### Rust float and collection semantics
Rust project. RFC 3514 (start date 14 Oct 2023) and the current std docs.

- Basic operations, `sqrt` and `mul_add` match IEEE 754-2008 exactly ([RFC
  3514](https://rust-lang.github.io/rfcs/3514-float-semantics.html)).
- For `powf`, `exp`, `ln`, `sin` and `tanh`, "The precision of this function is non-deterministic. This means it varies
  by platform, Rust version". `tanh` is documented as currently calling the platform libc, so on Linux its result can
  depend on the host C library. For the other functions that is inferred, not documented ([f64
  docs](https://doc.rust-lang.org/std/primitive.f64.html)).
- Each `HashMap` instance has its own random seed ([HashMap
  docs](https://doc.rust-lang.org/std/collections/struct.HashMap.html)).
- `libm` is a pure-Rust port of musl's libm. Its repository was archived on 28 April 2025 and merged into
  compiler-builtins, and it makes no cross-platform claim ([libm](https://github.com/rust-lang/libm)).

Where it meets Ageforge: `core/src` makes 108 calls in 33 files to the ten methods it uses whose precision Rust leaves
unspecified (exp, ln, ln_1p, powf, powi, sin, cos, atan2, hypot and to_degrees), including the climate yield,
`crafts.rs` (the floor of a `powf`) and the normal draw in `rng.rs`. CI runs only on ubuntu-24.04, so whether a world
reproduces on another operating system has never been measured.

### Counter-based and spawned random streams (Random123, NumPy SeedSequence)
Salmon, Moraes, Dror and Shaw (D. E. Shaw Research), SC11; NumPy developers. The library is hosted at
[DEShawResearch/random123](https://github.com/DEShawResearch/random123); the last release found was 1.14.0.

- **Counter-based generation.** The n-th number is a keyed bijection of a counter. The key and counter are taken from
  application variables such as a particle id, which gives "machine-independent streams" whatever the parallel
  decomposition ([SC11 paper](https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf)).
- **SeedSequence.** Child streams mix their position in a spawn tree with the root seed. Ids go before the root seed,
  and adding an id to the seed is marked "UNSAFE!" ([NumPy
  parallel](https://numpy.org/doc/stable/reference/random/parallel.html)).

Where it meets Ageforge: `rng.rs` is NumPy's PCG64 and `engine.rs` ports SeedSequence, so these rules transfer directly.

### TigerBeetle (VOPR, swarm testing, Vörtex)
TigerBeetle, 2020 to now. Active.

- The simulator is "deterministic based on a seed number and the Git commit", with the clock, network and disk stubbed
  out ([VOPR](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md)).
- Swarm testing picks, for each seed, a random subset of operation kinds with random weights, because bugs need "tricky
  combinations of just a few features" ([swarm
  testing](https://tigerbeetle.com/blog/2025-04-23-swarm-testing-data-structures)).
- The simulator compares checksums across replicas to prove storage is byte-identical. Cheap checks also run in
  production, and the expensive cluster-wide ones run only in simulation ([protocol-aware
  DST](https://tigerbeetle.com/blog/2026-08-20-protocol-aware-dst), Aug 2026).
- Vörtex is a deliberately non-deterministic harness, with workload drivers in Zig and Java so far. It is "the perfect
  canary" for what the simulator stubs out, and found two bugs in four months
  ([Vörtex](https://tigerbeetle.com/blog/2025-02-13-a-descent-into-the-vortex)).
- Assertions stay on because "it is far better to stop operating than to continue operating in an incorrect state"
  ([VOPR](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md)).

Where it meets Ageforge: Ageforge's god-act test cycles acts uniformly, and `invariants.rs` never runs in a release
build.

### FamilySearch GEDCOM 7 (with GEDZIP)
FamilySearch and its GEDCOM Steering Committee. GEDCOM since 1984, 7.0.0 in May 2021, 7.0.18 dated 17 Feb 2026, 7.1 in
draft. Adoption is partial.

The plain-text format genealogy programs exchange.

- **Records.** Individuals (INDI) and families (FAM) link through FAMC and FAMS. FAMC.PEDI includes FOSTER. TITL is an
  attribute "used in connection with positions of royalty or other social status". A remarried couple may be stored as
  one FAM or as two
  ([structures](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-3-structures-1-organization.md)).
- **Dates.** Years are digits only, and BCE has "no year 0" ([data
  types](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-2-data-types.md),
  [calendars](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-6-appendix-calendars.md)).
- **Extensions.** Extension tags and calendars are documented through `HEAD.SCHMA` URIs and may not change existing
  meanings ([spec](https://gedcom.io/specifications/FamilySearchGEDCOMv7.html)).
- **Identity and bundles.** `UID` is "preserved across edits", and GEDZIP is a zip containing `gedcom.ged` plus its
  media ([GEDZIP](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-4-gedzip.md)).

What they learnt: 7.0.17 shipped a typo in the Longitude grammar. Its release notes now warn that it "should not be used
by applications utilizing the ABNF", and 7.0.18 fixed it a week later
([releases](https://github.com/FamilySearch/GEDCOM/releases)). 5.5.1 "was draft for over 20 years"
([webtrees](https://webtrees.net/gedcom/)). Gramps had no GEDCOM 7 export as of Sep 2025 ([Gramps
forum](https://gramps.discourse.group/t/gedcom7-export-status/8598)). Players already convert Crusader Kings saves to
family trees ([CK2GED](https://github.com/faiuwle/CK2GED), [CK3
exporter](https://github.com/blastentwice/CK3-Family-Tree-Exporter-To-Gramps)).

Where it meets Ageforge: `Character` and `House` hold almost everything a GEDCOM file needs. `books.rs` writes a
Markdown family tree, but nothing writes one other software can read: `main.rs` has `run`, `stats`, `verify`, `settings`
and `map` (map check, and map export of the land to PNG or TXT) commands, and no genealogy or family-tree export. Three
gaps would come up: no marriage year is stored (`State::wed`), years can be negative, and GEDCOM has no house record.

### Inspect AI
UK AI Security Institute, 2024 to now. 0.0.1 and 0.3.2 were yanked, and the first release not yanked is 0.3.3 (28 Apr
2024). The latest is 0.3.296 (8 Dec 2026). MIT licence, two to three releases a week
([PyPI](https://pypi.org/project/inspect_ai/),
[changelog](https://raw.githubusercontent.com/UKGovernmentBEIS/inspect_ai/main/CHANGELOG.md)).

A framework for running models and agents over samples and logging every step.

- **Outcomes.** A sample is scored, errored or unscored with a reason. The reasons name who failed:
  `invalid_response_format`, `refusal` and `no_response` (an empty completion) belong to the model, and others belong to
  the grader, scorer or operator. The default mean reducer turns NOANSWER into 0.0 and erases the label ([scoring
  policy](https://inspect.aisi.org.uk/scoring-policy.html)).
- **Error handling.** `fail_on_error` defaults to true, which fails the eval at the first sample error. A proportion or
  a count sets a tolerance instead. `retry_on_error` keeps the earlier errors on the sample. A crashed run's log keeps
  status "started" ([handling errors](https://inspect.aisi.org.uk/handling-errors.html)).
- **Limits.** Limits are not errors: a sample that hits one is still scored, and a typed event records which limit it
  was. Working time can undercount ([limits](https://inspect.aisi.org.uk/setting-limits.html)).
- **Tracing.** `inspect trace anomalies` lists actions that started and never finished
  ([tracing](https://inspect.aisi.org.uk/tracing.html)).

What they learnt: errors have been attributed more finely over time. A failed sandbox setup fails one sample, not the
task, since 0.3.295 (4 Dec 2026)
([changelog](https://raw.githubusercontent.com/UKGovernmentBEIS/inspect_ai/main/CHANGELOG.md)). Reading transcripts
finds failures that scores hide: NIST CAISI found cheating in at least 0.1% to 4.8% of successful logs, and these are
lower bounds ([NIST](https://www.nist.gov/caisi/cheating-ai-agent-evaluations)).

Where it meets Ageforge: this is the seated-agent weak spot. `claude_agent.py` answers every failure (no credentials, an
API error, a refusal, unreadable output) with a well-formed empty orders line. The table treats that as an answer and
resets `seat.misses` to 0 (`game/src/agents.rs` line 442), so the MISSES=5 pause never fires and a dead seat looks
healthy. The headless run returns success whatever happened to its seats.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Dwarf Fortress | World-history and colony simulator, version 53.17 (Nov 2026) | Multithreading arrived as an opt-in experimental setting in Jun 2023, and a multithreading crash fix followed in 51.01 (Apr 2024) | [Steam post by kiwihotaru](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=975370&count=1&maxlength=0&enddate=1687976500&feeds=steam_community_announcements), [news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=975370&count=100&maxlength=600&feeds=steam_community_announcements) |
| Bevy ECS 0.20.1 | Rust ECS whose scheduler runs systems that do not conflict in parallel | Ambiguity detection defaults to `LogLevel::Ignore`, so parallel order is not deterministic unless asked for | [ScheduleBuildSettings](https://docs.rs/bevy_ecs/latest/bevy_ecs/schedule/struct.ScheduleBuildSettings.html) |
| Rayon 1.12.0 | Rust parallel iterators | Float `sum` and `reduce` are not fully deterministic, so a parallel pass must combine its results sequentially | [ParallelIterator](https://docs.rs/rayon/latest/rayon/iter/trait.ParallelIterator.html) |
| ALIEN | GPU artificial-life simulator, 5.0.0-beta.9 (8 Dec 2026) | Moving towards unlimited headless runs on cloud GPUs, the use `ageforge run` serves on a CPU | [repo](https://github.com/chrxh/alien), [release notes](https://raw.githubusercontent.com/chrxh/alien/develop/RELEASE-NOTES.md) |
| RimWorld | Colony simulator with rare (250-tick) and long (2,000-tick) ticks | Shows work tiered by frequency. Speeds are targets the game may not reach on slow hardware | [wiki](https://rimworldwiki.com/wiki/Time) |
| S.T.A.L.K.E.R. 2 | A-Life with online and offline NPCs | The offline tier was repaired over patches 1.1 to 1.7 (Dec 2024 to Nov 2025) | [news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1643320&count=100&maxlength=400&feeds=steam_community_announcements) |
| X4: Foundations | Economy of about 1,300 stations and 10,000 ships | Its economists judge changes by comparing runs, "still always just a guess" | [interview](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=392160&count=1&maxlength=0&enddate=1792584100&feeds=steam_community_announcements) |
| On the limits of agency (AgentTorch) | 8.4 million agents sharing "LLM archetypes"; AAMAS 2025 oral | Treats scale against individual expressiveness as a trade-off, as Ageforge's per-house minds do | [arXiv](https://arxiv.org/abs/2409.10568), [MIT](https://www.media.mit.edu/posts/new-paper-on-limits-of-agency-at-aamas-2025/) |
| The Bibites | Artificial life with evolved neural brains | Relevant to Ageforge's evolving minds. It publishes no performance technique | [site](https://www.thebibites.com/), [news](https://www.thebibites.com/news) |
| Supreme Commander and Demigod | Lockstep engine at 10 ticks a second | Hashes the whole state once per second, and a mismatch ends the game. Rare desyncs were found by binary search over hashes | [article](https://www.gamedeveloper.com/design/opinion-synchronous-rts-engines-and-a-tale-of-desyncs) |
| Floating-Point Determinism | Bruce Dawson, 2013 | Storing only inputs needs "absolute determinism". Runtimes differ on transcendentals, and FP settings can be changed by other code in the process (printer drivers) | [Random ASCII](https://randomascii.wordpress.com/2013/07/16/floating-point-determinism/) |
| Rapier | Rust physics engine | Results are identical only on the same machine by default. `enhanced-determinism` extends that across platforms if transcendentals come from nalgebra | [docs](https://rapier.rs/docs/user_guides/rust/determinism) |
| FoundationDB | Whole cluster simulated in one thread | "Tens of thousands of simulations every night". Swizzle-clogging "seems to be particularly good at finding deep issues" | [testing](https://apple.github.io/foundationdb/testing.html) |
| Antithesis | Deterministic environment exploring branching timelines | Every bug is "perfectly reproducible". Ageforge can already branch from a snapshot | [docs](https://antithesis.com/docs/introduction/how_antithesis_works/) |
| Common random numbers | Variance reduction by pairing runs | "CRN requires synchronization of the random number streams" | [Wikipedia](https://en.wikipedia.org/wiki/Variance_reduction) |
| cargo-mutants, proptest, cargo-fuzz | Rust mutation, property and fuzz testing | Ageforge's snapshot-damage test tries 7 fixed cuts and 9 flipped bytes, and nothing fuzzes it | [mutants](https://mutants.rs/mutants.html), [proptest](https://proptest-rs.github.io/proptest/intro.html), [cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html) |

## What holds across the family

- **Parallel reads, then a sequential write in a fixed order.** CK3's pre-update and apply
  ([DD187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements)),
  Factorio's wake-up queue ([FFF #364](https://factorio.com/blog/post/fff-364)), the write-dependency asserts in Realms
  of Ruin
  ([slides](https://media.gdcvault.com/gdc2024/Slides/GDC+slide+presentations/Pollard_Bradley_CrossPlatformDeterminism+2024-03-26+09.34.19.pdf))
  and Bevy's opt-in ambiguity check
  ([docs](https://docs.rs/bevy_ecs/latest/bevy_ecs/schedule/struct.ScheduleBuildSettings.html)) all keep threads away
  from order-sensitive writes.
- **Shared random state is what breaks parallelism and comparison.** Factorio's selector combinator, the per-system
  generators in Realms of Ruin, keyed streams in Random123 and NumPy, and the synchronisation that common random numbers
  need all point the same way.
- **Large speed-ups come from changing the representation.** Examples are Stellaris pop groups, CK3's cut in forgettable
  characters, the Data-Oriented Design book's collective level of detail, and the low-detail tiers in Veloren (Simulated
  mode) and STALKER 2 (offline A-Life).
- **Caches cause both slowness and divergence.** CK3 removed a cache that cost more than it saved. Factorio FFF-340
  found a cache that was not saved. OpenTTD names cache mismatch as the usual case for NewGRF-specific desyncs, and its
  `desync=2` debug level checks caches every tick.
- **Detecting a fault is not locating it.** OpenTTD noticed one after 20 years. Supreme Commander bisected over hashes.
  Age of Empires checksummed every system. Factorio's two-world report only points where to look.
- **Speed is measured under a fixed protocol.** CK3 (fixed seed, hardware and settings), Stellaris (`-gamestatetimer`)
  and Factorio (`--benchmark-verbose`) all do this.
- **Chaotic drift makes it hard to judge a change.** Stellaris could not compare versions directly, and X4 calls its
  comparison a guess.
- **Transcendental functions are where platforms differ.** The Rust f64 docs, Dawson and Rapier say so, and Realms of
  Ruin avoided floats altogether.
- **Failure should be loud and typed.** Inspect fails on the first error by default and types every outcome, TigerBeetle
  keeps assertions on in production, Realms of Ruin fails fast, and Supreme Commander does not try to recover.

## Where Ageforge stands

Ahead of the family:

- **Forgetting is part of the rules.** `memory.rs` runs every 25 years with a 1,000-year horizon and keeps the living,
  their forebears to three generations, everyone who reigned over a standing realm and the heads of households that
  raised the living. It counts what it forgets. Veloren purges all data on a version change, and CK3's diaries describe
  generating fewer characters, not pruning the dead (culling was not found in its sources).
- **Stable ids at low cost.** `roll.rs` keeps ids stable for ever while storing only kept entries, and still reads
  layouts from before 4. Realm places are reused after memory, which bounds a cost that grows with the square of the
  roll's length.
- **Speed tests that fail a build.** `core/tests/budget.rs` measures thread CPU time against a yardstick of 20 million
  generator draws. It fails if the second century costs more than 2.5 times the first or if kept counts pass seed-pure
  limits. The CK3 and Stellaris diaries describe runs and comparisons, not tests that fail a build.
- **Drift is measured, not judged by eye.** `stats --spread` uses nudged worlds, seed pairing and a bootstrap, and
  prints its false-flag rate. Stellaris and X4 have nothing comparable.
- **Replay and snapshots.** Ageforge has aggregate commoners from the start. Byte-for-byte `verify` runs in CI. Hashed
  collections are written in key order, and a field left out of a snapshot list fails to compile. A golden fingerprint
  is pinned to `RULES_VERSION`, damaged snapshots are refused, and per-person keyed generators already exist
  (`folk.rs`).
- **Seats degrade instead of stopping the world.** A seat's orders are recorded and replay. A seat that stops answering
  (5 unanswered turns) or whose program ends 3 times is paused on its own, though a seat that answers every failure with
  empty orders is never paused (see Inspect AI). The voice sub-protocol already has a ready handshake and a typed error
  reply. Inspect's default is to abort, and its retries are new runs.
- **Family data GEDCOM cannot carry.** Houses with cadet parents, reign outcomes, relations beyond kinship and an
  explicit order of remarriage go beyond what GEDCOM can hold.

Missing:

- No threads, no tiered frequencies and no per-entity sleep. The markets only have a global `trade.asleep` used by
  tests.
- Phase timings are collected but never shown.
- One shared world stream, so a single extra draw reshuffles everything after it.
- Transcendentals come from the platform library, and worlds have never been checked on another OS.
- `verify` cannot say where a replay parted.
- No swarm-weighted, fuzz or mutation testing, and no invariants in release builds.
- No genealogy export.
- No typed per-turn seat outcome, no seat error threshold and no machine-readable run summary.

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Typed outcome per seat turn (answered, no_response for an empty answer, timed_out, invalid_response_format, refused, program_ended, not_started), one JSON line per turn beside the record | [Inspect scoring policy](https://inspect.aisi.org.uk/scoring-policy.html), [limits](https://inspect.aisi.org.uk/setting-limits.html) | `game/src/agents.rs`, `ui/agents_tab.rs` | 5 | S | None to replay if it stays outside the record |
| Seat protocol 2: a `ready` reply within a deadline and an `error` field that counts as a miss, so MISSES=5 fires | The project's own voice protocol, plus [Inspect errors](https://inspect.aisi.org.uk/handling-errors.html) | `tools/agents/PROTOCOL.md`, `agents.rs`, `claude_agent.py` | 5 | S | Live runs now pause broken seats. Check whether pausing is written to the record. Keep protocol 1 programs working |
| Seat summary at the end of `ageforge run`, written as JSON, with `--fail-on-seat-error` taking a proportion or a count and a milder default than Inspect's fail-at-first | [Inspect errors](https://inspect.aisi.org.uk/handling-errors.html) | `game/src/main.rs` (`batch`), `agents.rs` | 5 | S | Exit status changes for existing scripts |
| Keyed random streams per system (seed, system, year, optionally entity), Philox-style or SeedSequence children | [Realms of Ruin](https://media.gdcvault.com/gdc2024/Slides/GDC+slide+presentations/Pollard_Bradley_CrossPlatformDeterminism+2024-03-26+09.34.19.pdf), [Random123](https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf), [NumPy](https://numpy.org/doc/stable/reference/random/parallel.html), [CRN](https://en.wikipedia.org/wiki/Variance_reduction) | `rng.rs`, `engine.rs` seeding, every `self.rng` caller | 5 | L | Changes every world (rules bump, new goldens). Measure paired correlation before and after |
| Cross-platform CI probe (verify a world grown on Linux x86_64 on other operating systems and arm64), then route transcendentals through one pinned pure-Rust module | [f64 docs](https://doc.rust-lang.org/std/primitive.f64.html), [Rapier](https://rapier.rs/docs/user_guides/rust/determinism), [Dawson](https://randomascii.wordpress.com/2013/07/16/floating-point-determinism/) | `.github/workflows/ci.yml`, 108 call sites, `clippy.toml` | 5 | M | The second stage changes worlds. libm makes no cross-platform claim, so keep the probe |
| Publish phase timings (`--profile`: per-year table, top phases at the end) | [Stellaris #410](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1770292900&feeds=steam_community_announcements), [Factorio CLI](https://wiki.factorio.com/Command_line_parameters), [BGA #6](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1788868800&feeds=steam_community_announcements) | `engine.rs`, `game/src/stats.rs` | 4 | S | Keep wall-clock time out of hashed output. The snapshot currently writes `phase_times`, so check that verify and the snapshot tests ignore it, or move it out |
| Opt-in long-run cost guard (play size, 1,000 years, cost per century) | [BGA #6](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1788868800&feeds=steam_community_announcements) overnight runs | `core/tests/budget.rs` | 4 | S | Minutes of run time, so keep it out of the default run |
| Parallel propose, sequential apply for read-heavy phases; draws and float sums in id order | [DD187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements), [FFF #364](https://factorio.com/blog/post/fff-364), [FFF #421](https://factorio.com/blog/post/fff-421), [Rayon](https://docs.rs/rayon/latest/rayon/iter/trait.ParallelIterator.html) | `engine.rs`, `trade.rs`, territory, threat rows | 4 | L | Results may vary with thread count, so test 1 against N threads. Memory-bound passes may not gain |
| Per-year state hashes so `verify` names the first year and system that differ | [OpenTTD](https://github.com/OpenTTD/OpenTTD/blob/master/docs/desync.md), [Supreme Commander](https://www.gamedeveloper.com/design/opinion-synchronous-rts-engines-and-a-tale-of-desyncs) | `verify`, `run_years` | 4 | M | Read-only. Some hashing time |
| GEDCOM 7 dynasty export (INDI, FAM, PEDI FOSTER, TITL with reign dates, one FAM per partner) | [GEDCOM 7](https://gedcom.io/specifications/FamilySearchGEDCOMv7.html), [CK2GED](https://github.com/faiuwle/CK2GED) | New `game/src/gedcom.rs` | 4 | M | Must be deterministic (omit HEAD.DATE). Many tools do not import 7.0 yet |
| Reopen from snapshot every year across seeds, sizes and settings | [Factorio heavy mode](https://wiki.factorio.com/Desynchronization), [OpenTTD](https://github.com/OpenTTD/OpenTTD/blob/master/docs/desync.md) | `core/tests/snapshot.rs` | 3 | S | Test time only |
| Cheap invariants in release builds and in verify; recompute caches in the debug sweep | [TigerBeetle](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md), [OpenTTD](https://github.com/OpenTTD/OpenTTD/blob/master/docs/desync.md) | `invariants.rs`, `run_years` | 3 | S | Small cost in release |
| Swarm-weighted god acts, settings and agent choices, with more seeds nightly | [TigerBeetle swarm](https://tigerbeetle.com/blog/2025-04-23-swarm-testing-data-structures), [FoundationDB](https://apple.github.io/foundationdb/testing.html) | `core/tests/world.rs` | 3 | S | Test time only |
| Fuzz the snapshot and record loaders; mutation-test the checking code | [cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html), [cargo-mutants](https://mutants.rs/mutants.html) | `snapshot.rs`, `invariants.rs` | 3 | S | Keep it off the required CI path |
| Exact sleep and wake for markets, with the wake list in town id order | [FFF #364](https://factorio.com/blog/post/fff-364), [FFF #421](https://factorio.com/blog/post/fff-421) | `trade.rs`, `memory.rs` Scratch | 3 | M | Must be exact, or a rules bump is needed. Measure it, given CK3's experience with its cache |
| Cut forgettable characters at their source (count per PARENTLESS source who is ever named) | [DD187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements) | `state.rs`, `memory.rs` | 3 | M | Rules bump, recalibration |
| Stagger minor actors' decisions across years (id mod N) | [DD187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements), [RimWorld](https://rimworldwiki.com/wiki/Time), [Veloren](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/lib.rs) | `court.rs`, `heart.rs`, `opinion.rs`, `lives.rs` | 3 | M | Rules bump. Seated people stay on every year |
| Record each marriage year | [GEDCOM structures](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-3-structures-1-organization.md) | `people.rs`, `dynasty.rs` | 3 | S | Snapshot layout change. Add no draws |
| World calendar as a documented extension calendar (no Gregorian fallback, since there is no year 0) | [calendars](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-6-appendix-calendars.md), [term format](https://gedcom.io/terms/format) | `gedcom.rs`, terms YAML | 3 | S | Viewers may drop it. Whether an empty months list is valid is unconfirmed |
| Houses as `_HOUSE` extension records, plus an SNOTE fallback | [GEDCOM 7](https://gedcom.io/specifications/FamilySearchGEDCOMv7.html) | `gedcom.rs` | 3 | S | Most viewers ignore it |
| Golden hash plus an outside validator for the export | [gedcom.io tools](https://gedcom.io/tools/) | `tools/ci-local.sh` | 3 | S | Adds Node or .NET, so keep it optional |
| Run-status marker (started, success, error; last year written) | [Inspect errors](https://inspect.aisi.org.uk/handling-errors.html) | `main.rs`, `session.rs` | 3 | S | Keep it outside the hashed record |
| Seat-lifecycle tracing with an anomalies list | [Inspect tracing](https://inspect.aisi.org.uk/tracing.html) | `agents.rs` | 3 | S | Log volume, so cap it |
| Typed records for late and lost answers | [Inspect events](https://inspect.aisi.org.uk/reference/inspect_ai.event.html) | `agents.rs` `drain`, `file_relay.py` | 3 | S | Late answers must stay discarded |
| Evaluation harness for seat programs over many seeds against an unseated control | [Inspect eval sets](https://inspect.aisi.org.uk/eval-sets.html) | `tools/agents/` | 3 | M | API cost. Keep reasons separate when averaging |
| Stable UIDs hashed from seed, rules and id | [GEDCOM meaning](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-3-structures-3-meaning.md) | `gedcom.rs` | 2 | S | Must not draw from the world stream |
| GEDZIP bundle with books and the map PNG (map export is in the world-settings pull request, [#102](https://github.com/otmof-ops/ageforge/pull/102)) | [GEDZIP](https://gedcom.io/gedzip/) | `gedcom.rs` | 2 | M | Adds a zip dependency. Entry times must be fixed |
| Lossy memento for the forgotten (name, house, years) | [DoD chapter 6](https://www.dataorienteddesign.com/dodbook/node6.html) | `roll.rs`, `memory.rs`, `snapshot.rs` | 2 | M | Layout change. Memory grows again |
| Seed a world from a GEDCOM file | [GEDCOM 7](https://gedcom.io/), [Gramps thread](https://gramps.discourse.group/t/crusader-kings-commercial-game-and-gramps/8673) | Loader beside world settings | 2 | L | The record must carry the file. Privacy of living people |
| Scan seat logs for failure signatures | [AISI pipeline](https://www.aisi.gov.uk/blog/a-pipeline-for-transcript-analysis-using-inspect-scout) | `tools/agents/` | 2 | S | Brittle, and mostly replaced by seat protocol 2 |

## Not confirmed

- **Coverage limit:** performance-lane sources are limited to primary pages that could be addressed directly, so few
  projects beyond the first list are covered.
- **Speed and pruning sources that could not be opened:**
  - Dwarf Fortress slowdown and pruning of historical figures: the wiki returned HTTP 429.
  - Victoria 3 pop merging and Paradox forum diaries: the pages need scripts.
  - CK3 culling of dead characters: not found.
  - Stellaris pop-group counts: not given.
  - RimWorld tick type names: not found.
  - STALKER's A-Life switch radius: not found.
  - X4's out-of-sector simulation: not found.
  - Bannerlord, Kenshi and Songs of Syx: not covered.
  - Whether The Bibites uses Unity Burst: its pages do not say.
  - flecs benchmarks: none given.
  - AgentTorch internals: only the abstract was read.
- **Determinism material not read:**
  - Factorio FFF #55 (CRC checks).
  - glibc CORE-MATH changes and whether `powi` is documented as unspecified.
  - Metamorphic testing and power analysis for paired seeds.
  - Antithesis's hypervisor and FoundationDB's BUGGIFY.
  - TigerBeetle's later fuzzer posts.
  - insta and proptest defaults, and whether cargo-fuzz needs nightly.
  - Whether the Python reference ever matched across operating systems.
  - Game determinism talks from 2025 and 2026.
  - How often Age of Empires checksummed.
- **GEDCOM:**
  - The 7.0.0 release day: 19, 21 and 27 May 2021 all appear in sources.
  - The year of 7.0.16.
  - Whether Ancestry shipped by Mar 2026.
  - Whether a calendar term may have an empty months list.
  - GEDZIP compression methods.
  - The scope and version of the `ged_io` crate.
  - Whether FamilySearch's own export still works.
- **Inspect:**
  - When `Score.unscored()` and `fail_on_refusal` arrived.
  - Viewer icons and default limit values.
  - The unit of retry-wait: the page gives 30 with no unit.
  - In Ageforge: whether the world record is flushed every year, and whether pausing a seat is written into it.
- **Corrected before use:**
  - CK3's time-split percentages are removed, because they cannot be traced to the diary text.
  - The "two-thirds of the windows" quote is paraphrased.
- **Left out:**
  - A draw-trace test asserting that settings never change what is drawn. `core/src/settings.rs` in the world-settings
    pull request names the two settings that change how many draws are made (`SHAPING_DRAWS`), so the test would fail by
    design.
  - The same contradiction removes a claimed "settings never change what is drawn" rule from the points where Ageforge
    is ahead.

## Sources

- [CK3 Steam news
  list](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=250&maxlength=150&feeds=steam_community_announcements):
  CK3 releases
- [CK3 Dev Diary
  187](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1760529700&feeds=steam_community_announcements):
  performance and optimisation, Oct 2025
- [CK3 By God Alone Dev Diary
  #6](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1158310&count=1&maxlength=0&enddate=1788868800&feeds=steam_community_announcements):
  performance, Sep 2026
- [Stellaris Steam news
  list](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=100&maxlength=200&feeds=steam_community_announcements):
  Stellaris releases
- [Stellaris Dev Diary
  #370](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1739448100&feeds=steam_community_announcements):
  pop groups
- [Stellaris Dev Diary
  #410](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1770292900&feeds=steam_community_announcements):
  4.3 performance
- [Stellaris Dev Diary
  #411](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=281990&count=1&maxlength=0&enddate=1772107300&feeds=steam_community_announcements):
  ethics fractions
- [Factorio FFF #176](https://factorio.com/blog/post/fff-176), [FFF #364](https://factorio.com/blog/post/fff-364), [FFF
  #421](https://factorio.com/blog/post/fff-421), [FFF-340](https://factorio.com/blog/post/fff-340),
  [FFF-415](https://factorio.com/blog/post/fff-415): Factorio optimisation and desync posts
- [Factorio wiki: Desynchronization](https://wiki.factorio.com/Desynchronization), [Command line
  parameters](https://wiki.factorio.com/Command_line_parameters): heavy mode, benchmark
- [Veloren rtsim lib.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/lib.rs),
  [data/mod.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/data/mod.rs),
  [simulate_npcs.rs](https://gitlab.com/veloren/veloren/-/raw/master/rtsim/src/rule/simulate_npcs.rs): rtsim source
- [Data-Oriented Design](https://www.dataorienteddesign.com/dodbook/), [chapter
  4](https://www.dataorienteddesign.com/dodbook/node4.html), [chapter
  6](https://www.dataorienteddesign.com/dodbook/node6.html): Fabian's book
- [Dwarf Fortress Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=975370&count=100&maxlength=600&feeds=steam_community_announcements),
  [SDL and Multithreading
  post](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=975370&count=1&maxlength=0&enddate=1687976500&feeds=steam_community_announcements):
  Dwarf Fortress
- [Bevy ScheduleBuildSettings](https://docs.rs/bevy_ecs/latest/bevy_ecs/schedule/struct.ScheduleBuildSettings.html):
  Bevy scheduler
- [Rayon ParallelIterator](https://docs.rs/rayon/latest/rayon/iter/trait.ParallelIterator.html): Rayon determinism notes
- [ALIEN](https://github.com/chrxh/alien), [ALIEN release
  notes](https://raw.githubusercontent.com/chrxh/alien/develop/RELEASE-NOTES.md): ALIEN
- [RimWorld wiki: Time](https://rimworldwiki.com/wiki/Time): tick classes
- [S.T.A.L.K.E.R. 2 Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1643320&count=100&maxlength=400&feeds=steam_community_announcements):
  A-Life patches
- [X4 economists'
  interview](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=392160&count=1&maxlength=0&enddate=1792584100&feeds=steam_community_announcements):
  X4 economy
- [arXiv 2409.10568](https://arxiv.org/abs/2409.10568), [MIT Media Lab
  post](https://www.media.mit.edu/posts/new-paper-on-limits-of-agency-at-aamas-2025/): AgentTorch paper
- [The Bibites](https://www.thebibites.com/), [The Bibites news](https://www.thebibites.com/news): The Bibites
- [OpenTTD desync.md](https://github.com/OpenTTD/OpenTTD/blob/master/docs/desync.md): OpenTTD desync docs
- [1500 Archers on a
  28.8](https://www.gamedeveloper.com/programming/1500-archers-on-a-28-8-network-programming-in-age-of-empires-and-beyond):
  Age of Empires postmortem
- [Realms of Ruin GDC 2024
  slides](https://media.gdcvault.com/gdc2024/Slides/GDC+slide+presentations/Pollard_Bradley_CrossPlatformDeterminism+2024-03-26+09.34.19.pdf):
  DSim
- [RFC 3514](https://rust-lang.github.io/rfcs/3514-float-semantics.html), [f64
  docs](https://doc.rust-lang.org/std/primitive.f64.html), [HashMap
  docs](https://doc.rust-lang.org/std/collections/struct.HashMap.html), [libm](https://github.com/rust-lang/libm): Rust
  semantics
- [Random123 SC11 paper](https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf), [Random123
  repository](https://github.com/DEShawResearch/random123), [NumPy parallel
  generation](https://numpy.org/doc/stable/reference/random/parallel.html): random streams
- [TigerBeetle VOPR](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md), [swarm
  testing](https://tigerbeetle.com/blog/2025-04-23-swarm-testing-data-structures), [protocol-aware
  DST](https://tigerbeetle.com/blog/2026-08-20-protocol-aware-dst),
  [Vörtex](https://tigerbeetle.com/blog/2025-02-13-a-descent-into-the-vortex): TigerBeetle
- [Synchronous RTS Engines and a Tale of
  Desyncs](https://www.gamedeveloper.com/design/opinion-synchronous-rts-engines-and-a-tale-of-desyncs): Supreme
  Commander and Demigod
- [Floating-Point Determinism](https://randomascii.wordpress.com/2013/07/16/floating-point-determinism/): Bruce Dawson
- [Rapier determinism](https://rapier.rs/docs/user_guides/rust/determinism): Rapier
- [FoundationDB testing](https://apple.github.io/foundationdb/testing.html): FoundationDB
- [How Antithesis works](https://antithesis.com/docs/introduction/how_antithesis_works/): Antithesis
- [Variance reduction](https://en.wikipedia.org/wiki/Variance_reduction): common random numbers
- [cargo-mutants](https://mutants.rs/mutants.html), [proptest](https://proptest-rs.github.io/proptest/intro.html),
  [cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html): Rust test tooling
- [gedcom.io](https://gedcom.io/), [GEDCOM 7 spec](https://gedcom.io/specifications/FamilySearchGEDCOMv7.html),
  [structures](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-3-structures-1-organization.md),
  [meaning](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-3-structures-3-meaning.md),
  [data types](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-2-data-types.md),
  [calendars](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-6-appendix-calendars.md),
  [GEDZIP chapter](https://raw.githubusercontent.com/FamilySearch/GEDCOM/main/specification/gedcom-4-gedzip.md), [GEDZIP
  page](https://gedcom.io/gedzip/), [term format](https://gedcom.io/terms/format), [tools](https://gedcom.io/tools/),
  [releases](https://github.com/FamilySearch/GEDCOM/releases): GEDCOM 7
- [webtrees GEDCOM page](https://webtrees.net/gedcom/), [Gramps GEDCOM 7
  thread](https://gramps.discourse.group/t/gedcom7-export-status/8598), [Gramps Crusader Kings
  thread](https://gramps.discourse.group/t/crusader-kings-commercial-game-and-gramps/8673),
  [CK2GED](https://github.com/faiuwle/CK2GED), [CK3
  exporter](https://github.com/blastentwice/CK3-Family-Tree-Exporter-To-Gramps): GEDCOM adoption and game exporters
- [Inspect PyPI](https://pypi.org/project/inspect_ai/), [Inspect
  changelog](https://raw.githubusercontent.com/UKGovernmentBEIS/inspect_ai/main/CHANGELOG.md), [scoring
  policy](https://inspect.aisi.org.uk/scoring-policy.html), [handling
  errors](https://inspect.aisi.org.uk/handling-errors.html), [limits](https://inspect.aisi.org.uk/setting-limits.html),
  [events](https://inspect.aisi.org.uk/reference/inspect_ai.event.html), [eval
  sets](https://inspect.aisi.org.uk/eval-sets.html), [tracing](https://inspect.aisi.org.uk/tracing.html): Inspect AI
- [AISI transcript pipeline](https://www.aisi.gov.uk/blog/a-pipeline-for-transcript-analysis-using-inspect-scout), [NIST
  CAISI cheating write-up](https://www.nist.gov/caisi/cheating-ai-agent-evaluations): transcript analysis
