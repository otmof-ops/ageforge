# Dragons as their design meant (2026-12-09)

Research and design targets for issue #80 part 1: dragons that can be slain, flee and come back, breed young that
show, take tribute that can lapse or turn to worship, and leave dragon blood in the lines of those who bargain with
them. The tales below are where the shapes come from; the numbers we judge by are **design targets**, chosen for a
consistent fantasy, not calibrated to any record. Where something is history (a chronicle, a translation, a folk
legend as told), it says so; everything under "Design targets" is ours.

- [What the tales tell](#what-the-tales-tell)
- [How simulations give great beasts depth](#how-simulations-give-great-beasts-depth)
- [What main's worlds show](#what-mains-worlds-show)
- [The design](#the-design)
- [Design targets](#design-targets)
- [Judged](#judged)
- [Sources](#sources)

## What the tales tell

**The slayer takes the dragon's name, and the hoard comes back into the world.** In the North, Sigurd "is never
called 'dragon-slayer' ... but always 'Fafnisbani' (slayer of Fafnir)" (*Van Aegir tot Ymir*, DBNL, as shown in the
search results). Britannica's summary of the Völsunga tradition: Fafnir "slew his father, Hreithmar, to obtain the vast
amount of gold" Hreithmar had demanded of Odin, "changed into a dragon to guard his treasure and was later slain by
the young hero Sigurd", who "left with Fafnir's treasure". So a slaying in the world gives the slayer the dragon's own
name as a byname (the bane of that one dragon, not a generic title), and the hoard is split between the slayer and the
realm, as `on_slain` already does for every monster.

**A dragon remembers a wrong and comes back for it, and the tale ties the two.** In *Beowulf* (A. S. Kline's
translation, sections XXXII-XXXIII) the dragon has kept its hoard "For three centuries"; a fugitive takes one cup
("With that golden cup, begged for truce"), and "When the worm woke, conflict followed": it would "burn bright houses,
to men's horror", "The fire-drake had burnt the fortress", and the Geats' "throne-hall had perished". The wrong and the
burning are one story. In the world, a dragon wounded and driven off keeps a grudge against the one who hurt it, their
realm and the town it was hurt at, and years later comes back to that town; the chronicle names the wound it avenges.

**Tribute, its escalation, and its price.** The *Golden Legend* (Caxton's translation, Fordham's Medieval Sourcebook):
"the people of the city gave to him every day two sheep for to feed him", then "when the sheep failed there was taken
a man and a sheep", then the children "by lot", until "the lot fell upon the king's daughter". George "smote him with
his spear and hurt him sore", the princess led the beast into the city with her girdle, and "well fifteen thousand men"
were baptized: a slaying that turned a people's faith. The Wawel dragon of Kraków was paid in cattle, weekly in most
tellings, and Marcin Bielski's *Kronika Polska* (1597) credits a cobbler, Skuba, with killing it by guile, a lamb
stuffed with sulphur (Wikipedia, as shown in the search results; some historians read the tribute as the memory of the
Avars' levies on Wawel hill). The Lambton Worm took "milk from nine cows" a day, and its slayer's broken vow laid a
curse on "nine generations of Lambtons" (Wikipedia and Historic UK, as shown in the search results): a slaying has a
price beyond the fight. In the world, tribute is a tithe of cattle and gold (as `tribute_year` already tells it); a
tithe can fail for a famine (no cattle to send), an empty treasury or a proud new ruler, and a failed tithe is paid in
fire.

**Fear turns to worship.** Dwarf Fortress lets a megabeast become an object of worship: its wiki says megabeasts
appear on a dwarf's relationships "as objects of worship", that a temple can be dedicated to one, and the fan wiki
suggests dwarves come to worship a megabeast after it attacks their settlement in world generation, out of fear and in
hope it spares them, while noting that this placation does not work (DF wiki and Catsplode, as shown in the search
results). The Elder Scrolls' Dragon Cult (UESP) is the fuller form: a theocracy that served dragons, with temples and
dragon priests who ruled for them. In the world, a realm that has paid long enough worships its dragon: a faith of the
dragon is proclaimed by one of its own people, the town under the lair becomes its holy site, and, unlike in Dwarf
Fortress, the worship does something: the faithful do not hunt dragons, their tithe never lapses for pride, and the
dragon guards them.

## How simulations give great beasts depth

- **Dwarf Fortress.** Its named megabeasts are "the dragon, the hydra, the roc and the bronze colossus"; dragons are
  tied to the spheres of fire and wealth. Legends mode lists the historical figures, including those that killed
  megabeasts, and one player's dragon died to a dwarf whose spear "earned its name at this moment". Its own bug tracker
  shows the gap to avoid: a dragon's history often ends "was struck down by a dwarf in [location]", the killer
  unrecorded (DF wiki and bug 11353, as shown in the search results). We record who killed each dragon and how
  (`dragon_log`), and the slayer's own story carries it.
- **Middle-earth: Shadow of Mordor's Nemesis system.** "The simulation stores events such as an orc killing Talion,
  being defeated, escaping", and "a returning rival can refer to the triggering event"; injuries "can be represented
  with scars" (iTechGuides' explainer; Game Informer on the system tracking "the relationship between protagonist
  Talion and the Uruk captains"). A dragon's grudge is that record: who drove it off, where, and when, so that its
  return can say so.
- **A Game of Thrones for Crusader Kings III.** Dragon eggs are a thing of politics: characters "can demand an egg from
  another", the stolen eggs can be "demanded through a Decision", and hatching and cradling succeed by chance set as
  game rules (Nexus Mods page of the More Dragon Eggs submod, as shown in the search results). In the world an egg can
  be stolen from a lair, at the thief's peril, or bought from a dragon by a realm that has paid it long, and the
  hatchling is raised by whoever can bond with it.

## What main's worlds show

Read from the 36 worlds of main at `fd96e0b` (12 seeds, nudges 0, 1 and 2, 480 x 270, 300 years) with a reader over
each `world.snap` and its chronicle, and four of the seeds grown again year by year:

| | 36 worlds |
|---|---|
| dragons ever / alive at year 300 | 310 / 295 |
| slain | 6, all by shinobi clans on "beast" missions (elders and adults among them) |
| killed by a hero, a party, an army or a town's defenders | 0 |
| tamed out of the wild / died of age | 9 / 0 |
| Wardens' Hall dragon quests taken | 0 |
| "takes wing" (a beaten dragon fleeing) | 9 |
| hatched in the world / wyrmlings and young alive at year 300 | 81 / 16 (0.44 a world) |
| tributes begun / lapsed | 430 / 213 |

Why:
- **Nobody fights a dragon.** A hero's hunt never picks one (`heroes.rs` `nearest_monster` skips dragons); the Wardens'
  Hall lets only a party of four at the Star Seal or above take a dragon quest, and parties are rank 0 to 4; reclusive
  dragons (60%) are never posted without a purse; a town's defenders strike for a quarter of their roll, and a dragon
  heals 12% of its wound a year. A dragon from the peaks starts 150 to 450 years old and lives 1,050 to 1,800 years
  (half again for an elder), so none dies of age in 300.
- **Flight is rare and forgets.** Aggressive dragons never flee (`flee_at` 0); the rest flee only when beaten, and
  they are almost never fought. A flight sets only the year (`fled`); `wrath` is written only when tribute lapses, so
  "it will remember who hurt it" was never true.
- **The young are shut out by a world cap.** `breed_dragon` refuses any clutch while seven dragons live anywhere in the
  world. The peaks fill each land towards three dragons, none die, and the cap is reached between years 50 and 175 and
  held: grown again year by year, seeds 1 to 4 had 62% to 95% of their breeder-years shut out (seed 1: 1,542 of
  1,631). Clutches come only in the first century, and those hatchlings are adults by year 300. Tamers take the young
  (under 120) and dragon-merged lines bond hatchlings (under 60).

## The design

- **Slain rarely and at great cost** (`dragons.rs` `dragon_bout`). Whoever comes against a dragon (a Wardens' band, a
  realm's host led by a Dragonslayer, a Dragonslayer alone, a calamity, a shinobi, a town's defenders) meets its
  **guard**: its strength now (its age, size and wounds are in it) times what its stage makes it hard to bring down
  (`STAGE_GUARD`: a wyrmling's half, a young dragon's three quarters, an adult's whole, an elder's three times, an
  ancient's six), and half its parent's guard while it is young and within twenty cells of a living parent. The
  attackers prevail with rules 27's odds, the strength ratio squared (`fates::odds`). Beaten, the dragon takes wing if
  it can (`monsters::takes_wing`: its temper's evasion, a little more for an elder or an ancient, less the more the
  attackers outmatch it, since an overwhelming force pins it), or dies. Those who lose are burned, and the dragon's
  wrath is on their realm ten years.
- **A slaying is a great event** (`dragon_slain`, from `on_monster_slain`, which now says who did it). The slayer takes
  the dragon's first name as a byname, as Sigurd was Fafnisbani ("Glaondorbane"), and the Dragonslayer's calling at
  once, and renown by the dragon's stage; the realm's most gifted maker sings it, as an epic or a song (`works.rs`),
  and later works can take it as their subject; the hoard (a third to the slayer, the rest to the realm), the scale,
  the soulstone and bone by the carcass (one measure for a wyrmling, five for an ancient) come into the world, or the
  lair lies open as a ruin when no one carried the hoard home; `dragon_log` keeps it, and the bestiary counts it.
- **Who comes.** The Wardens' Hall posts a quest on every dragon that raids or has a purse on it, and on every young
  one whatever its temper (the young are where heroes earn their names), its danger the dragon's guard. A band of
  three or more anywhere on its land takes it when it dares (`band_dares`: its odds against the guard at least 0.15,
  and not mostly of a faith that holds the dragons gods); until rules 30 only four at the Star Seal could, and none
  ever did. A hero who holds the Dragonslayer calling, sent hunting by their guild, goes after a dragon they dare
  within forty cells of home (`dragon_quarry`); no one else goes alone. A realm marches against a dragon that burned
  one of its towns last year or whose wrath is on it (`dragon_hosts`), if it has a Dragonslayer to lead the host, a
  town on the dragon's land, the muster's gold, a ruler who is not craven (one chance in four a year, one in two for
  the brave, the wrathful, the arrogant and the zealous) and its marshal reckons the host one chance in twenty; the
  host counts a quarter of the realm's force with the Dragonslayer's own strength, and loses a tenth of its regiments
  on a win, a third on a loss. A calamity near a lair fights its dragon one year in four. A shinobi's "beast" mission
  against a dragon is the same bout.
- **Flight and the grudge** (`dragon_fled`, `dragon_returns`). A beaten dragon that flees keeps a grudge
  (`Monster::grudges`): the realm, the town and the person who drove it off, the year, and the year it will come back
  (15 to 60 years on). It hides ten years in the far peaks to heal (no quest, no tithe, no raids), though the towns go
  on fearing it, since they cannot know it is gone. Due and healed, it returns to that town (or the realm's nearest on
  its land), burns it, keeps its wrath on the realm ten years more, and hunts the one who hurt it if they live; the
  chronicle names the wound ("returns to Ashgate, which wounded it forty years ago").
- **The young** (`breed_dragon`, `dragon_room`, `dragon_young`). The world cap of seven dragons is gone: a dragon breeds
  while its land has a free territory (a far place forty-five cells from every dragon on it, the spacing the peaks
  keep) for each wyrmling already waiting there and one more. A hatchling is hidden in the lair until fifty, takes its
  first flight at twenty, makes its first lair at fifty (thirty cells from every other dragon, the most game; else it
  stays in its parent's shadow), burns its first town, comes of age at 150; each step is told. In its first five years
  a thief, rogue or beastspeaker living within thirty cells may try for it, by night, with rules 27's surprise against
  the hatchling and a share of its parent, often away hunting; caught, the thief burns, and either way the parent
  keeps a grudge against the thief's town. A realm that has paid twenty years may buy a hatchling for twice a year's
  revenue. Stolen or bought, it is raised by a dragon-merged person or a skilled beastspeaker of the realm, or dies in
  its cage.
- **Tribute's story** (`monsters::tribute_year`, `worship`, `pact`). A tithe lapses for an empty treasury, a famine in
  towns holding most of the people under the dragon, or a proud new ruler (never one whose faith holds the dragons
  gods); the lapse is a grudge due at once, and the next burning of that realm's towns says what it was for. Forty years
  paid, a realm may come to worship its dragon (one chance in twenty a year): a faith of the dragon (`dragon veneration`
  and one tenet more) is proclaimed by a priest or the zealous in the town nearest the lair, its holy site
  (`Monster::cult`). A dragon guards its tributaries' towns from every other beast and burns first the towns of those
  at war with them.
- **Dragon-kin** (`pact`). The ruler of a realm that worships its dragon (its holy site in the realm, or the realm's or
  the ruler's own faith) may make a pact at the lair, one chance in thirty-three a year: a year's revenue into the
  hoard, and the dragon's blood in their line (`dragonblood`, which passes as the power bloods do). The dragon-blooded
  as a creature race, and kobolds, are parts 3 and 4.

## Design targets

Judged on the 12 seeds with nudges 0, 1 and 2 (36 worlds, 300 years), against main's 36:

| Target | Design | Why |
|---|---|---|
| dragons slain per world-century | 0.5 to 3 (1.5 to 9 a world in 300 years), and at least one in 9 of the 12 nudge-0 worlds | rare, but not never: a great event a generation or two apart |
| elders and ancients among the slain | at most one in five | "nearly unkillable" |
| wyrmlings and young alive at year 300 | 1 or more a world on average, in at least 8 of the 12 nudge-0 worlds | the young show |
| beaten dragons that flee ("takes wing") | 3 or more a world | a flight is the start of a grudge |
| grudges that return | 1 or more a world | and it comes back |
| dragon faiths (worship) | in at least 3 of the 12 nudge-0 worlds | long tribute turns to worship somewhere, not everywhere |
| dragon pacts (dragon-kin) | at least 1 over the 36 worlds | rare |
| dragons alive at year 300 | 5 to 15 a world, none at 0 | no running away, no dying out |
| the four peoples' medieval bands | held against main's own spread | dragons must not move deaths, births or growth |

## Judged

Rules 30 against main at `fd96e0b`, each on the 36 worlds (12 seeds, nudges 0, 1 and 2, 480 x 270, 300 years):

| Target | Design | Rules 30 | Main |
|---|---|---|---|
| dragons slain per world-century | 0.5 to 3 | **0.62** (67 slain: 59 by bands, 3 by hosts, 3 by calamities, 2 by shinobi) | 0.06 (6, all by shinobi) |
| nudge-0 worlds with a slaying | 9 of 12 | **8 of 12** (missed by one) | 1 of 12 |
| elders and ancients among the slain | at most 1 in 5 | **7 of 67** | not recorded |
| wyrmlings and young alive at year 300 | 1 a world, in 8 of 12 | **2.2 a world, in 9 of 12** | 0.44, in 2 of 12 |
| beaten dragons that flee | 3 a world | **2.4 a world** (86; missed) | 0.25 (9) |
| grudges that return | 1 a world | **1.2 a world** (43) | none (nothing was remembered) |
| dragon faiths | in 3 of 12 | **in 6 of 12** (15 over 36) | none |
| dragon pacts | 1 over 36 | **16** | none |
| dragons alive at year 300 | 5 to 15, none at 0 | **3 to 18, median 10** (two worlds above 15, one at 3) | 6 to 12, median 8 |
| hatched in the world | | 224 (6.2 a world) | 81 |
| tithes begun / stopped | | 321 / 161 | 430 / 213 |
| eggs stolen / sold | | 13 / 1 | none |
| Wardens' dragon quests in the Hall's kept log (its last 2,000 to 3,000 quests) | | 246 on a draft of this change (62 slain, 66 driven off, 118 beaten back) | 0 |

**The misses, and why they stand.** Fights are bounded by real things: most young dragons hatch on lands where no
band of three lives (seed 4: of 401 young-dragon-years out of a parent's wing, 28 band-and-quest pairings), and a young
dragon still within twenty cells of its parent is out of reach (seed 3: band odds near nought). Elders are nearly
unkillable by design, so a world of elders alone has no slaying. Those set the flights (2.4 a world) and the worlds
with a slaying (8 of 12). Turning the dare or the wing down to meet the numbers is what the realism rule forbids. The
alive range is wider than main's because dragons now breed up to their lands' room: the worlds above 15 are those of
wide wild land (seed 10 at nudge 2 hatched 13), and the world at 3 is one where heroes slew four of its seven.

**The four peoples.** Every calibration band holds: the 36 worlds have fewer verdicts outside a band than main's (one
world's mean age at death for those reaching 20 is 43.6 against a floor of 44, in a world with no dragon fight at
all). `ageforge stats --spread` against main's drift flags 11 of about 100 measures, about what chance gives (it says
1 in 10): items, risings, `age_at_death_from_20`, `clergy_pct` and the culture, heroes and politics events below;
trade loads, comforts, `largest_host_pct` and trade events above. Each paired 95% interval includes no change except
`age_at_death_from_20` (0.989, from 0.978 to 1.0005, which just includes it). On a draft of this change dragons were
0.7% of the deaths of the human cohort from twenty (0.4% on main), too few to move its mean by half a year; the
cohort's makeup differed (fewer of it, fewer dying old).

**What was found on the way.** A first draft let healing dragons put no fear on the towns. Towns, foundings, markets
and works then fell 4% (moved): the Wardens' Hall posts escorts only between towns under threat, and completed escorts
fell 17%. The towns go on fearing a dragon that has gone to heal, as they would; with that, towns are not moved
(0.981, from 0.945 to 1.018). Dragon burnings were checked against main year by year on seeds 1 to 6 (86 on main, 77
here), and the threat dragons put on towns is lower than on main (13,861 against 18,184), so dragons do not press on
the towns harder than they did.

## Sources

- *Van Aegir tot Ymir*, DBNL, on "Fafnisbani" (search result): https://dbnl.org/tekst/verm064vana01_01/verm064vana01_01_0017.php
- Britannica, "Fafnir" (search result): https://britannica.com/topic/Fafnir
- *Beowulf*, trans. A. S. Kline, part 7 (sections XXXII-XXXIII), opened: https://www.poetryintranslation.com/PITBR/English/BeowulfPart7.php
- Jacobus de Voragine, *The Golden Legend*, "The Life of S. George", Caxton's translation, Fordham Medieval Sourcebook, opened: https://sourcebooks.web.fordham.edu/basis/goldenlegend/GL-vol3-george.asp
- "Wawel Dragon", Wikipedia (search result): https://en.wikipedia.org/wiki/Wawel_Dragon
- "Lambton Worm", Wikipedia (search result): https://en.wikipedia.org/wiki/Lambton_Worm ; Historic UK: https://www.historic-uk.com/CultureUK/Lambton-Worm-Sir-John-Lambton/
- Dwarf Fortress wiki, "DF2014:Megabeast" (search result; the page itself refused us with HTTP 429): https://dwarffortresswiki.org/index.php/DF2014:Megabeast ; Catsplode mirror: https://catsplode.com/index.php/DF2014:Megabeast ; "Pray": https://dwarffortresswiki.org/index.php/Pray ; bug 11353: https://dwarffortressbugtracker.com/view.php?id=11353
- UESP, "Lore:Dragon Cult" (search result): https://en.uesp.net/wiki/Lore:Dragon_Cult
- "How Shadow of Mordor's Nemesis System Works", iTechGuides, opened: https://www.itechguides.com/how-shadow-of-mordors-nemesis-system-works/ ; Game Informer (search result): https://www.gameinformer.com/b/news/archive/2015/01/20/shadow-of-mordor-s-nemesis-system-was-once-a-bit-more-complicated.aspx
- AGOT More Dragon Eggs, Nexus Mods (search result): https://nexusmods.com/crusaderkings3/mods/156
