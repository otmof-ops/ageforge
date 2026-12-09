# Artificial life, evolution and planet sandboxes

This family covers systems in which life, and sometimes a civilisation, comes out of rules rather than a script. It has
three parts: planet god games (Planetary Life, SimEarth, WorldBox, The Sapling, Thrive), evolution sandboxes (biosim4,
Gene Pool, Biogenesis, ALIEN), and the research that tries to measure whether such systems keep producing anything new
(activity statistics, MODES, MAP-Elites, novelty search, ASAL, Digital Red Queen). Ageforge shares three things with the
family. It has a planet whose climate and wildlife run without the player. It has a god who can step in. And it has an
evolving population of its own: the house doctrines, small networks handed to heirs and cadet branches slightly changed
and selected because badly ruled houses lose thrones. The family is strong where Ageforge is thin: climate the player
can touch, wildlife that answers to the weather, and tools that show lineages and measure diversity. It is weak where
Ageforge is strong: civilisation depth, replay, and calibration against history.

## The projects

### Planetary Life

*Sotenbox, a solo studio (developer 'pitxardo', per
[Automaton](https://automaton-media.com/articles/newsjp/planetary-life-20250819-354004/)); demo Feb 2024, Early Access
since 15 Aug 2025; Civilizations update in development.*

A 3D planet and life god game. You shape a procedural planet, seed and design cells, plants, fungi and creatures, and
watch ecosystems spread or collapse. It sells for A$17.75, and 94% of 971 reviews are positive
([Steam](https://store.steampowered.com/app/2471970/Planetary_Life)). The civilisation stage is planned to reach a
bronze age first. Continuing to the modern age is one option the developer named for a later update ([Devlog
1](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=25&maxlength=1500)).

- **Climate set by placed artifacts.** Artifacts act locally or globally and stack: surface and cloud albedo, local
  temperature, core heat (which drives volcanoes) and an energy extractor ([Introducing Artifacts, Dec
  2023](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=40&maxlength=1500&enddate=1759400000);
  [Automaton](https://automaton-media.com/articles/newsjp/planetary-life-20250819-354004/)). A humidity artifact arrived
  in demo 0.5.5, and volcanoes emit CO2 from v0.7.6.0 ([Steam news to Oct
  2025](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=40&maxlength=1500&enddate=1759400000)).
  Meteors, earthquakes, tornadoes and ocean-making comets are paid for in 'cosmic energy'. The player earns it over time
  and from tasks such as holding temperature in a range or reaching 100 living organisms
  ([Automaton](https://automaton-media.com/articles/newsjp/planetary-life-20250819-354004/)).
- **Priced evolution with tolerance limits.** Every edit in the evolution menu costs energy (demo 0.5.4 and 0.5.7). A
  mutated creature has a 25% chance to shift its temperature tolerance to its new location (demo 0.5.3) ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=40&maxlength=1500&enddate=1759400000)).
  Organisms die when the environment leaves their tolerance, when they lose a contest, when they starve, or in a
  disaster ([Automaton](https://automaton-media.com/articles/newsjp/planetary-life-20250819-354004/)).
- **Grazing rules.** Plant nutrition sets creature hunger (demo 0.5.7). From v0.7.6.0 only 'huge' creatures destroy a
  tree; others browse it ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=40&maxlength=1500&enddate=1759400000)).
- **Civilisation production (devlogs only, unreleased).** Output per worker is a base (for example 0.8 food) multiplied
  by 'nature potential' (0% to 150%, depending on what is nearby), plus bonuses, minus upkeep. A surplus goes into
  storage and a deficit draws it down. Only adults and elders work ([Devlogs 3 to 6,
  2026](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=25&maxlength=1500)).

**What its makers learnt.** Daily patches stopped in Oct 2025 so that Civilizations could be built, and over a year
later it has not shipped. The design changed twice along the way: about 40 fixed building slots became an open tile
grid, and per-tile workers became a production table. Performance on big planets forced a week's pause in Oct 2025
([Steam news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=25&maxlength=1500)).
Reviewers praise runs where 'everything converged' to crabs, but complain that 'predators just eat everything to
extinction' and that civilisations are missing ([Steam
reviews](https://steamcommunity.com/app/2471970/reviews/?browsefilter=toprated&l=english)).

**Where it meets Ageforge.** Ageforge's climate has more history (warm and cold ages, eruptions, wet and dry runs in
`climate.rs`), but the player cannot act on it during a run: `godmode.rs` has `set_harvest` and `blight` and no act on
temperature, rain or eruptions. The world-settings pull request ([#102](https://github.com/otmof-ops/ageforge/pull/102),
rules 45) lets a world be founded with milder or harsher weather (how hard it swings and how often a mountain erupts),
fixed for its whole life. Planetary Life links climate to life through tolerance ranges. `ecology.rs` never reads the
climate, and biomes are fixed once at setup. Its 'nature potential' is a one-way version of a link `ecology.rs` already
runs both ways: held land cuts wildlife capacity, and game feeds towns.

### Thrive

*Revolutionary Games Studio, an open-source volunteer team; 2009 onward; 1.0.0 on 17 Dec 2025, 1.9.0 on 21 Nov (2026 by
inference).*

You evolve one species from a microbe. Every other species evolves through 'auto-evo', a population-level model of
mutation and selection that runs between editor sessions. Version 1.0 finished the microbe stage, 'the first stage of
the 9 planned' ([Devblog
50](https://revolutionarygames.itch.io/thrive/devlog/1145479/devblog-50-microbe-stage-complete)). 1.9.0 is the last
release before 2.0, which is to mark the completion of the multicellular stage ([1.9.0
notes](https://github.com/Revolutionary-Games/Thrive/releases/tag/v1.9.0)).

- **Miche tree.** Each patch has a tree of nodes, and each node holds a named selection pressure (AvoidPredation,
  EnergyConsumption, EnvironmentalTolerance and others). A leaf holds at most one species. A score of zero or less
  prunes the branch. A species takes an empty leaf, or takes an occupied one only if its weighted score against the
  occupant is above zero
  ([Miche.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/Miche.cs);
  [pressures](https://github.com/Revolutionary-Games/Thrive/tree/master/src/auto-evo/selection_pressure)).
- **Trial mutation.** A candidate that fails a pressure its parent passes is dropped, and one that passes a pressure its
  parent fails is kept. Otherwise weighted score differences decide, and it survives at zero or above. The pooled
  candidates are cut to 20 and each is trial-inserted. A winner survives only if its computed population exceeds a
  minimum viable population. The work is split into steps so that 'each run doesn't take many seconds'
  ([ModifyExistingSpecies.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/steps/ModifyExistingSpecies.cs)).
- **A pipeline of steps.** Generate miches, calculate populations, migrate, modify species, register new ones
  ([steps](https://github.com/Revolutionary-Games/Thrive/tree/master/src/auto-evo/steps)). Release 1.1.0 made migrations
  prefer empty patches, and 1.9.0 derives auto-evo seeds from the run seed
  ([releases](https://github.com/Revolutionary-Games/Thrive/releases)).
- **Life changes the air.** Since 0.7.1 worlds start without oxygen. Photosynthesis slowly adds it, and CO2 changes with
  the organisms in each patch. Reports chart the atmosphere and group species by trophic level ([Devblog
  44](https://www.revolutionarygamesstudio.com/devblog-44-oxygenating)). Because species live per patch, 'going extinct
  in only one patch no longer means game over' ([Devblog
  33](https://www.revolutionarygamesstudio.com/devblog-33-a-whole-new-world)).

**What its makers learnt.** Early attempts produced 'nothing that has stuck'. The team rebuilt the model from a single
species, adding food, then locomotion, demographics and clustering, then other species. Competitive exclusion between
species emerged without being coded ([Devblog
20](https://revolutionarygamesstudio.com/devblog-20-lets-try-to-solve-evolution/)). The old spinner model is marked
outdated on the developer wiki ([wiki](https://wiki.revolutionarygamesstudio.com/wiki/Procedural_Evolution)), and 0.7.0
(31 Aug 2024) overhauled auto-evo with miches ([Devblog
43](https://www.revolutionarygamesstudio.com/devblog-43-meshes-and-miches)). Speed keeps coming back as work. Auto-evo
was made 60% faster in 0.5.10 ([Devblog 34](https://www.revolutionarygamesstudio.com/devblog-34-sticky-phylogeny)). In
Jan 2026 visible deaths were made to count for less 'to reduce overly frequent extinctions', and that slowed auto-evo
enough to need new optimisations ([Progress
Update](https://www.revolutionarygamesstudio.com/progress-update-1-24-2026)). In Jan 2025 auto-evo's effect on the
player's own species went from 20% to 50% and became a difficulty option ([Progress
Update](https://revolutionarygamesstudio.com/progress-update-01-25-2025/)). Seeding from the run seed only arrived in
1.9.0, so determinism was added late.

**Where it meets Ageforge.** `speciate()` in `ecology.rs` has a 1.5% yearly chance, under a cap of 90 species, to bud a
mythic breed from a species in strong-mana regions. The new breed's suitability, growth and size are perturbed, and the
food web decides its fate. Nothing tests the breed's niche before it is announced, there is no minimum viable population
beyond extinction below 0.5 head, and existing species never adapt. Ageforge already records each breed's origin ('split
from the X in year Y'), its peak and its extinction year.

### The Sapling

*Wessel Stoop, solo; Early Access since 12 Dec 2019; patches v13.40 to v13.71 in Jan to May 2026; 88% of 1,751 reviews
positive ([Steam](https://store.steampowered.com/app/997380/The_Sapling)).*

An evolution sandbox on a procedural planet with seasons, drifting continents and disasters. Its 2026 patch notes read
as a record of making real evolution readable ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=997380&count=12&maxlength=2000)):

- **Speciation threshold.** Before v13.41, one new feature made a species, which produced 'hundreds of thousands of
  species, 99% of which had one organism before going extinct'. Now a subpopulation must be large enough, and from
  v13.44 the threshold is dynamic.
- **Mutation cap of 35%**, because higher rates 'only cause a lot of small new subspecies that never gain enough
  traction to become full species' (v13.45 and v13.46).
- **Density rules.** Animals do not reproduce when crowded (v13.52). Eaten grass leaves its cell (v13.71).
- **Planet controls.** Up to 8 seasons, land and ocean temperature, mid-game ice ages, volcano and meteorite sliders
  (v13.57), and continental drift (v13.71).
- **Readable phylogeny.** Playtests showed the cladogram went unused, so it became a chronogram that shows when species
  branched (v13.46). A habitat map shows where an organism can survive (v13.49).

A 24/7 public run in June 2026 showed floating algae covering the ocean until animals evolved current-tolerant eggs and
filter feeders boomed and drove the algae extinct (same feed). **Where it meets Ageforge:** Ageforge's cap and its 1.5%
rate prevent the Sapling's explosion of species. Its breeds are still announced the moment they appear, before they
prove viable, and the eruption rate in `climate.rs` is not exposed as a setting.

### WorldBox - God Simulator

*Maxim Karpenko; Steam Early Access since 2 Dec 2021, still Early Access; last shipped update 0.51.2, Sep 2025
([Steam](https://store.steampowered.com/app/1206560/WorldBox__God_Simulator/)).*

A 2D pixel god sandbox in which species, kingdoms, cultures, religions and languages rise and fall. Since 0.50 (open
beta 1 Apr 2025), the Monolith, which used to be decorative, can make any species intelligent. Awakened rabbits, frogs
and crabs build their own houses and found nations
([Automaton](https://automaton-media.com/articles/newsjp/sandbox-worldbox-20250403-334104/)). Each subspecies carries a
genome of chromosomes, and evolving a unit keeps its genealogy and relations. Units settle only in biomes they are
adapted to (0.50.3). Kingdoms, cultures, religions, languages, clans and families are first-class objects. Cultures
split, but not when the origin kingdom is the current one. Only xenophobic cultures 'kill other species and destroy
cities'. Books let languages and cultures outlive a collapse ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=15&maxlength=2500)).

**Lessons.** Version 0.50 took concurrent players from the low thousands to over 10,000
([Automaton](https://automaton-media.com/articles/newsjp/sandbox-worldbox-20250403-334104/)). The June 2026 'Meta
Control and ChessBox' dev update (about 85% complete) makes kingdoms meet before they can declare war, because fog of
war now affects diplomacy. It had not shipped by December ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=15&maxlength=2500)). **Where it
meets Ageforge:** Ageforge's realms, dynasties, laws and trade go deeper than this kingdom layer, and its works and
chronicles that outlive towns resemble WorldBox's books. Ageforge has four fixed peoples, and its mythic breeds never
become a people.

### SimEarth: The Living Planet

*Maxis (Will Wright, Fred Haslam), advised by James Lovelock; 1990; historic
([Wikipedia](https://en.wikipedia.org/wiki/SimEarth)).*

The original planet god game, built on the Gaia hypothesis. Panels set gas levels to three decimal places, the drift
rate, and life's reproduction and mutation rates. Acts cost 'omega' energy: 50 for a terrain square, 500 for a
terraformer. Any multicellular taxon can become sapient. It then climbs seven ages from Stone to Nanotech and leaves in
an 'Exodus', which frees the planet for another species. Industrial warming melts the ice caps and raises sea level.
Computer Gaming World called it 'absolutely fascinating' but wanted more visual feedback. The Wikipedia article notes
that species die out 'for reasons that are not always clear'. Scenarios (Cambrian Earth, Mars, Venus and others) gave
the toy goals, and Daisyworld was a separate mode. **Where it meets Ageforge:** its ages cover the same span as
Ageforge's eras, but with no people, houses or realms. Ageforge has no sea level, no atmosphere and no climate controls.

### Daisyworld

*Andrew Watson and James Lovelock, Tellus 1983
([paper](https://www.jameslovelock.org/biological-homeostasis-of-the-global-environment-the-parable-of-daisyworld/));
teaching implementation attributed to Dave Bice, Penn State (unconfirmed)
([tutorial](https://personal.ems.psu.edu/~dmb53/DaveSTELLA/entrance.htm)).*

Black and white daisies regulate the temperature of a brightening planet without any foresight ([course
page](https://personal.ems.psu.edu/~dmb53/Earth_System_Models/Daisyworld_Expl.html)). Growth is dA = A(Au g(T) - 0.3) +
0.001, with g(T) = 1 - 0.003265(22.5 - T)^2, which is positive between 5 and 40 C. Planetary albedo is 0.5 Au + 0.25
Ab + 0.75 Aw, and local temperature is 20(ap - a_i) + Tp, so white patches run cooler and black ones warmer. The lesson
is that a few lines of feedback make climate an outcome of life rather than a backdrop. **Where it meets Ageforge:**
Ageforge's climate runs one way only, so land cover never changes temperature or rain.

### Spore

*Maxis (Will Wright); 2008; still sold ([Steam](https://store.steampowered.com/app/17390/SPORE/)).*

Five stages (Cell, Creature, Tribal, Civilization, Space) joined by consequence traits that depend on how aggressively
or peacefully you played. In the Civilization stage you expand by force, propaganda or buying cities. Wright chose to
'put the player in the role of an intelligent designer' because prototypes driven by mutation lacked emotional
engagement ([Wikipedia](https://en.wikipedia.org/wiki/Spore_(2008_video_game))). The most common criticism was thin
stages: Zero Punctuation said it was 'trying to be five games', each a cut-down version of another genre. **Where it
meets Ageforge:** Ageforge runs one continuous yearly simulation, so it has no hand-off between stages.

### biosim4

*David R. Miller; 2021 onward; open source, now moving to maintenance only
([GitHub](https://github.com/davidrmiller/biosim4)).*

A headless C++ simulator. Each gene is 32 bits {source type, source number, sink type, sink number, int16 weight}, with
the weight divided by 8192. Source and sink numbers wrap modulo the existing sensors, neurons (default 5) and actions,
so mutation can rewire but never invent
([genome.cpp](https://raw.githubusercontent.com/davidrmiller/biosim4/main/src/genome.cpp)). Each gene mutates at 0.001,
hitting one of five fields at 20% each. `cullUselessNeurons` removes neurons with no outputs, or whose outputs only feed
themselves. The population is fixed at 3,000 on a 128 by 128 grid for 300 steps, so runaway growth is impossible.
Challenges run 0 to 17 plus 40, with default 6 'corner 1/4 radius weighted'
([ini](https://raw.githubusercontent.com/davidrmiller/biosim4/main/biosim4.ini)). Each generation logs one line with
survivors, genetic diversity (0 to 1, Hamming by default), mean genome length and kills. Determinism is opt-in
(`deterministic=false`).

**Lesson.** Comments drift away from code. The ini calls gene insertion and deletion 'for future use ... Ignored for
now', yet genome.cpp implements them, and they are off only because the rate defaults to 0.0. A header still describes
cubed weights although that mapping is commented out
([genome-neurons.h](https://raw.githubusercontent.com/davidrmiller/biosim4/main/src/genome-neurons.h)). **Where it meets
Ageforge:** `HouseMind` is a fixed 14-8-6 network that changes only by drift, which is close to this fixed-topology
weight mutation, but asexual. Ageforge computes no doctrine diversity.

### Creatures

*Stephen Grand, Dave Cliff, Anil Malhotra (CyberLife); 1996 onward; the [technical
report](https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp434.pdf) was written before launch.*

Each Norn has a network of about 1,000 neurons in 9 lobes and an artificial biochemistry, both built from a
variable-length haploid genome. Gene headers list which operations (omission, duplication, mutation) are allowed, 'to
prevent an excessive failure rate' in critical genes. They also hold a switch-on time, so genes can turn on at puberty,
or senescence genes can kill in old age (sections 3, 3.3). Every genome carries genes for both sexes, and only unsexed
and same-sex genes are expressed. Genes code for structures rather than traits. Drives are chemicals, and reactions such
as DriveReducer + Drive -> Reward produce the learning signals (3.1.2). **Lessons:** a dendrite-migration contest 'has
caused problems and so is currently left disconnected' (3.1.1). Configuring about 320 interacting genes 'has not been a
problem' (4). **Where it meets Ageforge:** ordinary traits pass at 0.8 or 0.45, with no switch-on age, no sex limitation
and no mutability flag. Power bloodlines can be carried hidden and can 'wake' later, which is close to a switch-on time
for one class of gene.

### Gene Pool, Darwin Pond and Clusters

*Jeffrey Ventrella; Darwin Pond 1996, Gene Pool later; runs on the web
([About](https://www.ventrella.com/GenePool/About.html)).*

Swimbots of 2 to 10 parts swim by sine-wave motion. Energy cycles between the swimbots, food bits and an ambient pool.
Mating takes 50% of each parent's energy, which Ventrella calls 'an arbitrary ratio' and proposes to make a gene. A
swimbot picks the highest-scoring mate on the active criterion, chosen by the user from ten in five opposed pairs
(colour, size, activity, length, straightness), a design meant to allow runaway sexual selection. 'Mini-dramas' jump the
view to the Most Loved, Mutual Love, Love Triangle or Competition for food
([chapter](https://www.ventrella.com/Alife/GenePool.pdf), sections 1.2 and 1.3). In his related Clusters system, an
asymmetric force matrix between particle species breaks Newton's third law. Per Ventrella, Clusters inspired Tom Mohr's
Particle Life ([Clusters](https://ventrella.com/Clusters/intro.html)).

**Lessons.** Making 'still' attractive was expected to cause extinction. Instead it produced a stable split into
motionless 'sitters' and fast 'breeders'. A dominant sub-population eventually takes over. Ventrella blames this quick
convergence on the simple, uniform environment, and plans environmental variation and barriers to gene flow to counter
it (sections 1.2.1, 1.5.3). **Where it meets Ageforge:** `HouseMind.matches` is an inherited, drifting mate preference
over renown, house prestige, liking and youth. That is Gene Pool's criterion made heritable per house. It has no
bloodline term.

### Biogenesis

*Joan Queralt Molina (copyright 2006 to 2010; Álvaro Esteban and Iván García credited); releases 0.2.1 (May 2006) to 0.8
(Dec 2010), then 0.9 (Feb 2019, author not stated); GPL
([downloads](https://biogenesis.sourceforge.net/downloads.en.php)).*

Organisms are 4 to 64 coloured segments, and colour sets function: green photosynthesises, red steals energy, white
infects, grey kills, cyan moves. The world starts with 5,000 CO2. Photosynthesis draws it down and corpses decay back
into it. The manual calls CO2 'the limiting factor to the organisms number growth'. A statistics window shows mass
extinctions and record holders (most children, victims, infections). A genetic laboratory edits genomes, and organisms
can be exported as XML. Since 0.5 (Oct 2007), networked worlds trade organisms, but only the genes travel and each world
keeps its own atmosphere ([manual](https://biogenesis.sourceforge.net/manual.en.php)). **Where it meets Ageforge:**
Ageforge limits beasts by a computed carrying capacity rather than a conserved pool, and has no record-holders page.

### Species: Artificial Life, Real Evolution, and Ecosystem

*Species: Quasar, Early Access since 28 Sep 2018, no developer update for over four years
([Steam](https://store.steampowered.com/app/774541)). Ecosystem: Tom Johnson, published by Slug Disco, released 8 Nov
2024 ([Steam](https://store.steampowered.com/app/1133120)).*

Species has haploid numeric genomes and selection its developer calls 'completely emergent' ([developer
post](https://steamcommunity.com/app/774541/discussions/0/1734342161860132459)). Its tools include a clade diagram, a
satellite map of ranges, a 'web of life' showing gene-pool variety, and catastrophes such as an ice age. Its promise of
Early Access 'on the order of three years' was not met. In Ecosystem, DNA grows a body and brain in a simulated ocean.
It offers population charts and phylogenetic trees, and species from Steam Workshop can be brought into a running world.
**Where they meet Ageforge:** Ageforge keeps doctrine history per house, but has no clade diagram, no population chart
over time and no way to import a species.

### ALIEN (Artificial Life Environment)

*Christian Heinemann and contributors; active through 2026; BSD 3-Clause; first prize at the ALIFE 2024 Virtual
Creatures Competition ([GitHub](https://github.com/chrxh/alien)).*

A GPU particle engine. Cells of 15 types, each running a small network, build offspring cell by cell from gene
blueprints, and the mutation rates evolve too. There is no fitness function. Selection comes from conserved energy
('energy never appears out of nothing'), predation and space. It has a lineage statistics window and a browser for
shared worlds. It can also run headless (alien-cli), and a built-in MCP server lets AI agents drive it. It needs an
NVIDIA GPU of compute capability 7.5 or higher, or an AMD RDNA2 or newer. **Where it meets Ageforge:** Ageforge already
has headless runs and JSON-lines agent seats. It lacks a lineage view and a way to share worlds.

### NEAT and rtNEAT

*Kenneth O. Stanley, Risto Miikkulainen (rtNEAT with Bobby D. Bryant); 2002 and 2005.*

NEAT gives every new connection gene a global innovation number, so crossover can line up genes by number. Species form
by compatibility distance, c1 E/N + c2 D/N + c3 W, against a threshold (published values 1.0, 1.0, 0.4 and 3.0,
population 150). Fitness is divided by species size. A species with no improvement in 15 generations stops breeding.
Networks start minimal ([NEAT 2002](https://nn.cs.utexas.edu/downloads/papers/stanley.ec02.pdf)). rtNEAT removes the
worst agent by adjusted fitness among those older than a minimum time, and adjusts the threshold to hold a target number
of species ([rtNEAT 2005](https://nn.cs.utexas.edu/downloads/papers/stanley.ieeetec05.pdf)).

**Lessons.** New structure lowers fitness at first, so it needs protection. The ablation study (2002, summarised in
section 3.5 of the 2005 paper) found that markings, speciation and the minimal start were all needed and depended on
each other. Removing agents by unadjusted fitness would kill new species at birth. Without diversity maintenance, 'a
homogeneous population would make the game boring'. **Where it meets Ageforge:** house minds have a fixed topology, no
crossover and no species. `Mlp::distance` exists but only tests call it. A new mind's quiet output layer matches NEAT's
start that preserves function.

### Evolutionary activity statistics (Bedau and Packard)

*Mark A. Bedau, Norman H. Packard; 1992 onward; extended by Channon, Skusa and others
([paper](https://people.reed.edu/~mab/publications/papers/alife2.pdf)).*

Each gene carries a usage counter that resets on mutation and is otherwise inherited, so usage builds up along a
lineage. Evolutionary activity A(t) is how steeply net persistence P(t,u), the fraction of genes with usage of at least
u, falls off at a reference u0 (75 in the example). Peaks mark waves of useful genes bursting past u0. A neutral
'shadow' run, in which selection is replaced by random choice, is subtracted to remove drift ([MODES
2019](https://par.nsf.gov/servlets/purl/10104628)). **Lessons:** the measure counts stabilising selection as activity.
Channon therefore switched from the mean to the median, and shadows are hard to build because every selective event has
to be isolated. Flow-Lenia's 2025 journal paper still uses the framework
([DeepMind](https://deepmind.google/research/publications/106327/)). **Where it meets Ageforge:** house records already
hold lineage, generation, the founding doctrine and history. Because worlds replay exactly, a shadow line could run on
its own random-number generator.

### MODES toolbox

*Dolson, Vostinar, Wiser, Ofria; Artificial Life 25(1), 2019 ([paper](https://par.nsf.gov/servlets/purl/10104628)); the
code is in the Empirical library per the [companion repository](https://github.com/emilydolson/modes-toolbox-paper).*

MODES defines four cheap metrics over components that pass a persistence filter, meaning they still have descendants t
generations later:

- change: components new since the last time point;
- novelty: components never seen before;
- ecology: the Shannon entropy of the components;
- complexity: informative sites, found by knockout.

The authors say most efforts to label systems open-ended 'have largely been unproductive', and treat open-endedness as a
continuum. The filter does not remove drift the way a shadow does (section 3.1.1). **Where it meets Ageforge:** these
metrics can be computed directly for doctrines, with quantised leanings as the components.

### MAP-Elites and novelty search

*Mouret and Clune, 2015 ([arXiv](https://arxiv.org/pdf/1504.04909)); Lehman and Stanley, Evolutionary Computation 2011
([paper](https://www.cs.swarthmore.edu/~meeden/cs81/f17/papers/lehman_ecj11.pdf)).*

MAP-Elites keeps the best solution in each cell of a grid over chosen features. It picks a random elite, mutates it, and
stores the child if the cell is empty or the child is better. It reports coverage and reliability, and its lineages show
long stepping-stone paths across the map. Cells are looked up in O(1) time instead of searching for nearest neighbours.
Novelty search rewards a behaviour's mean distance to its k nearest neighbours in the population plus an archive. Its
authors argue the measure must be fitted to the domain, like a fitness function. Mouret and Clune report that a
population on its own cycles, that an archive limits the cycling without stopping it, and that keeping both needs many
parameters, so MAP-Elites keeps only an archive. **Where they meet Ageforge:** nothing searches over seeds or settings.
Because worlds replay byte for byte, a seed and its settings fully describe an elite world.

### ASAL and ASAL++

*Kumar, Lu, Kirsch, Tang, Stanley, Isola, Ha (MIT, Sakana AI and others); Dec 2024, revised 16 May 2025; code at
SakanaAI/asal, Apache-2.0 ([arXiv](https://arxiv.org/html/2412.17799)). ASAL++ by Baid, Erlebach, Hellegouarch and
Wieser, Sept 2025 (ALIFE 2025) ([ASAL++](https://arxiv.org/html/2509.22447)).*

A vision-language model (mainly CLIP) scores rendered frames, and the parameter search aims at a text target, at
open-endedness, or at illumination (spreading a set of simulations apart). The open-endedness score minimises each
frame's greatest similarity to any earlier frame. A brute-force search over all 262,144 Life-like rules put Conway's
Life in the top 5%. The authors did not run open-endedness search on Lenia or Boids because novelty was hard to sustain
there. They call the score a proxy. ASAL++ adds Gemma-3 4B, which proposes the next target from the run's visual
history. Novelty is scored quantitatively and coherence is judged by eye ([ASAL++](https://arxiv.org/html/2509.22447)).
**Where it meets Ageforge:** the analogue is embeddings of century summaries, scored by a tool outside the core.

### Polyworld and Avida

*Yaeger, Griffith and Sporns, 2011 ([ar5iv](https://ar5iv.labs.arxiv.org/html/1112.4906)); Lenski, Ofria, Pennock and
Adami, Nature 2003
([paper](https://www.cs.princeton.edu/courses/archive/fall24/cos597C/bib/598-2017/adami03Nature.pdf)).*

Polyworld's lockstep null run replays the same births and deaths at the same times, but picks parents and victims at
random. Population statistics stay identical and selection is removed. Over ten paired runs, the passive runs overtook
the driven ones near step 7,000 as genome bits drifted towards 50/50. Using complexity itself as the fitness gave
stereotyped spinning. In Avida, programs earn CPU time for logic functions. With some simpler functions unrewarded, 124
of 360 populations still evolved EQU; with only EQU rewarded, none of 50 did. In three cases EQU depended on a mutation
that was harmful when it appeared. **Where they meet Ageforge:** a lockstep shadow maps one to one onto house doctrines,
and Ageforge's `DRIFT_PULL` already guards against Polyworld's drift.

### Evolved Virtual Creatures (Karl Sims)

*Karl Sims, Thinking Machines; 1994; finished. No later physics-based creatures; Galápagos (1997) is an
interactive-evolution installation ([karlsims.com](https://www.karlsims.com/)).*

Bodies (graphs of jointed blocks) and nested neural controllers evolve together in rigid-body physics ([SIGGRAPH
1994](https://www.karlsims.com/papers/siggraph94.pdf)). The fitness functions were shaped against shortcuts. Swimming
uses maximum distance from the start, so circling earns nothing. Walking ignores vertical velocity and lets the body
settle first. The population is 300 with a survival ratio of 1/5, and mutation is scaled so that at least one mutation
occurs per graph on average. In the cube contest, f1 = 1 + (d2 - d1)/(d1 + d2), so the margin of victory counts, and
diagonal start zones 'help prevent the inelegant strategy of simply falling over onto the cube' ([ALife IV
1994](https://www.karlsims.com/papers/alife94.pdf)).

**Lessons.** Any physics bug that leaks energy 'will inevitably be discovered and exploited'. Creatures harvested 'free
energy' from an Euler integrator, and jumpers 'popped airborne like impossibly-strong grasshoppers' through a collision
bug. Once those were patched they evolved locomotion 'that did not violate the laws of physics' ([Lehman et
al.](https://arxiv.org/pdf/1803.03453v4)). The project page links outtakes 'in which unexpected methods of cheating were
discovered' ([project page](https://www.karlsims.com/evolved-virtual-creatures.html)). In some co-evolution runs, 'one
species kept a consistent lead with the other species only providing temporary challenges'. A single population 'often
converges toward homogeneity'. **Where it meets Ageforge:** Ageforge's rules play the part of Sims's physics. A house's
only filter is keeping a throne, and the hero guilds have an explicit reward (renown 10, alive 0.05, slain -5).

### Digital Red Queen (DRQ)

*Kumar, Bahlous-Boldi, Sharma, Isola, Risi, Tang, Ha (Sakana AI with MIT); arXiv 6 Jan 2026
([arXiv](https://arxiv.org/abs/2601.03335); [Sakana](https://sakana.ai/drq/); [code](https://github.com/SakanaAI/drq)).*

A language model writes Core War warriors. In round t, a warrior is evolved to maximise expected fitness against the
last K champions, which are frozen. K=10 is labelled 'full DRQ'. Each round runs MAP-Elites, and a one-cell archive
'significantly reduces optimization performance' ([report](https://pub.sakana.ai/drq)). A warrior's phenotype is its
fitness against 317 held-out human warriors, and its genotype is an embedding of its code. Across 96 runs the spread of
phenotypes falls while the spread of genotypes stays flat. This is a weak attractor that shows only in aggregate. Going
from K=1 to K=10 cut cyclic triplets by 77% ([HTML](https://arxiv.org/html/2601.03335)). On a separate 294-warrior set,
specialists together defeated 89.1%, but a single one defeated or tied only 27.9% on average. A third-party follow-up,
DEI, credits a gain at equal budget to mixing models rather than to parallelism ([arXiv
2605.27130](https://arxiv.org/abs/2605.27130)). DRQ lists 'many agents simultaneously co-evolve within a shared
ecosystem' as future work. **Where it meets Ageforge:** that future-work setting is what Ageforge already runs. Yet it
prints only the mean doctrine at one reference situation.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| The Universim | Crytivo god game on small spherical planets; Early Access Aug 2018, 1.0 on 22 Jan 2024 | 'You implant the idea and see what they do with it', the same stance as Ageforge's yearly leanings for seats | [Game Developer](https://www.gamedeveloper.com/game-platforms/how-i-the-universim-i-s-god-game-twist-charmed-early-access-players), [Crytivo](https://www.gamespress.com/en-US/The-Universim-10-is-now-Live-on-Steam) |
| Biosphere Simulator | Unreleased 2026 ioStudios planet game, microbes to an interstellar exit | Oxygen links climate and life ('the largest animals suffocate first'). Dynasties and Fossil Record views come close to Ageforge's books. Store claims only | [Steam](https://store.steampowered.com/app/4606790) |
| SimLife | Maxis, 1992; plants and animals edited 'at the genetic level' | No gene model can be checked | [Wikipedia](https://en.wikipedia.org/wiki/SimLife) |
| Equilinox | ThinMatrix, 2018; 93% of 2,112 reviews positive | Evolution as a reward economy, not selection. Low relevance | [Steam](https://store.steampowered.com/app/853550/Equilinox/) |
| Cell to Singularity | Idle clicker; Steam release 3 Nov 2021, Reality Reboot Nov 2025 | A scripted ladder with prestige resets. Low relevance | [Wikipedia](https://en.wikipedia.org/wiki/Cell_to_Singularity) |
| E.V.O.: Search for Eden | Almanic and Enix, 1992 to 1993 | Fixed eras and body parts bought with points. Nintendo Power found collecting power-ups 'tedious' | [Wikipedia](https://en.wikipedia.org/wiki/E.V.O.:_Search_for_Eden) |
| Ancestors: The Humankind Odyssey | Panache, 2019; remaster dated 8 Dec 2026 (Switch 2, PS5, Xbox Series; Fictions) | Play passes to another clan member at death, like a seat passing to the heir | [Wikipedia](https://en.wikipedia.org/wiki/Ancestors:_The_Humankind_Odyssey) |
| The Life Engine | Max Robinson; grid organisms of typed cells; GPL-3.0 | Lifespan is cell count times one multiplier, so large organisms cannot live forever | [GitHub](https://github.com/MaxRobinsonTheGreat/LifeEngine) |
| Cell Lab | Petter Säterskog; Android cell-programming puzzles | An environment plus its genomes is one shareable 'Experiment', like map plus settings plus seed. Blog entry 9 leaned towards removing UV because it was frustrating | [site](https://www.cell-lab.net/) |
| Niche | Stray Fawn Studio; breeding a tribe of animals | Dominant gene shown, recessive gene carried below it. About 300 teachers use it | [site](https://niche-game.com/), [interview](https://thenakedscientists.com/articles/interviews/niche-population-genetics-video-game) |
| Primer's selection videos | 2018 explainer videos (author unconfirmed); archived Blender code | A cost of size^3 x speed^2 shown on screen makes trade-offs readable | [transcript](https://rosetta.to/u/primerblobs/simulating-natural-selection), [code](https://github.com/Helpsypoo/primer) |
| Evolution (Keiwan) | Player builds a body and evolves its brain for a task; source-available, Unity 6000.2.2f1 | An explicit task fitness, the opposite of open-ended selection by throne | [site](https://keiwando.com/evolution/), [GitHub](https://github.com/keiwando/evolution) |
| Tierra | Thomas S. Ray, 1990s | Parasites and then immune hosts arose from a single ancestor | [photoessay](https://web.stanford.edu/class/sts129/Alife/html/Tierra.htm) |
| POET | Wang, Lehman, Clune, Stanley, 2019 | Admits a new environment only if it is neither too hard nor too easy, a test for accepting presets | [arXiv](https://arxiv.org/pdf/1901.01753) |
| JaxLife | Lu, Beukman, Matthews, Foerster, 2024 | Networks inherited with noise, the nearest thing here to house doctrines. Results vary widely with the starting conditions | [arXiv](https://arxiv.org/html/2409.00853) |
| Flow-Lenia | Plantec et al.; Artificial Life 31(2), 2025 | Rule parameters travel with mass. The paper uses activity statistics | [ar5iv](https://ar5iv.labs.arxiv.org/html/2212.07906), [Crossref](https://api.crossref.org/works/10.1162/ARTL_A_00471) |
| Open-endedness position paper | Hughes et al., Google DeepMind, 2024 | A system is open-ended if its output stays novel to an observer yet learnable from history, a test for chronicles | [arXiv](https://arxiv.org/html/2406.04268) |

## What holds across the family

- **Without resistance, a population converges on one winner.** Gene Pool's dominant pool takes over
  ([chapter](https://www.ventrella.com/Alife/GenePool.pdf)). Sims's populations converge within a run
  ([SIGGRAPH](https://www.karlsims.com/papers/siggraph94.pdf)). NEAT needed speciation to stop this
  ([2005](https://nn.cs.utexas.edu/downloads/papers/stanley.ieeetec05.pdf)). DRQ finds a behavioural attractor
  ([HTML](https://arxiv.org/html/2601.03335)). Ageforge's one house on 41 of 49 thrones resembles this pattern. Whether
  doctrine selection causes it is untested.
- **Raw evolution is filtered before it is counted.** The Sapling has a population threshold, Thrive a minimum viable
  population, and MODES a persistence filter.
- **Selection exploits the rules.** Sims's creatures exploited the physics engine. DRQ's single-opponent specialists
  were brittle and, its authors say, likely overfit.
- **A claim about selection needs a control run.** Examples are Bedau's shadow run, Polyworld's lockstep run, Avida's
  EQU-only control and DRQ's ablations.
- **Readability is both the weak spot and the fix.** SimEarth's species vanish for unclear reasons. The Sapling replaced
  its cladogram with a chronogram. Thrive, Species, Ecosystem and ALIEN show trees or lineages. Gene Pool and Biogenesis
  surface dramas and record holders.
- **Climate is coupled to life.** Planetary Life uses tolerance ranges, Thrive oxygen, Daisyworld albedo, and Biogenesis
  a CO2 budget.
- **The late stage is the long pole.** Planetary Life's civilisation stage is unreleased, Thrive has finished one stage
  of nine, Spore's stages were judged thin, and Species' Early Access ran over its estimate.
- **Determinism is optional or added late.** It is opt-in in biosim4, and came only with 1.9.0 in Thrive.

## Where Ageforge stands

Ahead of the family:

- Predation saturates and is capped at two-fifths of a prey population per year (`ecology.rs`). Planetary Life's
  reviewers complain that predators eat everything to extinction
  ([reviews](https://steamcommunity.com/app/2471970/reviews/?browsefilter=toprated&l=english)), and Thrive had to patch
  overly frequent extinctions ([update](https://www.revolutionarygamesstudio.com/progress-update-1-24-2026)).
- Civilisation and wildlife affect each other in both directions, where Planetary Life's devlog has a one-way
  multiplier. Its civilisation layer, one continuous simulation, is deeper than any civilisation stage here, and
  Planetary Life's stage is unreleased.
- Policies evolve: house doctrines are inherited with change and selected by throne loss. None of the civilisation
  stages read here evolve their policies.
- Every act goes into the world's record and replays byte for byte. biosim4's determinism is opt-in, and Thrive only
  added run seeds in 1.9.0.
- Every world is calibrated against pre-modern history. biosim4 logs only internal diversity and survival.
- Drift is controlled and measured: `DRIFT_PULL` 0.006 gives a lineage memory half-life of about 115 reigns, which
  addresses the passive drift Polyworld found.
- Many lineages co-evolve in one shared world. Sims proposed that as future work, and so does DRQ.
- Mate preference is heritable per house. In Gene Pool it is one global setting.

Behind the family:

- The player cannot act on the climate during a run (its swing and its eruptions can be set at the founding, in the
  world-settings pull request), and the climate does not act on wildlife.
- On main the new-world screen offers no planet controls, unlike the Sapling's sliders and SimEarth's panels. The
  world-settings pull request adds land share, landmasses, island chains, rainfall, mountains and weather, all fixed at
  the founding.
- New breeds face no viability test.
- There are no lineage trees, population charts, diversity or activity measures, or control runs.
- Nothing searches over seeds or settings.
- Species and doctrines cannot be shared or imported.

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Calibration band for throne concentration, by house and by mind lineage | Sims (ALife IV Fig. 8c), DRQ | `game/src/books.rs` calibration_bands; the three-world test | 5 | S | Measurement only; the historical range must be sourced; may fail current seeds |
| Shadow doctrines: a neutral lockstep line on its own generator | Polyworld, Bedau and Packard, Avida | `minds.rs`; `engine.rs` beside mind_rng; calibration book | 5 | M | Must not touch mind_rng or the world generator; hashed book output changes |
| Clade tree of house doctrines, plus a nature book (breed chronogram, food web, habitat map) | Sapling, Species, Ecosystem, ALIEN, Biosphere Simulator | `game/src` books and map layers; `ecology.rs` origin, peak, extinct; `HouseMind` fields | 5 | M | Display only; fold large trees; lead with time |
| Climate drives wildlife through species tolerance | Planetary Life, Thrive, SimEarth, Biosphere Simulator | `ecology.rs` capacity_into; `climate.rs` | 4 | M | Rules bump, new golden hashes; cap yearly losses |
| Climate acts in god mode (warm or cold age, eruption, wet or dry run) | Planetary Life, SimEarth, Sapling, Biosphere Simulator | `godmode.rs`; `climate.rs` setters | 4 | S | New act kinds in the record; check the save version |
| Climate and nature settings and presets (drift, eruption rate, breed rate and cap) | Sapling, Thrive, Planetary Life, SimEarth | `climate.rs` constants; `speciate()`; the world settings | 4 | S | Part of the record and hash; defaults must reproduce today's worlds |
| Doctrine diversity and fingerprint: spread across ruling houses, behaviour on a fixed panel of situations, weight distance against behaviour distance, NEAT-style species count | biosim4, DRQ, NEAT and rtNEAT | `minds.rs` beside doctrine() and `Mlp::distance`; `books.rs` minds section | 4 | S | Read-only, draws nothing; the panel biases the measure, so version it |
| MODES change, novelty and ecology for doctrines, with Channon's median activity | MODES, Bedau and Packard, Flow-Lenia | Read-only function; calibration book | 4 | M | Quantisation sets the numbers; pair with the shadow line |
| Silenced-minds ablation on the 640 by 360 seed | DRQ, Sims | `State::lean` readers; bench test | 4 | M | Off by default; keep mind_rng draws identical; slow |
| Per-reign selection report: what keeping a throne selects for | Sims, Lehman et al. | `mind_on_reign`; `state.rs`; calibration | 4 | M | Save format if persisted; correlation, not cause |
| MAP-Elites atlas of settings for presets | MAP-Elites, Gravina et al. 2019, POET | New tool over core; metrics | 4 | L | Compute cost; a rules bump invalidates the atlas |
| Test a new breed before announcing it | Thrive, Sapling | `speciate()`, ecology_year | 3 | S | Rules bump; keep the draw order |
| Record holders and mini-dramas on the news desk | Gene Pool, Biogenesis | News desk; `minds.rs`, `people.rs`, `ecology.rs` | 3 | S | Read-only |
| History stall detector by historical novelty | ASAL, novelty search, Hughes et al. | Beside metrics; a stop condition for watched runs | 3 | S | Normalise the descriptor |
| Offline scoring of chronicles with embeddings | ASAL, ASAL++ | Script under research/ | 3 | M | Never feed it back into the simulation |
| Offline exploit hunt: evolve a doctrine against its last K champions on a seed panel | DRQ, Sims | New tool under game/ | 3 | L | Costly; never writes into a world |
| Audit the hero guild reward for renown farming | Sims, DRQ | `heroes.rs`; minds.md | 3 | S | Read-only |
| Seed-panel convergence study of winning doctrines | DRQ | Bench script | 3 | M | Weak effect; needs many seeds |
| Export, edit and import doctrines and species | Biogenesis, Cell Lab, Ecosystem, ALIEN | `godmode.rs`; `HouseMind` serialisation | 3 | M | Every import recorded; clamp weights |
| Expression stage and hidden carriage for ordinary traits | Creatures, Niche | `state.rs` inheritance; `tables.rs` | 3 | M | Outcome and save format change |
| Bloodline feature in marriage minds | Gene Pool | `MATCH_FEATURES` | 3 | S | Rules bump; bloodline inflation |
| Moving climate belts in long ages | SimEarth, Sapling, Biosphere Simulator | `setup_ecology`; `climate.rs` | 3 | M | Biome is read widely |
| Two-parent doctrines only where lineages align | NEAT | `ensure_mind` | 2 | S | Rules bump; needs a lineage root id |
| Land cover feeds back into rain (Daisyworld loop) | Daisyworld, SimEarth | `climate.rs`; `ecology.rs` | 2 | M | Calibration |
| Note in minds.md when unrelated houses rule alike | DRQ | `books.rs`; `explain.rs` | 2 | S | Chronicle text would need a rules bump |
| Awaken a beast as a people (god act) | WorldBox, SimEarth, Biosphere Simulator | `godmode.rs`; PEOPLES | 2 | L | Touches everything keyed on the four peoples |

Three ideas were left out because their premise about an outside project did not hold. A frequency-dependent penalty
against monoculture: Ventrella's remedy is environmental. Beast species that adapt by Thrive's 'keep the best, or none':
no source shows that rule. Doctrine drift scaled by reign length: rtNEAT's minimum time governs removal, not mutation.

## Not confirmed

- **Planetary Life:** the US price and Godot engine (search snippet only); only 10 reviews were read.
- **Thrive:** the year of 1.9.0 is inferred; the 0.6.3 prototypes of later stages, slower oxygen build-up, the details
  of the patch map and the rules for splitting species are seen only in snippets.
- **Other games:**
  - SimEarth's manual details, Spore's mapping of consequence traits and SimLife's gene model are not in the sources
    read.
  - The GameStar and Game8 verdicts on The Universim could not be opened.
  - Cell to Singularity's Steam page and the complaints about WorldBox's genes (community posts) were not opened.
  - Whether the Ancestors remaster actually launched is unconfirmed.
- **Evolution sandboxes and tools:**
  - How Species tells species apart, and how later Creatures games changed.
  - Niche's inbreeding and immunity rules and its release date.
  - The Life Engine's evolving mutation rate, and Gene Pool's source and date.
  - How biosim4 computes genome similarity, and when ALIEN gained its MCP server and command-line tool.
  - Keiwan's release years, and the author of Primer's videos.
- **Research systems:**
  - NEAT's add-node rates, novelty search's k, and POET's and JaxLife's thresholds.
  - The often-quoted details of Tierra, and Flow-Lenia's ALIFE 2023 venue.
  - DRQ's round count and its GECCO 2026 listing; its paper repository returned 404.
  - The Sims bloopers video was not viewed. The paddle story comes only from a 1995 press piece.
- **Seen only in search results:**
  - Sipho, Adapt, Intelligent Design, Evolution Survival and EvoLife.
  - soul Interface, Substrate: Emergence and SquareLife.
  - DarwinBots, Critterding, Echo, Framsticks and HyperNEAT.
  - 'Evolving Many Worlds' (arXiv 2604.11248), ShinkaEvolve and the other 2025 to 2026 preprints.
- **Read but left out:**
  - Primordialis (store page read) was left out as a cell-built roguelike rather than an evolution simulator.
  - carykh's simulators: an evolv.io fork README was read, but it gave only the author, Processing and the 2016 video
    date.
- **About Ageforge itself:** whether the calibration book is hashed, whether doctrine selection drives the tyranny of
  child rulers, and whether any band already measures throne concentration.
- **Removed during checking (no entry was dropped):**
  - WorldBox's Monolith 'altering genes', and 'others capture them'.
  - Thrive's 'species with no leaf lose their niche', regions of patches and 'adopt it (or none)'.
  - Creatures 'shipped without it', and Gene Pool's 'not a bug'.
  - The link between Sims and DRQ, Niche's 'new blood', and Cell Lab's 'player-triggered mutation'.

## Sources

- [Planetary Life on Steam](https://store.steampowered.com/app/2471970/Planetary_Life)
- [Planetary Life news from Oct
  2025](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=25&maxlength=1500)
- [Planetary Life news to Oct
  2025](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2471970&count=40&maxlength=1500&enddate=1759400000)
- [Planetary Life reviews](https://steamcommunity.com/app/2471970/reviews/?browsefilter=toprated&l=english)
- [Automaton on Planetary Life](https://automaton-media.com/articles/newsjp/planetary-life-20250819-354004/)
- [Thrive Miche.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/Miche.cs)
- [Thrive
  ModifyExistingSpecies.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/steps/ModifyExistingSpecies.cs)
- [Thrive selection
  pressures](https://github.com/Revolutionary-Games/Thrive/tree/master/src/auto-evo/selection_pressure)
- [Thrive auto-evo steps](https://github.com/Revolutionary-Games/Thrive/tree/master/src/auto-evo/steps)
- [Thrive releases](https://github.com/Revolutionary-Games/Thrive/releases)
- [Thrive 1.9.0 notes](https://github.com/Revolutionary-Games/Thrive/releases/tag/v1.9.0)
- [Thrive Devblog 20](https://revolutionarygamesstudio.com/devblog-20-lets-try-to-solve-evolution/)
- [Thrive Devblog 33](https://www.revolutionarygamesstudio.com/devblog-33-a-whole-new-world)
- [Thrive Devblog 34](https://www.revolutionarygamesstudio.com/devblog-34-sticky-phylogeny)
- [Thrive Devblog 43](https://www.revolutionarygamesstudio.com/devblog-43-meshes-and-miches)
- [Thrive Devblog 44](https://www.revolutionarygamesstudio.com/devblog-44-oxygenating)
- [Thrive Devblog 50](https://revolutionarygames.itch.io/thrive/devlog/1145479/devblog-50-microbe-stage-complete)
- [Thrive progress update, Jan 2025](https://revolutionarygamesstudio.com/progress-update-01-25-2025/)
- [Thrive progress update, Jan 2026](https://www.revolutionarygamesstudio.com/progress-update-1-24-2026)
- [Thrive wiki, Procedural Evolution](https://wiki.revolutionarygamesstudio.com/wiki/Procedural_Evolution)
- [The Sapling on Steam](https://store.steampowered.com/app/997380/The_Sapling)
- [The Sapling news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=997380&count=12&maxlength=2000)
- [WorldBox on Steam](https://store.steampowered.com/app/1206560/WorldBox__God_Simulator/)
- [WorldBox news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=15&maxlength=2500)
- [Automaton on WorldBox 0.50](https://automaton-media.com/articles/newsjp/sandbox-worldbox-20250403-334104/)
- [SimEarth, Wikipedia](https://en.wikipedia.org/wiki/SimEarth)
- [Daisyworld paper,
  1983](https://www.jameslovelock.org/biological-homeostasis-of-the-global-environment-the-parable-of-daisyworld/)
- [Bice STELLA tutorial](https://personal.ems.psu.edu/~dmb53/DaveSTELLA/entrance.htm)
- [Daisyworld course page](https://personal.ems.psu.edu/~dmb53/Earth_System_Models/Daisyworld_Expl.html)
- [Spore, Wikipedia](https://en.wikipedia.org/wiki/Spore_(2008_video_game))
- [Spore on Steam](https://store.steampowered.com/app/17390/SPORE/)
- [biosim4 repository](https://github.com/davidrmiller/biosim4)
- [biosim4 ini](https://raw.githubusercontent.com/davidrmiller/biosim4/main/biosim4.ini)
- [biosim4 genome.cpp](https://raw.githubusercontent.com/davidrmiller/biosim4/main/src/genome.cpp)
- [biosim4 genome-neurons.h](https://raw.githubusercontent.com/davidrmiller/biosim4/main/src/genome-neurons.h)
- [Creatures technical report](https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp434.pdf)
- [Gene Pool chapter](https://www.ventrella.com/Alife/GenePool.pdf)
- [Gene Pool About page](https://www.ventrella.com/GenePool/About.html)
- [Clusters](https://ventrella.com/Clusters/intro.html)
- [Biogenesis manual](https://biogenesis.sourceforge.net/manual.en.php)
- [Biogenesis downloads](https://biogenesis.sourceforge.net/downloads.en.php)
- [Species on Steam](https://store.steampowered.com/app/774541)
- [Species developer post](https://steamcommunity.com/app/774541/discussions/0/1734342161860132459)
- [Ecosystem on Steam](https://store.steampowered.com/app/1133120)
- [ALIEN repository](https://github.com/chrxh/alien)
- [NEAT 2002](https://nn.cs.utexas.edu/downloads/papers/stanley.ec02.pdf)
- [rtNEAT 2005](https://nn.cs.utexas.edu/downloads/papers/stanley.ieeetec05.pdf)
- [Bedau and Packard](https://people.reed.edu/~mab/publications/papers/alife2.pdf)
- [MODES 2019](https://par.nsf.gov/servlets/purl/10104628)
- [MODES companion repository](https://github.com/emilydolson/modes-toolbox-paper)
- [Flow-Lenia 2025, DeepMind](https://deepmind.google/research/publications/106327/)
- [Flow-Lenia preprint](https://ar5iv.labs.arxiv.org/html/2212.07906)
- [Flow-Lenia journal record](https://api.crossref.org/works/10.1162/ARTL_A_00471)
- [MAP-Elites](https://arxiv.org/pdf/1504.04909)
- [Novelty search 2011](https://www.cs.swarthmore.edu/~meeden/cs81/f17/papers/lehman_ecj11.pdf)
- [ASAL](https://arxiv.org/html/2412.17799)
- [ASAL++](https://arxiv.org/html/2509.22447)
- [Polyworld complexity study](https://ar5iv.labs.arxiv.org/html/1112.4906)
- [Avida, Nature 2003](https://www.cs.princeton.edu/courses/archive/fall24/cos597C/bib/598-2017/adami03Nature.pdf)
- [Karl Sims home page](https://www.karlsims.com/)
- [Evolved Virtual Creatures page](https://www.karlsims.com/evolved-virtual-creatures.html)
- [Sims SIGGRAPH 1994](https://www.karlsims.com/papers/siggraph94.pdf)
- [Sims ALife IV 1994](https://www.karlsims.com/papers/alife94.pdf)
- [The Surprising Creativity of Digital Evolution](https://arxiv.org/pdf/1803.03453v4)
- [DRQ arXiv](https://arxiv.org/abs/2601.03335)
- [DRQ HTML](https://arxiv.org/html/2601.03335)
- [DRQ Sakana page](https://sakana.ai/drq/)
- [DRQ technical report](https://pub.sakana.ai/drq)
- [DRQ code](https://github.com/SakanaAI/drq)
- [DEI](https://arxiv.org/abs/2605.27130)
- [The Universim, Game
  Developer](https://www.gamedeveloper.com/game-platforms/how-i-the-universim-i-s-god-game-twist-charmed-early-access-players)
- [The Universim 1.0 release](https://www.gamespress.com/en-US/The-Universim-10-is-now-Live-on-Steam)
- [Biosphere Simulator on Steam](https://store.steampowered.com/app/4606790)
- [SimLife, Wikipedia](https://en.wikipedia.org/wiki/SimLife)
- [Equilinox on Steam](https://store.steampowered.com/app/853550/Equilinox/)
- [Cell to Singularity, Wikipedia](https://en.wikipedia.org/wiki/Cell_to_Singularity)
- [E.V.O., Wikipedia](https://en.wikipedia.org/wiki/E.V.O.:_Search_for_Eden)
- [Ancestors, Wikipedia](https://en.wikipedia.org/wiki/Ancestors:_The_Humankind_Odyssey)
- [The Life Engine](https://github.com/MaxRobinsonTheGreat/LifeEngine)
- [Cell Lab](https://www.cell-lab.net/)
- [Niche](https://niche-game.com/)
- [Niche interview](https://thenakedscientists.com/articles/interviews/niche-population-genetics-video-game)
- [Primer transcript](https://rosetta.to/u/primerblobs/simulating-natural-selection)
- [Primer code](https://github.com/Helpsypoo/primer)
- [Keiwan Evolution site](https://keiwando.com/evolution/)
- [Keiwan Evolution repository](https://github.com/keiwando/evolution)
- [Tierra photoessay](https://web.stanford.edu/class/sts129/Alife/html/Tierra.htm)
- [POET](https://arxiv.org/pdf/1901.01753)
- [JaxLife](https://arxiv.org/html/2409.00853)
- [Hughes et al. 2024](https://arxiv.org/html/2406.04268)
- arXiv 1907.04053 (Gravina et al. 2019)
