# Economy, ecology, climate and disease models

This family covers the systems underneath a world's history: markets and money, wild populations, weather and plague. It
runs from research models (Doran and Parberry's agent market, EconAgent, Madingley, the plague-network papers) through
games that shipped such systems (Ultima Online, Victoria 3, Bannerlord, Thrive, Planetary Life) to the historical record
a simulation can be measured against. Ageforge has the whole stack: 29 goods with a price in every town, routed along
roads and sea lanes; coin with sources and sinks; a food web of beasts and monsters; warm and cold ages with eruptions;
and plague that travels the trade routes. Three entries are here for other reasons: Majesty and Black & White model an
economy of influence over agents, and Armoria is a seeded generator whose output must stay stable.

## The projects

### Planetary Life

Sotenbox (developer and publisher). Demo announced 31 March 2025; Steam Early Access (Windows) since 15 August 2025.

A planet-and-life sandbox that its press release describes as "blending elements from SimEarth and Spore"
([gamespress](https://www.gamespress.com/Sotenbox-Announces-Exciting-New-Demo-for-Planetary-Life)). The player shapes
climate, edits plants and creatures, and evolves life from cells to macroscopic creatures and plants. Civilisations are
planned for a later major update and are not yet in Early Access
([Steam](https://store.steampowered.com/app/2471970/Planetary_Life)). The store page lists the climate controls:
rainfall, clouds, albedo, atmospheric gases, core heat and volcanic activity. The demo had plant and creature editors,
both limited in their number of components, and natural disasters the player can unleash "to test their resilience"
([gamespress](https://www.gamespress.com/Sotenbox-Announces-Exciting-New-Demo-for-Planetary-Life)). Steam showed its
reviews as "Very Positive", 94% of 971 ([Steam](https://store.steampowered.com/app/2471970/Planetary_Life)). No design
postmortem or mechanics document was found, so how its climate drives its life is not known from a primary source.

Where it meets Ageforge: Planetary Life puts the climate controls (rainfall, clouds, albedo, gases, core heat,
volcanism) in the player's hands ([Steam](https://store.steampowered.com/app/2471970/Planetary_Life)). Ageforge's
climate runs by itself (core/src/climate.rs), and its god mode acts on people, towns and harvests. The world settings
now in progress (rainfall, weather, wildlife, presets) cover climate at setup. Ageforge has no way to edit climate in
the middle of a run.

### Emergent Economies for Role Playing Games (Doran and Parberry)

Jonathon Doran and Ian Parberry, University of North Texas. Technical report 2010; IJIGS vol. 7 no. 3, 2012. Finished
work.

An agent-based market for game NPCs. Each agent has one role (production rules), an inventory, money and a price belief
for each good, held as a [low, high] interval from which it draws its offers
([p.37](https://ianparberry.com/pubs/econ.pdf)). A clearing house runs a double auction every round. Bids are sorted in
descending order and asks in ascending order, the top pairs are matched at the average of their two prices, and leftover
offers are rejected ([p.40-41](https://ianparberry.com/pubs/econ.pdf)). Agents update their beliefs by published
constants, for example moving both limits inward by a tenth of the upper limit after a bid that was at least half
filled, or shifting by a fifth of the mean depending on demand against supply
([p.39](https://ianparberry.com/pubs/econ.pdf)), and from a public windowed price history
([p.41](https://ianparberry.com/pubs/econ.pdf)). Every agent pays a fixed overhead. A bankrupt agent is replaced by one
of the role with the best average profit over the last 8 to 15 rounds ([p.38,
41](https://ianparberry.com/pubs/econ.pdf)).

What the authors learnt:
- They studied over a billion economies and aimed for prices players would find reasonable, not for realism
  ([p.36](https://ianparberry.com/pubs/econ.pdf)).
- Behaviour was similar from seed to seed, but the trajectories showed chaotic sensitivity to small changes
  ([p.40](https://ianparberry.com/pubs/econ.pdf)).
- The fixed overhead was needed to make agents productive ([p.38](https://ianparberry.com/pubs/econ.pdf)).
- The markets "never converge to a stable set" of roles ([p.41](https://ianparberry.com/pubs/econ.pdf)).

Where it meets Ageforge: core/src/trade.rs prices a good in a town as its base price times a curve of stock against
cover, moved a third of the way to that target each year (`SMOOTH`). Nothing is auctioned. The two share imperfect
information: in Ageforge, word of prices travels along links four times a year (`TELLINGS`). No link from a job's profit
to people's choice of that job was found in trade.rs; how economy.rs fills jobs was not checked.

### bazaarBot

Lars Doucet, 2013 onward. Open source (Haxe), with ports such as [Economia.js](https://github.com/Jimimimi/economia).
Current maintenance unconfirmed.

An open-source implementation of Doran and Parberry's market, packaged as a reusable engine ([Game
Developer](https://gamedeveloper.com/design/bazaarbot-an-open-source-economics-engine)). Each agent holds a price range
per good, and the quantity it trades is its ideal amount times a favourability factor. Doucet found a flaw in the
replacement rule. Once a job had been abandoned, its logged profit read zero, so no new agent ever took it up, even when
demand was high and supply was nil. He added a check that sends a new agent to the job that makes the most of any good
whose demand far exceeds supply, and wrote "I couldn't figure out how Doran and Parberry solved this issue". He treats a
price collapse as working as intended: cheap wood bankrupts woodcutters, supply falls and the price recovers. He lists
his own limits: no borrowing, loans, interest or bonds; goods of one quality; a single currency; agents that do not
remember what they paid (same source).

Where it meets Ageforge: the abandoned-job trap has the same shape as a starving town reading as content. Ageforge
closed that in rules 20 and 21: a price now reads the want that went without (`SHORT_READ = 0.5`). It also has the
credit that bazaarBot lacks, at both the town and the crown level.

### Ultima Online: economy and ecology

Origin Systems, with Raph Koster as design lead. The ecology was in the 1996 alpha (shown at E3 1996) and was removed
during the 1997 beta. The game launched on 26 September 1997 and still runs.

A world that set out to run its economy and its ecology as a closed loop. In [Simpson's 1999
analysis](https://gwern.net/doc/economics/1999-04-07-simpson-theingameconomicsofultimaonline.html), every object was
built from a central resource pool ("Box 1") and returned to it when it decayed, and NPC shops could make goods only
while the pool held their inputs. Simpson's list of faucets (monster loot, mines and forests, crafting, NPC shops) and
drains (wear, botched crafting, deletion of items left on the ground, vendor rent, decay of abandoned houses) gave game
design the faucet-and-drain model. Early player vendors were charged on the resource value of their stock whether or not
it sold, so players used them as cheap safe-deposit boxes that could not be robbed. Charging rent on the asking price
instead deterred this "dramatically" (same source).

What its makers learnt:
- Local markets never formed because travel distances were trivial. Crafters made goods to gain skill rather than to
  sell, so shops filled with everything and bought nothing. Drains were too weak: gold flowed to hoarders and stayed
  there, and NPC shops were "just a gold spigot" ([Koster](https://www.raphkoster.com/?p=16263), Usenet posts from early
  2002, republished with an update dated 1 April 2014).
- A floating currency held at about 200 gold to the US dollar three months after launch. Later faucets (easier gold from
  spawns, gold for logging on) left a coin "worth a hundred times less" ([Koster](https://www.raphkoster.com/?p=16263)).
- A counterfeiting exploit drove inflation to "multiples of hundreds of thousands to millions"
  ([Simpson](https://gwern.net/doc/economics/1999-04-07-simpson-theingameconomicsofultimaonline.html)).
- The ecology collapsed because hoarding drained the closed pool. Players turned wool into shirts to grind skill, until
  "the central bank ran out of wool, and then couldn't spawn more sheep". As a separate matter, the creature AI was
  switched off because of the cost of "radial searches followed by pathfinding" ([Koster, updated 28 August
  2024](https://www.raphkoster.com/?p=46439)). In comments on a 2006 post, Koster writes that "the first version did
  work as expected". The version that failed was the second, tried during beta, with "spontaneous generation" spawning
  and the closed loop ([raphkoster.com](https://raphkoster.com/?p=517)).

Where it meets Ageforge: in Ageforge, coin passes from buyer to seller in every sale, "so no coin is made or lost by a
trade" (trade.rs). Coin comes in only from mines, the first coin a world starts with and crown spending at home
(`PAID_IN`), and leaves through wear, taxes and debt written off (stewardship.rs). A town spends a tenth of whatever
coin it holds above a quarter of its income (`SPEND`, `HOARD`). Wild populations regrow logistically and are kept as
densities, so neither of UO's ecology failures can happen. Whether the supply of monster parts is a closed pool was not
checked.

### Victoria 3: trade as designed in 2022

Paradox Development Studio. Released October 2022 and still patched.

[Dev Diary 54](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-54-trade-revisions) (10 August 2022)
described this trade design:
- A route bought at the midpoint between the exporter's price before and after the route's flow. Brazilian wood at 10
  before and 20 after was bought at 15.
- Routes started at level 1 and grew or shrank each week with their profit, never falling below level 1.
- A fixed bureaucracy cost per route replaced the old cap on the number of routes.
- Tariffs were charged on the base price, so a 25% tariff on wood was always 5.
- Sea routes needed convoys.

The developers dropped direct control of route levels as "far too micro-intensive", and said the old tariffs "didn't
function as an effective trade barrier". Trade was reworked around a World Market ([DD 143, 26 March
2025](https://www.paradoxinteractive.com/games/victoria-3/news)), shipped with patch 1.9 and Charters of Commerce in
June 2025 ([Wikipedia](https://en.wikipedia.org/wiki/Victoria_3)); how much of the 2022 design survives is not
confirmed.

Where it meets Ageforge: an Ageforge buyer pays the seller's asking price plus carriage, tolls and a dealers' tenth at
each link, over at most eight links (`HOPS`). It picks the cheapest seller it has heard of afresh each season. Road and
quay room cap the flow, much as convoys capped routes in Victoria 3. Ageforge's demand per class is closer to Victoria
3's pops than to a prosperity budget.

### Mount & Blade II: Bannerlord town economy

TaleWorlds Entertainment. Developer blog of 26 April 2019 ([relayed by GameBanshee](http://www.gamebanshee.com/k4cr3));
early access 2020, full release 2022.

Each town has a daily budget per category of goods, scaled by its prosperity. A town of 5,000 prosperity spends 500
denars on grain, 400 on meat and 200 on butter. What it buys raises a town stat: food stores from food, productivity
from tools, militia from cheap arms and garrison from dear ones. Because the budget is fixed, cheaper goods buy more
effect. Prices are set per category from stock and demand. Each unit bought raises the price (a desert horse goes from
100 to 106 to 113), and the price also changes with each unit sold, though the blog gives no figure for sales. The
developers explain the per-unit step as several merchants in one town, so the cheapest offer is taken first
([GameBanshee relay](http://www.gamebanshee.com/k4cr3)).

Where it meets Ageforge: Ageforge already turns purchases into effects. Grain eases famine; iron, horses, mana crystals
and timber arm a realm. All purchases in a season clear at a single price.

### EconAgent

Nian Li, Chen Gao, Mingyu Li, Yong Li and Qingmin Liao (Tsinghua). arXiv, October 2023; ACL 2024 (venue not confirmed,
see below). Published.

Language-model households decide how much to work and to consume. Everything else follows published rules
([arXiv](https://arxiv.org/html/2310.10436)):
- Market imbalance is phi = (D - G) / max(D, G), where D is demand and G is the stock of goods.
- Price and wage steps are random draws, capped at 10% and 5% of the imbalance.
- A Taylor rule sets the interest rate once a year: natural rate 0.01, inflation target 0.02, natural unemployment 0.04,
  both weights 0.5.
- A progressive tax on the 2018 US brackets is shared out equally to all households.

The authors report correlations of -0.619 for the Phillips curve and -0.918 for Okun's law. They found that the
rule-based baseline produced a Phillips curve with the wrong sign. The model has no firms: the language model sets only
the households' propensities to work and consume ([arXiv](https://arxiv.org/html/2310.10436)).

Where it meets Ageforge: EconAgent's households and Ageforge's seats share a shape, a few choices each step for one
person. Ageforge has no interest rate that responds to the economy. Crown credit depends on the realm's stage, its
revenue and its lenders, and town debts ease by a quarter each year.

### Madingley Model

Harfoot, Newbold, Tittensor, Purves and colleagues (UNEP-WCMC and Microsoft Research Cambridge). 2014 to present.
Open-source C#; no 2025 or 2026 release confirmed.

A process-based model of whole ecosystems ([PLoS
Biology](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001841)):
- **Plants:** stocks driven by a climate carbon model on land and by satellite productivity at sea.
- **Animals:** cohorts of identical individuals, grouped by function and body mass, about 1,000 per cell at the start.
- **Grid:** cells of 1 degree in the focal runs and 2 degrees in the global run, which covered 65N to 65S only.
- **Each monthly step in the focal runs:** plants update first, then each cohort in random order metabolises, eats,
  grows, reproduces, dies and disperses.
- **Eating:** a Holling type III response, with predators taking prey near an optimal size ratio.
- **Death:** four kinds: background, starvation (mass fallen below its peak), senescence and predation.
- **Cold-blooded animals:** feed only within their temperature limits.

When the number of cohorts in a cell passes a cap, the closest pairs within the same group merge. Caps from 500 to
10,000 were tested, and results were robust above 1,000 (same paper). The
[README](https://github.com/mikeharfoot/Madingley) adds that higher caps and smaller cells cost more computing time.

What the makers learnt ([PLoS Biology](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001841)):
- Every trophic group persisted and settled within 100 years. The model had no variation from year to year, so real
  systems would be less stable.
- A seasonal marine cell swung chaotically on a monthly step and calmed on a daily one. The step length alone can create
  oscillation.
- The fit was closest in marine and savannah cells. In forests, deserts and tundra it was poorer, sometimes by orders of
  magnitude, which the authors put down to treating each cell as well mixed.
- Large animals died too often and matured too fast.

Where it meets Ageforge: core/src/ecology.rs keeps one density per species per region, with a type II intake. Carrying
capacity comes from biome, suitability, size and trophic level, with no input from climate. Ageforge's yearly step is
coarser than Madingley's monthly one.

### Thrive auto-evo

Revolutionary Games Studio, open source. The miche system arrived in the 0.7 to 0.8 line, with 0.8.1 in February 2025.
Active.

Every species other than the player's evolves between the player's turns. Each patch's energy is shared down a tree of
pressures, called miches. At each pressure, a species' score relative to the occupant's is weighted and added up, and a
species that scores zero at any pressure loses its claim on that leaf. Each leaf's energy is split in proportion to
score, and population is energy divided by the cost of one individual. A species that holds no leaf in a patch is set to
zero there, as is any population below a minimum viable size. The population pass ignores the random source it is
handed, so it is deterministic. Randomness enters only in which mutations and migrations are proposed
([MichePopulation.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/simulation/MichePopulation.cs)).
Version 0.8.1 added tolerances for temperature, pressure, UV and oxygen ([devblog
46](https://www.revolutionarygamesstudio.com/devblog-46-environmental-tolerances-update)).

What the makers learnt:
- In the design thread, a contributor warned that multiplying predator density by prey density invites oscillation or
  chaos that players cannot control
  ([forum](https://forum.revolutionarygamesstudio.com/t/nicks-auto-evo-algorithm-episode-1/629)). The shipped code
  splits energy and has no such product.
- [Devblog 43](https://www.revolutionarygamesstudio.com/devblog-43-meshes-and-miches) calls the miche system an overhaul
  built on "years of lessons learned".
- The January 2025 update raised auto-evo's effect on the player's species from 20% to 50% and made it a difficulty
  option. It also made the simulation about 20% faster ([progress
  update](https://revolutionarygamesstudio.com/progress-update-01-25-2025/)).

Where it meets Ageforge: Ageforge forms new species where mana is high, and a species dies out only when its world total
falls below 0.5. It has no exclusion of a species from a region and no minimum viable population.

### Black Death on networks (Gomez and Verdu 2017; Schmid et al. 2015)

J. M. Gomez and M. Verdu, Scientific Reports, 2017. B. V. Schmid, U. Buntgen, N. C. Stenseth and colleagues, PNAS, 2015.
Both peer reviewed.

Gomez and Verdu built a network of the Old World with 1,311 cities and 2,084 trade and pilgrimage links. The mean degree
is 3.18, and the degree distribution is exponential rather than a power law
([PMC5338018](https://pmc.ncbi.nlm.nih.gov/articles/PMC5338018/)). They ran a simulation from Central Asia in which
cities recover without immunity and can be reinfected. Infections per city rose with degree, closeness and clustering.
Across the 58 cities with data, mortality averaged 51%, from 0% at Turku to over 70% in Ajaccio, Montpellier and
Avignon. Allowing for arrival year, mortality rose with clustering, degree and closeness in the network as a whole.
Pilgrimage links alone showed no effect. The authors say the mortality result is a correlation and that reinfection is
inferred, not tested (same source).

Schmid et al. set 7,711 georeferenced outbreaks against 15 tree-ring records. They link repeated reintroductions of
plague into European harbours to climate swings in Asia about 15 (plus or minus 1) years earlier, and find "no support
for the existence of permanent plague reservoirs in medieval Europe" ([abstract, Europe
PMC](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:10.1073/pnas.1412887112&resultType=core&format=json)).
A press release gives the delay as "10-15 years after pluvial periods"
([ScienceDaily](https://www.sciencedaily.com/releases/2015/02/150224083102.htm)).

Where it meets Ageforge: core/src/disease.rs sends sickness along the roads and sea legs used that year, weighted by how
busy each is, so the effects of centrality can emerge. Where waves come from differs. A new great pestilence has a 0.4%
chance each year once 300 years have passed since the last. A returning one comes every 6 to 13 years for 150 years,
starting from the towns it last struck. Neither depends on climate.

### Volcanic and medieval climate records

Ice-core and tree-ring reconstructions, read through an article by one of the authors and through encyclopaedia pages.

- Sigl et al. (2015) dated nearly 300 eruptions over 2,500 years. Fifteen of the 16 coldest summers between 500 BC and
  AD 1000 followed large eruptions, and one eruption can cool the climate for as long as two years ([Carbon
  Brief](https://www.carbonbrief.org/?p=12464)).
- European summers fell by up to 2.5 C in 536 and 2.7 C after 539-540, with a further eruption in 547. The cold lasted
  as the Late Antique Little Ice Age, from 536 to 660
  ([Wikipedia](https://en.wikipedia.org/wiki/Volcanic_winter_of_536)). One of Sigl's coauthors says the cold and famines
  "likely contributed to" the Justinian plague ([Carbon Brief](https://www.carbonbrief.org/?p=12464)). Wikipedia notes
  that Keys's causal claim lacks mainstream acceptance.
- The 1257 Samalas eruption left about twice Tambora's sulphate. Proxies show cooling of about 0.7 C in 1258 and 1.2 C
  in 1259, varying by region, where models gave about 2 C. The London famine linked to it came on top of harvests that
  were already poor ([Wikipedia](https://en.wikipedia.org/wiki/1257_Samalas_eruption)).
- Tambora, 1815 ([Wikipedia](https://en.wikipedia.org/wiki/Year_Without_a_Summer)):
  - global cooling of 0.4 to 0.7 C, and Europe's coldest summer between 1766 and 2000;
  - typhus that killed over 65,000 people in 1816-1819;
  - oats rising from 12 to 92 cents a bushel;
  - Scandinavia and eastern Europe largely spared.
- The Medieval Warm Period (about 950 to 1250) did not peak at the same time in every region
  ([Wikipedia](https://en.wikipedia.org/wiki/Medieval_Warm_Period)). The Little Ice Age began between 1200 and 1400 in
  the north and about two centuries later in the south, and ended in the late 19th or early 20th century. Central
  European winters ran 0.9 to 1.2 C below the 1961-1990 average in the 17th to 19th centuries
  ([Wikipedia](https://en.wikipedia.org/wiki/Little_Ice_Age)).

Where it meets Ageforge: climate.rs runs one world-wide trend, an AR(1) process with a coefficient of 0.995 and yearly
noise of 0.08. Eruptions come at 2% a year, halve in strength each year, and stay in one hemisphere when weak. Eruptions
do not feed the trend, so no cluster like 536-547 can start a cold age. The age is also a single value for the whole
world.

### Classic population models

Rosenzweig 1971, Levins 1969, Huffaker 1958, and the literature on trophic cascades, read through encyclopaedia
summaries.

- **Paradox of enrichment:** logistic prey with a type II predator stay stable only while carrying capacity is below a
  threshold. Above it, populations cycle and the predator may die out. The listed remedies include prey refuges,
  ratio-dependent response, uneven space and predator mortality that rises with density
  ([Wikipedia](https://en.wikipedia.org/wiki/Paradox_of_enrichment)).
- **Levins:** the share of patches occupied settles at 1 - e/c, where e is the local extinction rate and c the
  colonisation rate. Some habitat is always empty, and a species persists only if colonisation outruns extinction.
  Immigrants rescue patches that are declining. Huffaker's mites died out on simple layouts and coexisted once barriers
  and corridors created more patches ([Wikipedia](https://en.wikipedia.org/wiki/Metapopulation)).
- **Trophic cascades:** they are strongest in simple, chain-like food webs and weaker on land than in water. Yellowstone
  moved to an elk-and-grassland state that the wolves' return did not undo. A 2025 analysis of 21 years of data found
  that effects driven by fear of predators can be ignored for local cascades
  ([Wikipedia](https://en.wikipedia.org/wiki/Trophic_cascade)).

Where it meets Ageforge: ecology.rs already uses two of the remedies. Predators limit themselves quadratically, and all
predators together can take at most two-fifths of a prey species in a region in a year. Ageforge lacks local extinction
followed by recolonisation, and it lacks hysteresis.

### Island biogeography

MacArthur and Wilson 1967; Simberloff and Wilson. Read through encyclopaedia summaries.

The number of species settles where immigration, which falls with isolation, balances extinction, which falls with area
([Wikipedia](https://en.wikipedia.org/wiki/Insular_biogeography)). Species count rises with area as S = cA^z. A 2006
meta-analysis of almost 700 such relationships found the slopes lower on islands than on mainlands
([Wikipedia](https://en.wikipedia.org/wiki/Species%E2%80%93area_relationship)). Small mangrove islands in the Florida
Keys, fumigated to clear them, regained their former number of species within a year, the nearer islands faster.
Corridors spread disease as well as species ([Wikipedia](https://en.wikipedia.org/wiki/Insular_biogeography)).

Where it meets Ageforge: migration in ecology.rs moves 5% of a region's stock (grazers) or 8% (others) towards the mean
of its four neighbours. It wraps across the map's edges and zeroes regions a species cannot live in. A sea neighbour
counts as zero, so a coastal region may lose part of its stock to the sea every year, a loss that would fall hardest on
small islands (read in the code, not checked against a run). There is no rule for area or isolation.

### Majesty: The Fantasy Kingdom Sim

Cyberlore Studios; published by Hasbro Interactive under the MicroProse label on 21 March 2000. Paradox bought the
rights in July 2007 and sells it today as Majesty Gold HD, with 92% of 516 Steam reviews positive. Majesty 2, by
1C:Ino-Co and Paradox, followed in 2009.

A kingdom game played by indirect control ([Wikipedia](https://en.wikipedia.org/wiki/Majesty:_The_Fantasy_Kingdom_Sim)):
- **Heroes:** they "act according to their internal priorities and cannot be given commands".
- **Rewards:** the ruler posts rewards for killing a monster or exploring an area. They "can be increased or cancelled,
  but not retrieved".
- **Classes:** each class weighs tasks differently. Paladins favour dangerous monsters; rogues steal and are first to
  chase rewards.
- **Revenue:** the ruler has two sources of income, buildings that make gold and the heroes themselves. On a visit home,
  a hero pays "a portion to the building's coffers as taxes" and spends the rest in the ruler's shops.
- **Tax collectors:** gold "does not belong to the player before a tax collector retrieves it and survives to deposit
  it".
- **Elves:** they double the gold from buildings, while their gambling hall drains heroes' money without taxing it.

Steam describes heroes as "independent, stubborn - and greedy", needing "a great deal of persuasion (ok, gold)"
([Steam](https://store.steampowered.com/app/25990/)). Majesty 2 kept the model. Wikipedia describes bounties on
exploring an area or defeating an enemy ([Wikipedia](https://en.wikipedia.org/wiki/Majesty_2:_The_Fantasy_Kingdom_Sim)),
and Steam describes control "through monetary incentives" ([Steam](https://store.steampowered.com/app/25980/)). Critics
faulted Majesty 2 for repetitive missions and the lack of a freestyle mode. Its engine could not generate random maps,
and the Kingmaker expansion (26 March 2010) added a map generator
([Wikipedia](https://en.wikipedia.org/wiki/Majesty_2:_The_Fantasy_Kingdom_Sim)).

Where it meets Ageforge: towns post purses on dangerous nearby monsters from their own wealth, pooled across towns and
raised by half after a raid (core/src/wardens.rs). A hero picks a quest by its reward times (1 + rank) times a random
factor, with no term for class. The purse goes to the slayer, or is split within the party, with no tithe to a hall or
crown, and neither a ruler seat nor the god can post a bounty.

### Black & White

Lionhead Studios, published by Electronic Arts on 27 March 2001; creature AI by Richard Evans. Sequel in 2005.

The player's creature runs on a belief-desire-intention model. Its desires are "simplified perceptrons", its opinions
are decision trees about how to satisfy a desire, and for each desire it picks the object it holds the best opinion of
([Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_(video_game))). Slaps and strokes change its behaviour.
Wikipedia says the change is gradual, while Evans told
[Eurogamer](https://www.eurogamer.net/black-and-white-lionhead-peter-moylneux-retrospective-google-deepmind-gemini-ai)
that the creature "needed to learn immediately from a single piece of player feedback". Leashes let it learn by
demonstration. Villagers "become bored with repetitive attempts to impress them", and their worship powers the god's
miracles, within an area of influence that grows with the population of the villages the god owns
([Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_(video_game))). Molyneux's
[postmortem](https://www.gamedeveloper.com/design/postmortem-lionhead-studios-i-black-white-i-) says the Village Centre
"acts like a hive", making the common decisions in order to cap the cost of villager AI. It also says the team avoided
random elements in making the creature seem to have a mind of its own.

What its makers learnt:
- Black & White 2 let players "revisit and fine-tune" what the creature had learnt, where in the original it changed
  only through repetition ([Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_2)).
- In 2003 GameSpy called the game the most overrated ever, citing how little real interaction the god had with the
  townspeople ([Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_(video_game))).
- Molyneux recalls an early creature whose code said "Find the most nutritious thing closest to you to eat". The closest
  thing was its own body
  ([Eurogamer](https://www.eurogamer.net/black-and-white-lionhead-peter-moylneux-retrospective-google-deepmind-gemini-ai)).

Where it meets Ageforge: Ageforge's house minds "never learn from a lesson". They change only through inheritance and
mutation (core/src/minds.rs). The hero guilds' networks do learn from outcomes. God acts have their direct effect, but
nothing records the world's belief in the god or its growing used to the god's acts.

### Armoria and Fantasy Map Generator's emblems

Azgaar (Max Haniyeu), 2020 to 2026. Active; last commit 1 December 2026. MIT licence per the README.

A seeded heraldry generator ([GitHub](https://github.com/Azgaar/Armoria)). Each coat of arms is a small JSON object
drawn by a weighted cascade from a private Alea random stream, and generation never replaces Math.random
([DEVELOPMENT.md](https://github.com/Azgaar/Armoria/blob/master/docs/DEVELOPMENT.md)). The makers warn that a seed's
result is "only valid if generation code remains the same, so seed must not be used as a saving method" ([API
wiki](https://github.com/Azgaar/Armoria/wiki/Armoria-API)). They now freeze the output with a test that hashes the arms
for seeds 1 to 1,000 with SHA-256 and compares the result with a pinned digest
([generation.test.mjs](https://raw.githubusercontent.com/Azgaar/Armoria/master/tests/generation.test.mjs)). Fantasy Map
Generator derives a province's or town's arms from its state's arms. It copies the field and the first lined ordinary
with probability kinship, and the division and first charge with probability kinship minus 0.1. Dominion adds a canton
bearing the parent's charge. There are no cadency marks
([emblems-generator.ts](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/src/model/political/emblems-generator.ts)).

Where it meets Ageforge: this touches presentation, not outcomes. Ageforge has no heraldry. Its house tree
(`House.parent`) and the changed copy of a mind that a cadet branch inherits already follow the same pattern of
inheriting with variation. Arms drawn from the main Pcg64 stream would shift every golden hash, so they would need a
stream of their own.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| EVE Online Monthly Economic Reports | CCP's monthly charts of faucets and sinks, money supply, velocity and price indices, with the raw data. Still published: the latest found is October 2026, published 9 November 2026 | Each report names what changed in faucets and sinks next to the price indices: a model for an economy table in calibration.md | [Dec 2025](https://www.eveonline.com/news/view/monthly-economic-report-december-2025), [Mar 2025](https://www.eveonline.com/news/view/monthly-economic-report-march-2025), [Oct 2026](https://www.eveonline.com/news/view/monthly-economic-report-october-2026) |
| Patrician III and IV | Hanseatic trading games (Ascaron; Gaming Minds and Kalypso, 2010). A player reports prices climb slowly until stock reaches a "critical level", then fast, and links the sharp rise to buying out a town's two-week stock. A shortage hurts happiness and drives people away | Same idea as goods.rs `cover`. Ageforge already ties shortage to mood and flight | [Steam thread](https://steamcommunity.com/app/33570/discussions/0/135507855755812062), [Steam](https://store.steampowered.com/app/33570/), [Patrician IV](https://en.wikipedia.org/wiki/Patrician_IV) |
| Europa Universalis V | Paradox Tinto, released 4 November 2025. Buildings need pops of the right status, and pops promote slowly. Pop satisfaction feeds unrest and control. Devereaux finds the trade AI weighs profit in its own market but not further down the chain, and praises how the game shows societies staying "trapped" | Ageforge's classes come from fixed weights per job, with no movement between them | [ACOUP](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/), [Wikipedia](https://en.wikipedia.org/wiki/Europa_Universalis_V) |
| The price revolution | European inflation, c. 1520 to 1640 (the infobox gives c. 1550 to c. 1650). Prices rose about sixfold, around 1.2% a year; a structural VAR estimate gives three to four times, 1 to 1.5% a year. The causes on offer are bullion, population, debasement and the velocity of money | Ageforge's mines add coin, but prices never read the coin stock | [Wikipedia](https://en.wikipedia.org/wiki/Price_revolution) |
| Megafauna overkill | End-Pleistocene losses grew with body size: 26 of 33 in the over-1,000 kg class against about 11% at 10 to 50 kg. Island relicts lasted until people arrived | Ageforge culls held land at the same rate for every body size | [Wikipedia](https://en.wikipedia.org/wiki/Quaternary_extinction_event) |
| Plague Inc. | Ndemic Creations, 2012 onward. The player evolves a pathogen against the world's research for a cure. Outbreak Mode added in November and December 2025 | Ageforge's diseases have fixed natures, and towns answer them with flight, quarantine and healers | [Wikipedia](https://en.wikipedia.org/wiki/Plague_Inc.) |
| Civilization VI: Gathering Storm | Firaxis, 2019. Higher CO2 makes disasters more frequent, and floods and eruptions can raise the yields of the tiles they hit | Ageforge's floods and eruptions only take away | [Wikipedia](https://en.wikipedia.org/wiki/Civilization_VI:_Gathering_Storm) |
| SimEarth | Maxis (Will Wright and Fred Haslam, with James Lovelock advising), 1990; re-released 1996, 1997 and 2009. Climate and life shape each other | Ageforge couples climate to harvests, not to wild species | [Wikipedia](https://en.wikipedia.org/wiki/SimEarth) |
| Eco | Strange Loop Games, early access 2018. Over-harvesting drives species extinct, and felling trees weakens the planet's absorption of pollution | Ageforge has extinction driven by people, but no pollution | [Wikipedia](https://en.wikipedia.org/wiki/Eco_(2018_video_game)) |
| Rain World | Videocult, 2017. Creatures hunt independently of the player. IGN found the combined difficulty "risks toppling the entire structure" | An ecology the player cannot read feels unfair. Ageforge tells its ecology through the chronicle | [Wikipedia](https://en.wikipedia.org/wiki/Rain_World) |

## What holds across the family

- **A closed loop needs sources and sinks that match how its users behave.** Ultima Online's resource pool emptied
  through hoarding, and its NPC shops turned into a gold spigot ([Koster](https://www.raphkoster.com/?p=16263)). Doran
  and Parberry needed a fixed overhead to keep agents productive ([p.38](https://ianparberry.com/pubs/econ.pdf)). EVE
  publishes its faucets and sinks every month
  ([CCP](https://www.eveonline.com/news/view/monthly-economic-report-december-2025)).
- **Feedback that is too fast oscillates, so damping is a design decision.** Madingley's monthly step alone produced
  chaos in one cell ([PLoS](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001841)). In Thrive's
  design thread a contributor warned that a predator-density times prey-density term invites uncontrollable oscillation
  ([forum](https://forum.revolutionarygamesstudio.com/t/nicks-auto-evo-algorithm-episode-1/629)); the shipped code
  splits energy and has no such term
  ([MichePopulation.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/simulation/MichePopulation.cs)).
  The paradox of enrichment shows the same thing in equations
  ([Wikipedia](https://en.wikipedia.org/wiki/Paradox_of_enrichment)). Doran and Parberry's markets never settle
  ([p.41](https://ianparberry.com/pubs/econ.pdf)).
- **A recorded failure becomes a data trap.** bazaarBot's abandoned job read zero profit for ever ([Game
  Developer](https://gamedeveloper.com/design/bazaarbot-an-open-source-economics-engine)). Ultima Online's shop-tracking
  data filled up with goods made for skill and had to be wiped ([Koster](https://www.raphkoster.com/?p=16263)).
- **Space and network position decide persistence and harm.** Huffaker's mites survived only in patchy layouts
  ([Wikipedia](https://en.wikipedia.org/wiki/Metapopulation)). Island richness follows area and isolation
  ([Wikipedia](https://en.wikipedia.org/wiki/Insular_biogeography)). Black Death mortality rose with a city's centrality
  ([PMC5338018](https://pmc.ncbi.nlm.nih.gov/articles/PMC5338018/)). Madingley's worst fits came from treating cells as
  well mixed ([PLoS](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001841)).
- **Shocks tend to aggravate trouble that was already there.** The Samalas famine came on harvests that were already
  poor ([Wikipedia](https://en.wikipedia.org/wiki/1257_Samalas_eruption)). Plague reached Europe years after climate
  swings in Asia ([Schmid
  abstract](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:10.1073/pnas.1412887112&resultType=core&format=json)).
  Typhus followed the Tambora famine ([Wikipedia](https://en.wikipedia.org/wiki/Year_Without_a_Summer)).
- **Influence through money or belief, not command.** Majesty's bounties
  ([Wikipedia](https://en.wikipedia.org/wiki/Majesty:_The_Fantasy_Kingdom_Sim)), Black & White's worship
  ([Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_(video_game))) and Victoria 3's withdrawal of direct
  control over route levels ([DD
  54](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-54-trade-revisions)) all take the same line.
- **Makers revise how strongly the system binds the player.** Thrive raised auto-evo's hold on the player's species from
  20% to 50% ([update](https://revolutionarygamesstudio.com/progress-update-01-25-2025/)). Black & White 2 let players
  correct what the creature had learnt ([Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_2)). Victoria 3
  reworked its trade into a World Market ([Wikipedia](https://en.wikipedia.org/wiki/Victoria_3)).
- **Seeded output holds only while the code is frozen.** Armoria warns against storing seeds ([API
  wiki](https://github.com/Azgaar/Armoria/wiki/Armoria-API)) and pins 1,000 seeds with a hash
  ([generation.test.mjs](https://raw.githubusercontent.com/Azgaar/Armoria/master/tests/generation.test.mjs)). Thrive
  separates a deterministic population pass from random proposals
  ([MichePopulation.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/simulation/MichePopulation.cs)).

## Where Ageforge stands

What it already does that the family does not:
- **Trade conserves coin.** Buyers pay sellers and tolls go to crowns, so no coin is made or lost by a trade (trade.rs).
  Coin comes only from mines, the first coin and crown spending at home (`PAID_IN`), and leaves through wear, taxes and
  debt written off (stewardship.rs). Ultima Online's shops were a gold spigot
  ([Koster](https://www.raphkoster.com/?p=16263)).
- **Hoarding is handled by a rule.** A town spends a tenth of its coin above a quarter of its income each year (`SPEND`,
  `HOARD`), which addresses the liquidity collapse Koster describes.
- **Empty markets do not read as content.** Since rules 20 and 21 a price counts the want that went without
  (`SHORT_READ`). bazaarBot needed a manual override for its version of the problem.
- **Prices are damped by design.** Prices and demand move a third of the way to target each year (`SMOOTH`).
- **Buyers compare landed cost across a network.** Carriage, tolls, the risk of the way and a dealers' tenth are added
  up over as many as eight links, using prices heard four times a year. Bannerlord and Patrician price each town on its
  own.
- **Credit and default exist for towns and for crowns.** bazaarBot lists the absence of loans as a limitation.
- **Calibration against history.** Bankrupt crowns, forced loans, poverty, class shares, upper-class wealth and wool and
  cloth volumes are set against historical ranges, and plague tolls are measured too: a median great-pestilence toll of
  44.7%, with 13 of 13 worlds inside the band (research/2026-12-09-disease/README.md). No game in this family publishes
  such a calibration.
- **Predators are already stabilised.** They limit themselves quadratically, and predation is capped at two-fifths of a
  prey species per region per year.
- **Sickness follows the year's real trade, and immunity fades** as survivors die and children are born. Gomez and
  Verdu's SIS model has a fixed network and no immunity.
- **Eruptions can be limited to one hemisphere**, matching Tambora sparing Scandinavia and eastern Europe.
- **Bounties arise inside the world.** Towns fund them from their own wealth; in Majesty they come from the player's
  treasury.
- **Policy networks are inherited and selected across generations**, and `State::explain` shows what a mind leans
  towards. Black & White's creature learns within one life; only the sequel let players revisit and fine-tune what it
  had learnt ([Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_2)).
- **Outcomes are versioned.** Rules versions, golden hashes and byte-for-byte replay go further than Armoria's single
  frozen hash.

What the family does that Ageforge lacks:
- **No profit-to-job feedback found:** nothing in trade.rs links a sector's profit to the choice of work; how economy.rs
  fills jobs was not checked (Doran and Parberry, bazaarBot).
- **No money-driven inflation:** prices never respond to the coin stock (price revolution).
- **No interest rate that answers to the economy** (EconAgent).
- **No published economy table:** there is no faucet-and-sink table, price index or measure of price spread between
  towns (EVE).
- **Climate does not reach wild species:** temperature and rain do not affect them, and species have no temperature
  tolerance (Madingley, Thrive, SimEarth).
- **No local ecology turnover:** no local extinction, no minimum viable population and no recolonisation (Thrive,
  Levins). Migration also wraps across the map's edges (sea to sea, since every map has a rim of sea) and may drain
  coastal stock into the sea, which has not been checked against a run.
- **No size bias in hunting**, and no naive prey on newly settled land (megafauna overkill).
- **Eruptions never feed the long trend**, so no eruption cluster can start a cold age (volcanic records).
- **Plague waves are not tied to climate** (Schmid et al.).
- **No movement between classes** (EU5).
- **No ruler or god bounties:** heroes have no class weighting in quest choice and pay no tithe (Majesty).
- **No belief in the god:** nothing records belief in the god, habituation to its acts, or one-shot lessons from it
  (Black & White).
- **No heraldry** (Armoria).

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Measures of market integration in calibration.md: grain price dispersion, gaps against carriage, volatility, co-movement | [EVE](https://www.eveonline.com/news/view/monthly-economic-report-march-2025), [Doran and Parberry](https://ianparberry.com/pubs/econ.pdf), [Patrician](https://steamcommunity.com/app/33570/discussions/0/135507855755812062) | game/src/books.rs calibration, reading trade.rs `Market` and `Lane` | 5 | S | Read-only, so no rules bump. The historical bands are unsourced, so treat them as design until sourced |
| A faucet-and-sink table and a Laspeyres price index over the 29 goods | [EVE](https://www.eveonline.com/news/view/monthly-economic-report-december-2025), [Simpson](https://gwern.net/doc/economics/1999-04-07-simpson-theingameconomicsofultimaonline.html) | stewardship.rs `coin_round`, `money_year`; books.rs | 4 | S | Accounting only. Keep it derived and unsaved to avoid a save-format step |
| Decide whether the price level answers to coin: a slow nominal level, or a README statement that prices are real | [Price revolution](https://en.wikipedia.org/wiki/Price_revolution); Ultima Online, where new gold faucets cut the coin's value ([Koster](https://www.raphkoster.com/?p=16263)) and counterfeiting caused extreme inflation ([Simpson](https://gwern.net/doc/economics/1999-04-07-simpson-theingameconomicsofultimaonline.html)); [EconAgent](https://arxiv.org/html/2310.10436) | trade.rs base and curve; stewardship.rs `money_year` | 3 | M | Rules bump and new hashes. The trade constants tuned over twelve worlds would need retuning. Inflation also shrinks crown debt |
| Classes that move: promotion after good years, demotion after famine or debt, income spread that varies | [EU5](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/), [EconAgent](https://arxiv.org/html/2310.10436) | economy.rs class block; books.rs rows | 4 | L | Large outcome change and a save-format change. Could push poverty and flight outside the demographic test's ranges |
| Jobs drawn slowly towards sectors priced above their norm, with an override for unmet want | [Doran and Parberry](https://ianparberry.com/pubs/econ.pdf), [bazaarBot](https://gamedeveloper.com/design/bazaarbot-an-open-source-economics-engine) | economy.rs job allocation, reading `Market.price` and `Market.norm` | 3 | M | Fast drift gives a cobweb cycle, so use a window of several years. Rules bump |
| Let the weather reach the wild: regional temperature and rain feed capacity and forage, and species gain a temperature tolerance | [Madingley](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001841), [Thrive](https://www.revolutionarygamesstudio.com/devblog-46-environmental-tolerances-update), [SimEarth](https://en.wikipedia.org/wiki/SimEarth) | ecology.rs capacity and forage, reading climate.rs grids (both on 6-league cells) | 4 | M | Rules bump. A bad decade may end species that are already thin. Tune the coupling against the calibration report |
| Local extinction with a per-region floor, rescue by migration, and a refuge for scarce prey | [Thrive](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/simulation/MichePopulation.cs), [Levins](https://en.wikipedia.org/wiki/Metapopulation), [Madingley](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001841) | ecology.rs extinction loop and predation demand | 3 | M | A floor set too high cascades. Test that predators do not starve. Rules bump |
| Stop the edge wrap and coastal drain, then add risk by area and isolation and a species-area row in calibration | [Island biogeography](https://en.wikipedia.org/wiki/Insular_biogeography) | ecology.rs migration; calibration writer; landmass settings | 3 | M | Check first whether the world map itself wraps. Rules bump |
| Hunting that falls hardest on the largest beasts, and on newly settled land | [Quaternary extinction](https://en.wikipedia.org/wiki/Quaternary_extinction_event) | ecology.rs cull term | 3 | S | The source table does not say whether it counts species or genera. Exempt mythic species. Rules bump |
| Eruption clusters feed the long trend; calibration records the share of the coldest years that follow eruptions | [Carbon Brief](https://www.carbonbrief.org/?p=12464), [536](https://en.wikipedia.org/wiki/Volcanic_winter_of_536) | climate.rs `Climate::year` | 4 | S | Two years is an upper bound for one eruption, not a typical length. More famine, so check the demographic test. Rules bump |
| An outside plague reservoir that responds to its region's weather and reaches ports 10 to 15 years later | [Schmid abstract](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:10.1073/pnas.1412887112&resultType=core&format=json), [ScienceDaily](https://www.sciencedaily.com/releases/2015/02/150224083102.htm) | disease.rs `plague_year`, reading climate history | 3 | M | Disasters become correlated, and the 300-year guard needs rethinking. Only the lag is confirmed. Rules bump |
| Count strikes per town against its degree and clustering on the trade network | [Gomez and Verdu](https://pmc.ncbi.nlm.nih.gov/articles/PMC5338018/) | calibration writer; disease.rs | 2 | S | Report only. "Struck more" comes from their simulation; "died more" is a correlation in the overall network |
| Ruler and god bounties whose purse can be raised or cancelled but never refunded | [Majesty](https://en.wikipedia.org/wiki/Majesty:_The_Fantasy_Kingdom_Sim), [Majesty 2](https://en.wikipedia.org/wiki/Majesty_2:_The_Fantasy_Kingdom_Sim) | wardens.rs; agency.rs order; godmode.rs act | 4 | S | Recorded orders and acts replay. Cap divine purses |
| Class and temperament weights in a hero's choice of quest | [Majesty](https://en.wikipedia.org/wiki/Majesty:_The_Fantasy_Kingdom_Sim) | wardens.rs quest score; tables.rs | 3 | S | Keep the number of random draws unchanged. Rules bump |
| Heroes tithe part of a bounty or loot to their hall | [Majesty](https://en.wikipedia.org/wiki/Majesty:_The_Fantasy_Kingdom_Sim) | wardens.rs payout and Hall | 3 | M | A new saved field and a rules bump. Moves wealth between heroes and halls |
| God's approval or rebuke as a one-shot gradient step on a house mind | [Black & White](https://www.eurogamer.net/black-and-white-lionhead-peter-moylneux-retrospective-google-deepmind-gemini-ai) | minds.rs; mind.rs `Mlp::backprop`; godmode.rs; explain.rs | 4 | M | Contradicts "never learns from a lesson", so document it as divine teaching. With one house already on 41 of 49 thrones, cap it per reign |
| Divine favour added to a hero's reward before the guild's yearly lesson | [Black & White](https://en.wikipedia.org/wiki/Black_%26_White_(video_game)) | heroes.rs reward and `guild_learn`; godmode.rs | 3 | S | `GUILD_CLIP` limits the effect, so explain should say so |
| Awe that wears thin with repeated miracles | [Black & White](https://en.wikipedia.org/wiki/Black_%26_White_(video_game)) | godmode.rs; `Religion` in people.rs; opinion.rs | 3 | M | God acts first need an effect on belief. New saved counters |
| Seeded house arms from a side stream, with cadet arms by kinship and marks of difference | [Armoria](https://github.com/Azgaar/Armoria), [FMG](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/src/model/political/emblems-generator.ts) | new core/src/heraldry.rs; books.rs dynasties | 4 | M | Must never draw from the main stream. Over deep lineages, arms drift until the family likeness is gone |
| Pin generated presentation with a hash test over many seeds | [Armoria](https://raw.githubusercontent.com/Azgaar/Armoria/master/tests/generation.test.mjs) | core/tests/heraldry.rs | 2 | S | Each deliberate table change needs a new digest |

## Not confirmed

- **Planetary Life:** the Godot engine, a solo developer in Spain, terrain built from interacting plates, temperature
  and wind, and a store page updated in May 2026 were seen only in search snippets. Whether its climate controls can be
  used during play or only when a world is set up is not stated in the sources. No design postmortem was found.
- **Victoria 3:** the exact price formula (said to be capped at plus or minus 75% of base), what Dev Diary 143's World
  Market changed, and the claim that local prices in patch 1.5 made trade unreliable.
- **EconAgent:** the ACL 2024 venue (2024.acl-long.829) was seen only in a search listing; the anthology page itself was
  not read.
- **Europa Universalis V:** the monthly movement of prices towards a target, and a simulation of centuries before the
  start. The fan wiki's claims on trade capacity and roads are of uncertain date (it shows an update ten months before
  release) and are not used.
- **EVE Online:** that CCP hired an economist in 2007, and a 2:1 ratio of faucets to sinks. The method behind the
  indices is not on the report pages.
- **Patrician III:** a 2003 original release date. Steam shows 18 November 2010 for its own release.
- **The price revolution:** the encyclopaedia credits Earl Hamilton both with the population cause and with the bullion
  data, so his name is left out.
- **Black Death:** Schmid et al.'s trigger shape, the split of the lag into stages, the 11 of 16 reintroduction years,
  the 17 of 46 harbours and the authors' caveat that their list is incomplete. Only the abstract could be read.
- **Climate records:** Buntgen 2016's figures (taken from Wikipedia), Guillet 2017 on Samalas, the primary text of PAGES
  2k, and the Alroy overkill simulations.
- **Ecology:** whether the megafauna table counts species or genera; Thrive's minimum viable population value, how its
  miche tree is built, and the 0.8.0 date; Madingley's 2025-2026 work and MadingleyR.
- **Games not reached:** Dwarf Fortress, Equilinox, Elite Dangerous, X4, Offworld Trading Company, Songs of Syx,
  Starsector, Port Royale and Eco's currencies (pages blocked or not reached). The rules of Civilization VI's climate
  phases and Plague Inc.'s spread could not be read either (fan wikis blocked).
- **Historical market integration (Federico, Allen):** publisher pages were blocked, so no band values are given.
- **Bannerlord:** caravan and workshop details beyond the 2019 blog.
- **Majesty:** flag types and their costs, any Cyberlore postmortem, and Gold HD's release date (Steam and Wikipedia
  disagree).
- **Black & White:** the creature's actual update rule (in Evans's "Varieties of Learning" chapter, which could not be
  read), and the claimed learning window.
- **Armoria:** the total number of charges, whether Armoria's own editor re-imports image files, the licence wording of
  the WappenWiki charges, and the licence file itself (it returned 404).
- **Ideas left out:**
  - Persistent trade lanes and tolls on base value, because both rest on Victoria 3's 2022 design, since reworked.
  - A market warm-up before year 1, because Doran and Parberry's markets never reach equilibrium and EU5's pre-start
    simulation is unconfirmed.
  - A critical community size for childhood sickness, because its source was not checked.
  - SVG arms meant for re-import into Armoria, because that re-import path is unconfirmed.
- **Dropped:** no entry was found wrong outright. Several claims were removed as unsupported: the carnivore and
  herbivore split in Ultima Online, which appears only in an article Koster disputes; that Civilization VI's disasters
  give a reason to settle risky ground; that Majesty 2's maps were added because players asked; and that Black & White
  avoided randomness to keep the creature controllable.

## Sources

- [Planetary Life on Steam](https://store.steampowered.com/app/2471970/Planetary_Life)
- [Planetary Life demo press
  release](https://www.gamespress.com/Sotenbox-Announces-Exciting-New-Demo-for-Planetary-Life)
- [Doran and Parberry, Emergent Economies (PDF)](https://ianparberry.com/pubs/econ.pdf)
- [bazaarBot, Game Developer](https://gamedeveloper.com/design/bazaarbot-an-open-source-economics-engine)
- [Economia.js port](https://github.com/Jimimimi/economia)
- [Simpson, The In-game Economics of Ultima
  Online](https://gwern.net/doc/economics/1999-04-07-simpson-theingameconomicsofultimaonline.html)
- [Koster, The evolution of UO's economy](https://www.raphkoster.com/?p=16263)
- [Koster, UO's resource system (2006)](https://raphkoster.com/?p=517)
- [Koster, UO's ecology](https://www.raphkoster.com/?p=46439)
- [Victoria 3 Dev Diary 54](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-54-trade-revisions)
- [Victoria 3 news index](https://www.paradoxinteractive.com/games/victoria-3/news)
- [Victoria 3, Wikipedia](https://en.wikipedia.org/wiki/Victoria_3)
- [Bannerlord developer blog, GameBanshee relay](http://www.gamebanshee.com/k4cr3)
- [EconAgent, arXiv](https://arxiv.org/html/2310.10436)
- [Madingley, PLoS Biology](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001841)
- [Madingley README](https://github.com/mikeharfoot/Madingley)
- [Thrive
  MichePopulation.cs](https://raw.githubusercontent.com/Revolutionary-Games/Thrive/master/src/auto-evo/simulation/MichePopulation.cs)
- [Thrive auto-evo design thread](https://forum.revolutionarygamesstudio.com/t/nicks-auto-evo-algorithm-episode-1/629)
- [Thrive devblog 43](https://www.revolutionarygamesstudio.com/devblog-43-meshes-and-miches)
- [Thrive devblog 46](https://www.revolutionarygamesstudio.com/devblog-46-environmental-tolerances-update)
- [Thrive progress update, January 2025](https://revolutionarygamesstudio.com/progress-update-01-25-2025/)
- [Gomez and Verdu 2017](https://pmc.ncbi.nlm.nih.gov/articles/PMC5338018/)
- [Schmid et al. 2015 abstract, Europe
  PMC](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:10.1073/pnas.1412887112&resultType=core&format=json)
- [Schmid et al., ScienceDaily release](https://www.sciencedaily.com/releases/2015/02/150224083102.htm)
- [Carbon Brief on Sigl et al. 2015](https://www.carbonbrief.org/?p=12464)
- [Volcanic winter of 536](https://en.wikipedia.org/wiki/Volcanic_winter_of_536)
- [1257 Samalas eruption](https://en.wikipedia.org/wiki/1257_Samalas_eruption)
- [Year Without a Summer](https://en.wikipedia.org/wiki/Year_Without_a_Summer)
- [Medieval Warm Period](https://en.wikipedia.org/wiki/Medieval_Warm_Period)
- [Little Ice Age](https://en.wikipedia.org/wiki/Little_Ice_Age)
- [Paradox of enrichment](https://en.wikipedia.org/wiki/Paradox_of_enrichment)
- [Metapopulation](https://en.wikipedia.org/wiki/Metapopulation)
- [Trophic cascade](https://en.wikipedia.org/wiki/Trophic_cascade)
- [Insular biogeography](https://en.wikipedia.org/wiki/Insular_biogeography)
- [Species-area relationship](https://en.wikipedia.org/wiki/Species%E2%80%93area_relationship)
- [Majesty, Wikipedia](https://en.wikipedia.org/wiki/Majesty:_The_Fantasy_Kingdom_Sim)
- [Majesty 2, Wikipedia](https://en.wikipedia.org/wiki/Majesty_2:_The_Fantasy_Kingdom_Sim)
- [Majesty Gold HD on Steam](https://store.steampowered.com/app/25990/)
- [Majesty 2 on Steam](https://store.steampowered.com/app/25980/)
- [Black & White, Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_(video_game))
- [Black & White 2, Wikipedia](https://en.wikipedia.org/wiki/Black_%26_White_2)
- [Black & White at 25,
  Eurogamer](https://www.eurogamer.net/black-and-white-lionhead-peter-moylneux-retrospective-google-deepmind-gemini-ai)
- [Black & White postmortem, Game
  Developer](https://www.gamedeveloper.com/design/postmortem-lionhead-studios-i-black-white-i-)
- [Armoria repository](https://github.com/Azgaar/Armoria)
- [Armoria API wiki](https://github.com/Azgaar/Armoria/wiki/Armoria-API)
- [Armoria DEVELOPMENT.md](https://github.com/Azgaar/Armoria/blob/master/docs/DEVELOPMENT.md)
- [Armoria generation test](https://raw.githubusercontent.com/Azgaar/Armoria/master/tests/generation.test.mjs)
- [Fantasy Map Generator
  emblems-generator.ts](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/src/model/political/emblems-generator.ts)
- [EVE Monthly Economic Report, December
  2025](https://www.eveonline.com/news/view/monthly-economic-report-december-2025)
- [EVE Monthly Economic Report, March 2025](https://www.eveonline.com/news/view/monthly-economic-report-march-2025)
- [EVE Monthly Economic Report, October 2026](https://www.eveonline.com/news/view/monthly-economic-report-october-2026)
- [Patrician III Steam discussion](https://steamcommunity.com/app/33570/discussions/0/135507855755812062)
- [Patrician III on Steam](https://store.steampowered.com/app/33570/)
- [Patrician IV, Wikipedia](https://en.wikipedia.org/wiki/Patrician_IV)
- [Devereaux on Europa Universalis V,
  ACOUP](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/)
- [Europa Universalis V, Wikipedia](https://en.wikipedia.org/wiki/Europa_Universalis_V)
- [Price revolution](https://en.wikipedia.org/wiki/Price_revolution)
- [Quaternary extinction event](https://en.wikipedia.org/wiki/Quaternary_extinction_event)
- [Plague Inc.](https://en.wikipedia.org/wiki/Plague_Inc.)
- [Civilization VI: Gathering Storm](https://en.wikipedia.org/wiki/Civilization_VI:_Gathering_Storm)
- [SimEarth](https://en.wikipedia.org/wiki/SimEarth)
- [Eco (2018 video game)](https://en.wikipedia.org/wiki/Eco_(2018_video_game))
- [Rain World](https://en.wikipedia.org/wiki/Rain_World)
