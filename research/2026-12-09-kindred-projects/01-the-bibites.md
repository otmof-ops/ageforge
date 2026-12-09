# The Bibites

The Bibites is an artificial life sandbox in which small 2D creatures carry a genome of real-valued genes and an
evolvable neural network brain, eat plant and meat pellets in a physics world, lay eggs and die. Nothing is scored:
selection comes only from who reproduces. Léo Caussan started it in 2017
([thebibites.com](https://www.thebibites.com/)), kept a devlog on itch.io from January 2020 ([itch.io
devlog](https://thebibites.itch.io/the-bibites/devlog)), and Omnia Studios took it into Steam Early Access on 4 March
2025 as The Bibites: Digital Life ([Steam](https://store.steampowered.com/app/2736860/The_Bibites_Digital_Life)). The
stable branch is 0.6.3.1 (17 March 2026, [0.6.3.1
patch](https://thebibites.itch.io/the-bibites/devlog/1461667/the-bibites-0631-patch)). A ground-up rebuild called BIOME,
the future 0.7, is in Patreon alphas ([news #2](https://www.thebibites.com/news/2-getting-into-the-swing-of-things/)),
and multiplayer realms are in 0.6.2 Alpha 2 ([news
#4](https://www.thebibites.com/news/4-biome-multiplayer-alphas-and-the-last-chapter-to-tourney-two/)). It is the
reference point here because it is a well-documented shipped game in which inherited neural networks are changed by
mutation and selected only by who reproduces, which is what Ageforge's house doctrines do on a smaller scale, and
because its settings, lineage views and statistics answer questions Ageforge's world settings and books are now facing.

## How it works

### The genome

A species template is JSON. Its genes are a flat map from name to float, beside the keys name, speciesName, description,
generation, version, isOfficial, nodes and synapses (the 0.6.3.1 build's files). The 0.6.3.1 build ships at least 14
templates (the 0.6.3.1 build's files). There are 35 genes. The Basic bibite's values include (Basic bibite template, in
the build's `resources.assets`):

- Timing: LayTime 15, BroodTime 20, HatchTime 10.
- Body: SizeRatio 1.0, SpeedRatio 1.0, colour 0.1 on each channel, Diet 0.3, EyeOffset 0.5.
- Senses: ViewAngle 180, ViewRadius 75, PheroSense 160, ClockSpeed 1.0.
- Growth: GrowthScale 0.35, GrowthMaturityFactor 2.0, GrowthMaturityExponent 1.0.
- Mutation: MutationAmountSigma 0.025, AverageMutationNumber 4.0, BrainMutationSigma 0.1, BrainAverageMutation 2.0.
- Five herd genes, seven organ genes, FatStorageThreshold 0.5 and FatStorageDeadband 0.25.

The template text calls the Basic bibite genetically unstable and 'ideal for fast speciation' (Basic bibite template, in
the build's `resources.assets`).

### The brain

A node record is {Type, Index, Inov, Desc, baseActivation} and a synapse record is {Inov, NodeIn, NodeOut, Weight, En}
(template, in the build's `resources.assets`). The Basic bibite has 47 nodes and only 3 synapses (Fullness to Digestion
at 4.07, PlantAngle to Rotate at 1.16, PlantCloseness to Accelerate at -0.40), so evolution starts from a near-empty
brain and grows it. Larger templates reach about 80 nodes (Fibonacci turner); Formica has 79 nodes and 76 synapses, the
most synapses among the tabled templates (Fibonacci turner, in the build's `resources.assets`, the 0.6.3.1 build's
files). One custom template's synapses carry innovation numbers near 970.

It is NEAT-like. The assembly has a global innovation registry (nodeInnovations, connectionInnovations,
AlignInnovationsWithSim), separate mutation operators for neurons (neuronAddChance, neuronRemoveChance,
ChangeNeuronType) and synapses (synapseAddChance, synapseRemoveChance, synapseFlipChance, synapseToggleChance), and
energy costs for brain size (neuronBirthCost, neuronUpkeepCost, synapseBirthCost, synapseUpkeepCost) (the names in the
build's assembly). It differs from NEAT in four ways: no crossover, because reproduction is asexual (The Sex Update is
planned on the [board](https://trello.com/b/9AtvmT8D/the-bibites-development)); no fitness function or fitness sharing;
nodes can be removed; and a node's activation function can itself mutate. Version 0.6.0 removed the Constant node, gave
every node a default activation (bias) and made new connections start nearer 0 ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). Version 0.5.0 kept
connection weights when a node is inserted ([0.5.0
devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)).

Node types run from 0 to 13, and type 0 holds every input (the 0.6.3.1 build's files):

| Type | Outputs of that type |
|---|---|
| 1 | Want2Lay, Digestion, ClkReset, Want2Grow, Want2Heal, Want2Attack, Want2Eat (in some templates) |
| 3 | Accelerate, Rotate, Herding, EggProduction, Grab, Want2Eat (in others) |
| 5 | PhereOut1-3 |

Some node behaviours are published. Mult multiplies its inputs, added in 0.5.0 as 'very useful for state controlling
behavior' ([0.5.0 devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)).
Integrator 'outputs the sum of its activation and its previous output', and Inhibitor 'self-inhibits and gradually
returns to 0 when its activation doesn't change' ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). A Latch exists
([0.6.3.1 patch](https://thebibites.itch.io/the-bibites/devlog/1461667/the-bibites-0631-patch)), and a 'Continuous Latch
Node' is done on the [board](https://trello.com/b/9AtvmT8D/the-bibites-development). These nodes give a brain memory.
The ClockSpeed gene, the Tic and Minute inputs and the ClkReset output give it rhythm.

### The body and its energy

Version 0.6.0 replaced the strength and defence stats with seven organs that compete for body area, set by the 'Weighted
Apportionment Genetic Group' genes: StomachWAG, WombWAG, FatWAG, ArmorWAG, ThroatWAG, MouthMusclesWAG and
MoveMusclesWAG. Growing one organ shrinks the others ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)):

- the stomach stores and digests, and a bigger one digests more at once;
- the womb stores eggs, for bigger clutches or more mature births;
- the throat sets mouth width and the largest pellet swallowed;
- jaw muscles set bite force; move muscles set speed and are costly;
- armour's strength scales with thickness, so small bibites struggle to kill giants;
- the fat space fills with fat.

Every action has an energy price (baseMetabolismCost, baseAccelerationCost, viewRadiusAddedCost, pheromoneProductionCost
and others, the names in the build's assembly). Metabolism scales every system linearly: at 2.0 a bibite moves, digests
and spends twice as fast, and efficiency falls as metabolism rises ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). Digestion scales with
pellet surface area, so chewing speeds it. FatStorageThreshold and FatStorageDeadband set the energy levels at which fat
production and burning start, and the default fat maximum is twice the reserve's base capacity (same source). Version
0.4.1 lowered brain upkeep 'to promote brain size' and fixed a healing cost that allowed 'immortality' ([0.4.1
devlog](https://thebibites.itch.io/the-bibites/devlog/362871/the-bibites-v041)); 0.6.0 'severely nerfed' healing.

### Senses and behaviour

The senses and actions are a fixed set of 47 input descriptions and a list of outputs (the 0.6.3.1 build's files):

- internal state: EnergyRatio, Maturity, LifeRatio, Fullness, Speed, IsGrabbing, AttackedDamage, EggStored, TimeAlive;
- vision of the closest bibite, plant and meat (closeness, angle, count) and the closest bibite's colour;
- time (Tic, Minute) and three pheromone channels (strength, angle, heading);
- later additions: concentration senses, nEggsStored (0.6.0) and RotationSpeed (0.6.2).

Herding is boids gated by the brain. Since 0.3.0 a Herding output scales a built-in flocking force, and genes set its
separation, alignment, cohesion and velocity weights ([0.3.0
devlog](https://thebibites.itch.io/the-bibites/devlog/267509/the-bibites-030-artificial-life-with-herding-and-viruses)).
The brain decides when to flock and the genes decide how, so a complex behaviour stays one small mutation away.

Pheromones come in red, green and blue. The Formica template builds an ant colony on them: the queen marks with green,
workers follow trails, and hidden nodes are named IsQueen, IsWorker and LoyaltyToQueen (the 0.6.3.1 build's files). The
Grab output holds a bibite or pellet, and its strength scales with Diet ([0.5.0
devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)). A bite succeeds
when jaw force separates a chunk across a shear line ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). Since 0.6.2,
collision damage follows transferred impulse ([0.6.2
devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).

### Reproduction and mutation

Since 0.6.0 the womb builds eggs gradually (the EggProduction output) and Want2Lay lays them. A bibite is adult once it
can lay one egg, and stored eggs can be reabsorbed 'with a heavy penalty' ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). Ageing exists and was
rebalanced in 0.6.0, with no numbers published. Since 0.6.3 death leaves a corpse that decays at a rate set by its
former metabolism, looks more and more like meat to others and finally bursts into meat pellets. The stated aim is a
viable path from scavenger to carnivore ([0.6.3
devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)).

The four mutation rates are stored as genes, which suggests they are heritable and could be under selection; no
published source confirms that they mutate. Across the shipped templates AverageMutationNumber runs from 0 to 4 and
MutationAmountSigma from 0 to 0.159, and the Fibonacci turner template sets all four rates to 0 (Fibonacci turner, in
the build's `resources.assets`). Assembly names (NextRelativeGaussianMutation, backgroundMutationChance) suggest a
relative Gaussian step and a world-level background rate (the names in the build's assembly).

### The world, its zones and its settings

Food is pellets of a material, each with cohesiveness and its own decay; 0.5.0 let plants rot. Since 0.5.0 the map is
built from player-placed zones, each with its own pellet material, pellet size, relative fertility and movement ([0.5.0
devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)). Version 0.6.0
added distribution patterns and Zone Groups, which stamp many copies of one template ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). The world edge wraps
or repels. There were over 60 settings as early as 0.3.0, and 0.5.1 added 'Kill Half Of The Population' and 'Remove Half
Of Pellets' buttons ([0.5.1
devlog](https://thebibites.itch.io/the-bibites/devlog/495186/the-bibites-051-performance-usability-and-performances)).
Scenarios are official or player-made, and can be saved (scenario text, in the build's `level1` scene).

Towers act on an area ([0.6.3
devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)). The Rad Tower
raises the mutation level of nearby bibites, so longer exposure gives more mutated young. The Pheromone Tower emits a
chosen scent mix at a chosen heading. A Red Death feature has an area trigger and its own settings, opened to all users
in 0.6.3.1 ([0.6.3.1 patch](https://thebibites.itch.io/the-bibites/devlog/1461667/the-bibites-0631-patch)).

Settings animators (seasons) arrived in 0.6.3. Each is an editable curve over time that multiplies any number of linked
settings, and each setting keeps its own base, so one curve can drive settings of very different scales. The published
example cycles global fertility between 5 and 15 around a base of 10 every 10 hours ([0.6.3
devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)). Players had already
been hand-adding a 'settingsChangers' list to settings files in 0.6.2 ([0.6.2
devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).
Events (meteor, plant bloom, drought, zone drift, radiation) are in progress on the
[board](https://trello.com/b/9AtvmT8D/the-bibites-development).

### Species and lineages

Since 0.6.0 species are assigned and tracked automatically ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). Identifier names
(geneDistance, brainDistance, speciesGeneticSpan, mergeIntoSpecies) suggest the assignment uses both genetic and brain
distance (the names in the build's assembly). Since 0.6.2, a weight mutation counts towards speciation by its relative
change rather than its absolute change ([0.6.2
devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).
Default names are Latinised names of Patreon supporters, and a name the player gives is inherited.

The Lineage Tree shows relatedness with exact appearance and extinction times; the Lineage Mesh shows relative
populations over time. Pruning merges old, irrelevant species into their closest relative, with a setting for how hard.
Favouriting a species makes relatives merge into it as it nears extinction, which the maker calls 'just pushing back the
inevitable'. Species' genes and brains can be compared side by side ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science), [0.6.2
devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).

### The tools for watching

All data is logged every five minutes by default, and older data is 'progressively compressed and merged
logarithmically', so a long run keeps a bounded history. It tracks biomass, counts, age and brain size distributions,
egg laying and historic gene distributions ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). The Biology panel
shows an x-ray of organ sizes.

Selection keys pick a random bibite (R), a random egg (E), the highest generation (G), the oldest (O) or a random zone
(Z). Holding Left Ctrl reselects the same kind of target when this one dies; Insert lays an egg for the selected bibite
and Delete kills it (in-game text, in the build's `level1` scene). Since 0.6.3 a setting delays auto-retargeting so the
player sees the death ([0.6.3
devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)). The Bibite Editor
designs genes and brain, and its tutorial warns that most hand-built bibites 'won't make it to reproduction' (in-game
text, in the build's `level1` scene).

Challenges take a submitted champion through designed trials with stars, high scores and achievements, and players can
write and share their own (in-game text, in the build's `level1` scene). Version 0.6.2 added Steam Workshop sharing of
species, scenarios, challenges and saves ([0.6.2
devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).
Luscus xhybridus won the 2022 Artificial Life Tournament, and its template ships in the build (template text, in the
build's `resources.assets`).

## What its maker has learnt and plans

- **A system the player cannot read loses its place.** Viruses arrived in 0.3.0, spreading 'through the air or through
  touch' ([0.3.0
  devlog](https://thebibites.itch.io/the-bibites/devlog/267509/the-bibites-030-artificial-life-with-herding-and-viruses)),
  were moved to unstable features in 0.5.0 and were removed in 0.6.0 as 'broken, unpopular, and boring' ([0.6.0
  devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). Only vestigial
  names (VirusColor, InfectedRatio) remain in the 0.6.3.1 identifiers (the names in the build's assembly), and 'Rework
  and reintroduce viruses' sits in the board's requests
  ([board](https://trello.com/b/9AtvmT8D/the-bibites-development)).
- **Speed must not change outcomes.** Before 0.6.0 'the law of physics literally changed based on the used time speed',
  so bibites evolved at high speed could die when time returned to normal. Version 0.6.0 moved to a fixed 30 ticks per
  second by default, separate from rendering, and the game can be sped up to 100x ([0.6.0
  devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). Version 0.5.0 had
  already moved time to double precision for long runs ([0.5.0
  devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)), and 0.5.1
  changed vision and pheromone updates to spread their computing load ([0.5.1
  devlog](https://thebibites.itch.io/the-bibites/devlog/495186/the-bibites-051-performance-usability-and-performances)).
- **It is still not deterministic.** 'Seeded RNG for deterministic sims' is a vote item on the
  [board](https://trello.com/b/9AtvmT8D/the-bibites-development), and the Tournament 2 files carry the warning that 'The
  Bibites is not deterministic', so a replay can end differently ([tournament
  files](https://www.thebibites.com/news/official-tournament-2-downloadable-files/)).
- **Feature growth outran maintenance.** The maker apologised for a gap of nearly a year and a half because earlier
  additions had made bug fixing 'a nightmare' ([0.6.0
  devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)).
- **Simpler primitives evolve better.** Folding the Constant node into a per-node default activation made brains simpler
  to evolve and read (0.6.0 devlog). Measuring weight change relatively stopped speciation being dominated by large
  weights ([0.6.2
  devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).
- **The fixed sense and action set became the ceiling.** Bibites 'must follow a fixed structure, especially through
  their systems and their brain', which is 'a little bit too rigid for my tastes' ([Roadmap
  Ep.2](https://thebibites.itch.io/the-bibites/devlog/212025/roadmap-for-the-future-of-the-project-ep2-modules)).

That last lesson led to BIOME, 'Biology Inspired Open-ended Module-based Evolution', announced in 0.6.2 as a ground-up
rebuild on Unity DOTS ([0.6.2
devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).
Each module brings its own neurons and genes. Its alphas have added an inheritance module (a parent's system influences
the child's network), a randomness module (a noise source for the network), swallowing, grabbing and vomiting, and save
and load, with most saves under 20 MB. The maker expects 10 to 100x speed, an estimate rather than a measurement, and 'a
few Alphas to catch up to and then surpass 0.6' ([news
#4](https://www.thebibites.com/news/4-biome-multiplayer-alphas-and-the-last-chapter-to-tourney-two/)). The 0.6.3.1
assembly already carries Burst and Jobs names (the names in the build's assembly).

Multiplayer realms link each user's local simulation to others. In 'Wilds' no one can tamper with physics; in 'Chaos'
'Everything is fair game'. Custom realms with user rules are planned behind a subscription, while official realms stay
free ([news #4](https://www.thebibites.com/news/4-biome-multiplayer-alphas-and-the-last-chapter-to-tourney-two/)).
Planned major features on the board are a Material Overhaul, an Energy Cycle Overhaul, Quantized World Space, Evolving
plants, The Sex Update and Environmental Simulation / Biomes
([board](https://trello.com/b/9AtvmT8D/the-bibites-development)).

The risk is concentration. 'The project stands and falls with one man, Léo' ([first blog
post](https://www.thebibites.com/news/here-we-are-first-blog-post/)), and the August 2026 post reports slow progress and
postponed binding decisions on BIOME ([Slow Progress](https://www.thebibites.com/news/slow-progress/)). The Steam page
read 95% positive of 230 reviews ([Steam](https://store.steampowered.com/app/2736860/The_Bibites_Digital_Life)).

## Around it

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| The Bibites development board | The public, versionless roadmap: requests, vote items, planned, doing, alpha and done. A typical release carries one or two major features and several minor ones. | A model for a public roadmap. It shows players asking for seeded deterministic runs, which Ageforge already has, and for reading aids ('in game wiki') and goals ('Bibite gameplay loop single player'). | [board](https://trello.com/b/9AtvmT8D/the-bibites-development), [road map](https://www.thebibites.com/road-map/) |
| Official Tournament 2 | Submitted bibites run together through themed rounds on 0.6.2.1. Each round's zip holds the contestants, the starting scenario, per-minute autosaves, finalists and the build. Entries were rejected for file problems (file error, PNG only, empty file) or for being below size at maturity, and one contestant was spawned twice by mistake. | Because the game is not deterministic, viewers can inspect a run but not regrow it. Ageforge could publish a seed and a record instead. Round videos also keep the audience between releases ([news #4](https://www.thebibites.com/news/4-biome-multiplayer-alphas-and-the-last-chapter-to-tourney-two/)). | [tournament files](https://www.thebibites.com/news/official-tournament-2-downloadable-files/) |
| Planetary Life (Sotenbox) | A planet and life sandbox in Early Access since 15 August 2025. Tectonic plates shape mountains and seas, and the player controls core heat, volcanic activity, atmospheric gases, rainfall, clouds and surface albedo. Early Access covers cell to creature; tribes and civilisation are planned. | It sells destruction as play ('Or just enjoy watching your creation burn!'), so god-mode smiting deserves visible results. Ageforge models climate ages and eruptions but lets no one set them. | [Steam](https://store.steampowered.com/app/2471970/Planetary_Life) |
| ALIEN (chrxh) | An open-source, GPU artificial life simulator (BSD 3-Clause, physics in CUDA). In the 5.0 betas (10 Nov, 6 Dec, 8 Dec, no year shown) a gene-and-node genome replaces nested sub-genomes, creatures become entities led by a head cell, every cell carries a neural network, and spawning points keep building creatures from a list of genomes, drawing energy gradually, limited per colour. Latest stable is v4.12.3. | Even a cell-level simulator is moving towards named, followable creatures. Spawning points fed from a genome list are a model for seeding a world from saved houses or people. | [releases](https://github.com/chrxh/alien/releases), [repository](https://github.com/chrxh/alien) |
| ASAL (Kumar, Lu, Kirsch, Tang, Stanley, Isola, Ha) | A preprint (v1 23 Dec 2024, v2 16 May 2025) in which a vision-language model embeds rendered runs, and search maximises match to a text prompt, novelty over time, or spread across embeddings, on Boids, Particle Life, Game of Life, Lenia and Neural Cellular Automata. It claims to be the first successful use of such models to search ALife simulations. | A world's generated summary could be scored for novelty across seeds or settings presets in the same spirit, using the headless runner and calibration report. | [arXiv 2412.17799](https://arxiv.org/abs/2412.17799) |

## What Ageforge can take from it

Ageforge's house doctrine is a fixed-shape 14-8-6 network (`core/src/mind.rs`, `Mlp`) mutated with constant rates
(`REIGN_SIGMA` 0.08 and `REIGN_RATE` 0.25 per reign, `BRANCH_SIGMA` 0.12 and `BRANCH_RATE` 0.4 for a cadet branch) and
pulled back by `DRIFT_PULL` 0.006 (`core/src/minds.rs`). `Mlp::distance` exists but no grouping uses it. Ecology
speciation is a 1.5% yearly roll capped at 90 species (`core/src/ecology.rs`, `fn speciate`). The ideas below fit those
gaps.

| Idea | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|
| **Doctrine schools.** Every N years, group living house minds by `Mlp::distance` with a threshold, measuring weight change relatively as Bibites 0.6.2 does for speciation ([0.6.2 devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)). Name each after its founding house, keep first and last years, and merge dead small schools into their nearest relative, as Bibites pruning does ([0.6.0 devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). It would show the 41-of-49-thrones house as a doctrine monoculture. | `core/src/minds.rs`, `core/src/mind.rs`, `core/src/explain.rs`, `game/src/books.rs` | 5 | M | Read-only and drawing no randomness, so no rules bump. The threshold needs tuning; absolute distances are dominated by a few large weights. |
| **Lineage tree and mesh for houses.** A tree of houses and cadet branches with founding and extinction years, and stacked shares of thrones or people over time, as the Bibites Lineage Tree and Mesh do ([0.6.0 devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). | `game/src/books.rs` (`fn tree` is per house today); `HouseMind.lineage` already records the parent house | 4 | M | Display only. A mesh in a terminal needs careful text rendering. |
| **Settings animators.** Any world setting (rainfall, monster and dragon rates, plague strength, fertility) follows a curve that multiplies its base, many settings sharing one curve, as Bibites 0.6.3 does ([0.6.3 devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)), with presets such as a drought century or a monster age. | The world settings; climate ages in core; the world record | 4 | M | Changes outcomes: curves go in the record and the save version moves. Use piecewise-linear curves in fixed-order f64, not splines with platform maths. |
| **Deterministic tournaments.** Fixed challenge worlds (seed, size, settings, seating year) scoring seated agents or submitted doctrines, with stars and a leaderboard, after the Bibites challenges and [Tournament 2](https://www.thebibites.com/news/official-tournament-2-downloadable-files/), shared as a record anyone can verify. | `game/src` agent seats; replay and verify; a challenge file | 4 | M | Scoring can be gamed; outside doctrines need validation. |
| **Long-run statistics with logarithmic compression.** Log key series yearly and merge older entries logarithmically, as Bibites 0.6.0 does ([0.6.0 devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)), drawn as terminal sparklines. | `game/src/stats.rs`, the calibration report | 3 | S | Read-only. Saves grow unless only the compressed series is kept. |
| **Speciation by measured divergence.** Replace the yearly roll with per-region trait drift, faster on strong ley lines in the manner of the Rad Tower ([0.6.3 devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)), and declare a breed when drift passes a threshold, so the books can say why it appeared. | `core/src/ecology.rs` | 3 | M | Changes outcomes: rules bump, new golden hashes, more state per region. |
| **Follow keys.** Jump to the oldest person, the longest unbroken line, a random hero or monster, and reselect the same kind on death, after the Bibites selection keys (in-game text, in the build's `level1` scene). | `game/src` follow and god mode | 2 | S | Interface only; random picks must use an interface-side generator, never the world's. |

What does not transfer is mostly the substrate, and in several places Ageforge is already ahead. Bibites brains are
physics controllers that grow from near-empty graphs over many generations; Ageforge's doctrines lean a ruler's policy a
few times per reign, so evolving topology, organ budgets and boids would add cost with nothing to steer. Making mutation
rates heritable is held back: the premise that Bibites' rate genes mutate themselves is not published, and a doctrine
whose rate falls to 0 could lock in the one-house problem. Favouriting does not transfer as a visibility tool, because
in The Bibites it merges relatives into a dying species ([0.6.0
devlog](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science)). The lessons that do
apply point the other way. The Bibites cannot reproduce a run exactly: it is not deterministic, so a replay can end
differently ([tournament files](https://www.thebibites.com/news/official-tournament-2-downloadable-files/)). Ageforge
replays a record byte for byte from fixed-order f64 sums. The Bibites shows brains as node diagrams and still has 'in
game wiki' among its requests ([board](https://trello.com/b/9AtvmT8D/the-bibites-development)), while
`core/src/explain.rs` reports a doctrine's drift in words. Bibites brains only evolve, while Ageforge pairs inherited
doctrines with networks that learn (`AMB_LR` 0.05). The Bibites keeps statistics with no outside reference, while
Ageforge calibrates each world against pre-modern ranges. Its viruses are the warning for Ageforge's own hard-to-read
systems: if the books cannot tell it, players will not value it.

## Not confirmed

- That the four mutation genes mutate themselves and are under selection; template values cannot show it, because
  templates can be hand-engineered.
- The exact mutation draw (a Poisson count with mean AverageMutationNumber, relative Gaussian steps); only gene and
  assembly names support it.
- That species assignment combines gene and brain distance, the formula, and the threshold; identifier names only.
- How organ share follows from the WAG weights (assumed weight over sum; about 13.1 for the Basic bibite, giving the
  stomach about 38%), and what a negative ArmorWAG (-0.43 in one template) does.
- The exact fat rule beyond the two genes; the effect of Red Death; ageing numbers; immune mechanics of 0.3.0 to 0.5.x.
- The mapping of node types 1 to 13 onto functions (Sigmoid, Linear, TanH, Sine, ReLU, Gaussian, Latch, Differential,
  Absolute, Multiply, Integrator, Inhibitory, then SoftLatch); the fandom wiki returned HTTP 402.
- Creature counts and frame rates; no page publishes them.
- Licence and source status (a third-party snippet called it closed source); US price (A$14.95 on the store page read;
  'name your own price' on itch.io).
- Access terms for the multiplayer realms alpha; realm details beyond news #4 (the realms page showed only a loading
  placeholder).
- Tournament 2 rules, scoring and winners.
- Planetary Life's 2026 updates and civilisation date; the year of ALIEN's 5.0 betas.
- Rival simulators the community compares it with (Species: Artificial Life, Real Evolution, Thrive): not examined.

## Sources

- [The Bibites website](https://www.thebibites.com/), [road map](https://www.thebibites.com/road-map/),
  [news](https://www.thebibites.com/news/)
- [First blog post](https://www.thebibites.com/news/here-we-are-first-blog-post/), [news
  #2](https://www.thebibites.com/news/2-getting-into-the-swing-of-things/), [Slow
  Progress](https://www.thebibites.com/news/slow-progress/), [news
  #4](https://www.thebibites.com/news/4-biome-multiplayer-alphas-and-the-last-chapter-to-tourney-two/), [Tournament 2
  files](https://www.thebibites.com/news/official-tournament-2-downloadable-files/)
- [itch.io page](https://thebibites.itch.io/the-bibites) and [devlog](https://thebibites.itch.io/the-bibites/devlog):
  [0.3.0](https://thebibites.itch.io/the-bibites/devlog/267509/the-bibites-030-artificial-life-with-herding-and-viruses),
  [Roadmap
  Ep.2](https://thebibites.itch.io/the-bibites/devlog/212025/roadmap-for-the-future-of-the-project-ep2-modules),
  [0.4.1](https://thebibites.itch.io/the-bibites/devlog/362871/the-bibites-v041),
  [0.5.0](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress),
  [0.5.1](https://thebibites.itch.io/the-bibites/devlog/495186/the-bibites-051-performance-usability-and-performances),
  [0.6.0](https://thebibites.itch.io/the-bibites/devlog/809631/the-bibites-060-organs-and-science),
  [0.6.2](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future),
  [0.6.3](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons),
  [0.6.3.1](https://thebibites.itch.io/the-bibites/devlog/1461667/the-bibites-0631-patch)
- [Steam: The Bibites: Digital Life](https://store.steampowered.com/app/2736860/The_Bibites_Digital_Life)
- [Development board (Trello)](https://trello.com/b/9AtvmT8D/the-bibites-development)
- The 0.6.3.1 Linux build itself: the creature templates, the scenario and the in-game text it ships in
  `resources.assets` and `level1`, and the names in its assembly. The files were read as they are; the game was not run
  and its code was not decompiled.
- [Steam: Planetary Life](https://store.steampowered.com/app/2471970/Planetary_Life)
- [ALIEN repository](https://github.com/chrxh/alien) and [releases](https://github.com/chrxh/alien/releases)
- [Kumar et al., Automating the Search for Artificial Life with Foundation Models, arXiv
  2412.17799](https://arxiv.org/abs/2412.17799)
