# Living worlds entered as one person, and life simulators

This family puts the player inside a world as one person, or one line of people, while everything else goes on without
them. It covers wandering role-playing games whose factions shift on a clock, dynasty sandboxes where play passes to a
child, raising and life sims that run a life as a series of short choices, and the ruler games descended from The
Sumerian Game that ask a few questions each year. Ageforge has the same basic shape. A seat makes a handful of yearly
choices for one person inside a world that runs by itself. It can be immersive, and it passes to an heir at death.
Ageforge differs in two ways: its whole world is simulated for everyone, and it replays byte for byte. The family is
stronger in what the one person is told, what they are asked, and what is left to them.

## The projects

Planetary Life was named for this family, but no checked entry on it exists, so it is not described here (see Not
confirmed). The deep entries follow, nearest to Ageforge first.

### The Scroll of Taiwu: Beyond The Dome
ConchShip Games (Yunnan). Early Access 21 Sep 2018, 1.0 on 17 Jun 2026, three DLCs on 29 Sep 2026
([Steam](https://store.steampowered.com/app/838350/), [Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=838350&count=20&maxlength=1500&feeds=steam_community_announcements)).

A wuxia life sandbox. The player is the current heir of the Taiwu clan in a generated world of thousands of NPCs, who
age, marry, swear brotherhood or blood feud, and die on a monthly clock
([Steam](https://store.steampowered.com/app/838350/)).

- **The Taiwu line.** The title passes down the generations, which Wikipedia describes as generational inheritance
  ([Wikipedia](https://en.wikipedia.org/wiki/The_Scroll_of_Taiwu)). Each NPC's "Wariness toward the new Taiwu" is set up
  again at the handover. A corrupted heir can enter Xuan Hell instead of the usual inheritance ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=838350&count=20&maxlength=1500&feeds=steam_community_announcements)).
  The rules for choosing a successor, and what a successor inherits, are not published (see Not confirmed).
- **Rank balancing without spawning.** Patch 26-8-17 changed three things. A newborn's tier in its sect or town faction
  is drawn within a range, weighted towards thinly populated tiers. A marriage into a distant region is blocked if the
  NPC's organisation lacks enough adults. When a faction changes, its underage members are promoted ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=838350&count=20&maxlength=1500&feeds=steam_community_announcements)).
- **Saving on the clock.** The game autosaves only at the month change and has no manual saves. The [antyweb
  review](https://antyweb.pl/recenzja-the-scroll-of-taiwu-beyond-the-dome-chinski-fenomen-ktory-nie-bierze-jencow)
  reports sudden shutdowns that risk losing a sizeable part of a session.
- **Breaking saves at 1.0.** The pre-1.0 TEST-branch world is kept on Steam under the name "EA Classic Edition". A
  one-step tool converts its Imprinted Characters into 1.0 characters ([Steam news, June
  2026](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=838350&count=6&maxlength=3000&enddate=1781800000&feeds=steam_community_announcements)).

The March 2026 delay letter says "running through a full testing cycle alone takes an entire week". On launch night the
studio wrote "we have not delivered a 'perfect' realm to you" ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=838350&count=6&maxlength=3000&enddate=1781800000&feeds=steam_community_announcements)).
Antyweb praises the stories that come out of the NPCs. It faults the entry barrier, effect text with no numbers
("greatly increases") and the thin main story
([antyweb](https://antyweb.pl/recenzja-the-scroll-of-taiwu-beyond-the-dome-chinski-fenomen-ktory-nie-bierze-jencow)).

Where it meets Ageforge: both keep a large population alive and pass play along a line. Ageforge's `heir_of`
(game/src/agents.rs) takes the throne-taker of the same house, or else the eldest living child, and otherwise empties
the seat. It carries nothing of what the predecessor knew, and nothing found in Ageforge balances ranks the way Taiwu
does (its guild chapters leave posts empty rather than refill them).

### Dwarf Fortress, adventure mode
Bay 12 Games (Tarn and Zach Adams). Developed since 2002. Adventure mode released on Steam and itch.io on 23 Jan 2025
([gamespress](https://gamespress.com/DWARF-FORTRESS-ADVENTURE-MODE-NOW-AVAILABLE)). Active: the development page,
updated 18 Dec 2025, aims the next release at magic, armies and diplomacy ([dev
page](http://www.bay12games.com/dwarves/dev.html)).

One adventurer walks a world whose history was simulated over centuries. The release added a Chosen difficulty, in which
the character is "guided by the hand of a (generated, simulated) deity" through a region's temples and priests
([gamespress](https://gamespress.com/DWARF-FORTRESS-ADVENTURE-MODE-NOW-AVAILABLE)). The planned items on the development
page read like a specification for one person in a big world ([dev page](http://www.bay12games.com/dwarves/dev.html)):

- "Receiving tips and rumors (both modes)", overheard conversations for a thief, and supply and demand news from
  travellers for a trader;
- reputation with populations, governments, families and individuals, and "Being called out by others if you are famous
  or a stranger in town";
- trade and tribute "with actual caravans moving on the map", and attacking armies drawn from "actual groups moving on
  world map".

The same page says the conspiracy-chain work was largely set aside before the Steam release and will be broken into
smaller pieces. The Adams brothers say "Now the entire world is connected in ways you can actually see"
([gamespress](https://gamespress.com/DWARF-FORTRESS-ADVENTURE-MODE-NOW-AVAILABLE)).

Where it meets Ageforge: Ageforge's seat already changes the same recorded world everyone lives in, which Bay 12 plans
but has not shipped for caravans and armies. Ageforge lacks recognition by fame and rumour that travels.

### The Elder Scrolls II: Daggerfall, read through Daggerfall Unity
Bethesda Softworks made the original; its release year is not confirmed here. The open C# reimplementation, [Daggerfall
Unity](https://github.com/Interkarma/daggerfall-unity), is active.

One character wanders a huge generated region while factions, rulers and provinces change on a timer. The
reimplementation makes that clockwork readable.

- **Reputation that spreads.** A faction has one of 16 types
  ([FactionFile.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/API/FactionFile.cs)),
  three allies, three enemies and a parent. Reputation is clamped to -100..100. With propagation, allies get amount/2,
  enemies get -amount/2, and the change walks the faction tree
  ([PersistentFactionData.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/Player/PersistentFactionData.cs)).
- **A world clock.** Every 7 game days, each faction's power moves by one on a roll against its parent's, allies',
  ruler's and enemies' power. Every 38 days, alliances, rivalries, wars, new rulers and famine can change. Every 112
  days, reputations normalise
  ([PlayerEntity.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/Entities/PlayerEntity.cs)).
- **Rumours that age.** Each change posts a numbered rumour: 1400 is a new alliance, 1480 a new ruler, and 1477 the
  general famine message
  ([PlayerEntity.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/Entities/PlayerEntity.cs)).
  Non-quest rumours expire 43,140 classic minutes after posting, and expired rumours are removed at each conditions
  update. An NPC gives at most one answer to "any news?" per conversation (spymasters are exempt), and a rumour bound to
  a region is told only there
  ([TalkManager.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/TalkManager.cs)).
- **Reaction.** Faction reputation plus biography and social-group modifiers sets the greeting tier (0, 10 or 30) and
  whether the NPC talks at all
  ([TalkManager.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/TalkManager.cs)).

The comments show the rebuilders guessing at intent. Classic ran the conditions update every 266 days, and the author is
"pretty sure it was supposed to be every 38 days"
([PlayerEntity.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/Entities/PlayerEntity.cs)).
Knightly-order propagation was added on purpose, and the common-allies formula was reconstructed
([PersistentFactionData.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/Player/PersistentFactionData.cs)).

Where it meets Ageforge: `news_for` gives a seat up to 20 recent chronicle lines naming its person or realm, with no
distance, delay or limit on who knows what. The `Hand` keeps no standing with groups.

### Mount & Blade II: Bannerlord (and Warband)
TaleWorlds Entertainment. Warband 2010. Bannerlord early access 27 Mar 2020, full release 25 Oct 2022. War Sails 26 Nov
2025 ([Wikipedia](https://en.wikipedia.org/wiki/Mount_%26_Blade_II:_Bannerlord)).

One character rises through a map of lords, caravans and kingdoms that make war without the player.

- **Renown held by the clan.** Renown now belongs to the clan, where in Warband it belonged to the person, so that under
  permadeath "an eligible heir" continues "with the clan's reputation intact" ([developer blog via
  GameBanshee](http://www.gamebanshee.com/kccy3)). Warband allowed marriage. Bannerlord adds children, and if the player
  character dies, a child can inherit their soldiers and fiefs and become the player
  ([Wikipedia](https://en.wikipedia.org/wiki/Mount_%26_Blade_II:_Bannerlord)).
- **Kingdom decisions.** A clan leader sponsors a proposal at an influence cost. Other clans weigh their benefit, the
  odds ("Clans will be unlikely to waste influence to support a lost cause") and their relation to each sponsor. Votes
  shift relations, and the ruler can overrule at an influence cost equal to the gap between majority and minority. The
  December 2019 blog describes planned behaviour and gives no numbers ([GameBanshee](http://www.gamebanshee.com/3whda)).

The free update that came with War Sails revamped the AI, added random events and reworked alliances and trade, years
after launch ([Wikipedia](https://en.wikipedia.org/wiki/Mount_%26_Blade_II:_Bannerlord)).

Where it meets Ageforge: the `take` order makes a fresh `Hand` for the heir, so the predecessor's leads, hooks and talk
are lost. Only a ruler can lean on policy or declare war.

### The Guild 1 Remake: Europa 1410
Ashborne Games, published by THQ Nordic. In Early Access since 17 Sep 2026 with six cities and eight professions. Mostly
Positive (71% of 914). Update 0.6.0 came on 3 Dec 2026, and 1.0 is aimed at summer 2027
([Steam](https://store.steampowered.com/app/2977260/), [Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=20&maxlength=1500&feeds=steam_community_announcements)).

An economic simulator of medieval city life: a family business, workshops, city offices, bribery, and a dynasty kept
going by marriage and named heirs ([THQ
Nordic](https://thqnordic.com/news/love-legacy-and-lineage-the-latest-the-guild-europa-1410-dev-diary-explores-dynasty-life)).

- **Fertility against labour.** Time with the spouse raises the chance of a child. Asking the spouse to help with
  business lowers the marriage's fertility rate ([dev
  diary](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=3&maxlength=0&enddate=1773400000&feeds=steam_community_announcements)).
- **A named heir, and the city's cut.** Any child aged 15 or over, or the spouse, can be named heir. The heir takes "all
  your titles, buildings and money - at least what's left after the city gets its cut", and the diary advises "an heir
  and a few spares" ([dev
  diary](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=3&maxlength=0&enddate=1773400000&feeds=steam_community_announcements)).
  Since 0.5.2, a head who dies without an heir leaves the property to the city ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=20&maxlength=1500&feeds=steam_community_announcements)).
- **Family members as agents.** Since 0.5.0 the player picks which offices each family member applies for. Hired
  managers run production within the authority they are given. Version 0.6.0 adds Infamy beside Renown, and Town Hall
  titles now need Renown instead of wealth ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=20&maxlength=1500&feeds=steam_community_announcements)).

In August 2026 the studio described the game as "focusing on managing your business, dynasty, and politics from a
strategic perspective", "rather than by directly controlling your characters" ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=1&maxlength=0&enddate=1787400000&feeds=steam_community_announcements)).
Early Access showed the cost of giving everyone the same actions. Babies could press charges until 0.4.1, and later
sharing inheritance and other actions were restricted to adults ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=20&maxlength=1500&feeds=steam_community_announcements)).

Where it meets Ageforge: no act names an heir, and no seat can steer a relative into an office.

### Medieval Ascendant
netplay Entertainment. A free Prologue has been out since 31 Jul 2026 (recent reviews Mixed, 45% of 11). Version 0.7
came on 18 Nov 2026, and the full game is planned for January 2027
([Steam](https://store.steampowered.com/app/4860010/), [Prologue](https://store.steampowered.com/app/4895130/)).

A serf-to-noble dynasty game across five provinces, each with a local market and a simulated population
([Steam](https://store.steampowered.com/app/4860010/)).

- **Towns that build to demand.** Since 0.3.0, towns build to observed demand and plan production chains, and traders
  route by margin ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=1&maxlength=0&enddate=1785990000&feeds=steam_community_announcements)).
- **What the player knows.** In v0.7 households keep their own stock, and "The market remembers prices you have seen":
  the player sees a remembered snapshot of prices, not live ones. Craft quality follows skill rather than dice ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=1&maxlength=0&feeds=steam_community_announcements)).
- **Omens and succession.** Also in v0.7, crises come with omens, some of them false alarms, and houses get patrilineal,
  matrilineal or cognatic succession laws ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=15&maxlength=2000&feeds=steam_community_announcements)).
- **Seasons and legacies.** The player gets five action points a season and picks a yearly ambition each winter ([Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=15&maxlength=2000&feeds=steam_community_announcements)).
  Legacies develop in tiers, with a focus on economy, combat, diplomacy, intrigue or dynasty
  ([Steam](https://store.steampowered.com/app/4860010/)).

The patch notes record feedback loops that needed guards. Version 0.4.0 capped price swings at ±30%. Version 0.3.0 says
population "no longer declines purely from unemployment" and that movement between classes "no longer oscillates"
([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=15&maxlength=2000&feeds=steam_community_announcements)).

Where it meets Ageforge: remembered prices and false omens fit the immersive seat. Ageforge's market, with 29 goods
priced in every town, is far wider.

### Wildermyth
Worldwalker Games. Released; years not confirmed here ([wiki](https://wildermyth.com/wiki/Legacy)).

Short tactical campaigns in which heroes age, retire and die. Survivors and retirees join a Legacy, and dead heroes join
only if a tomb was built for them or they died in the final battle. Promotions place heroes in tiers 1 to 5, which keep
1 to 5 abilities. In a new campaign each town offers about 14% of the Legacy heroes in each category in place of
farmers, at most 5 per category. No hero appears in two towns, and the spread is fixed at campaign start
([Legacy](https://wildermyth.com/wiki/Legacy)). Promoted heroes keep their history. Recruited heroes keep themes, maimed
limbs (except Petrified) and hook resolutions ([Legacy](https://wildermyth.com/wiki/Legacy)). Every hero starts with
three history lines (Origin, Anecdote and Motivation) that set stats and seed hooks. The lines themselves cannot be
queried, only the aspects they set ([History](https://wildermyth.com/wiki/History)).

Where it meets Ageforge: the caps stop a growing roster from crowding out new people. Seeded hooks answer the Vaelith
run's finding that after her ambition was met in year 327 "nothing in the world pulled at her"
(research/2026-12-07-vaelith/README.md).

### Watch Dogs: Legion
Ubisoft, with Clint Hocking as creative director. Released.

Any Londoner can be recruited, played, and killed for good. "At the core of everything is a relational database called
Census." When the player profiles a spawned NPC, Census fills in an identity whose fields feed each other (clothing sets
the job, income narrows where they can live) and keeps the person in the world. A mission is recast for each persona,
for example a bin man whose brother is held by a crime family, or a politician whose secret agent has been detained
([PCGamesN](https://www.pcgamesn.com/watch-dogs-legion/missions)). Relatives react to a death. Hocking recruited Lionel
Galant by rescuing his father from an Albion cage, and later saw the two together in the world. He brought in Kent
Hudson to cut systems that were too "design nerd-y" to matter to players ([Game
Developer](https://gamedeveloper.com/design/why-clint-hocking-wanted-every-npc-in-i-watch-dogs-legion-i-to-be-playable)).

Where it meets Ageforge: every Ageforge person already has a recorded life, so nothing is invented when someone looks.
What is missing is choosing the next seat by browsing lives near the dead person.

### Elin
noa (Lafrontier), maker of Elona. Early Access since 1 Nov 2024, with EA 23.362 out on 22 Nov 2026 and no 1.0 date. 94%
positive across 3,918 English reviews ([Steam](https://store.steampowered.com/app/2135150/Elin/), [Steam
news](https://store.steampowered.com/feeds/news/app/2135150/)).

A sandbox roguelike sold as a sequel to Elona, in which one adventurer also claims land, raises a settlement and pays
taxes. It sold about 350,000 copies to the end of 2025 and has close to 1,500 mods
([AUTOMATON](https://automaton-media.com/en/wp-json/wp/v2/posts/55686)).

- **Catch-up only where the player is.** A zone runs only while the player is in it. On entry, `Zone.Simulate` steps the
  hours since the player last left. Hours beyond a configured cap are not stepped one by one but still count towards
  elapsed days, residents' work and item decay. During sleep a further limit applies, and the rest is carried to the
  next sleep or visit ([decompiled Zone.cs, EA 23.365
  Nightly](https://elin-modding-resources.github.io/Elin-Decompiled/Zone_8cs_source.html),
  [VirtualDate](https://elin-modding-resources.github.io/Elin-Decompiled/classVirtualDate.html)). Since 23.352, catch-up
  during sleep is limited to one week at a time ([Steam news](https://store.steampowered.com/feeds/news/app/2135150/)).
- **The home as a faction branch.** Raising a land's level raises its admin points and resident cap, and also its
  danger. Each resident over the cap cuts efficiency by 20%. Taxes are owed upward each month, and taxes from residents
  are collected once a policy has run for 30 days. These come from fan wikis:
  [Housing](https://ylvapedia.wiki/wiki/Elin:Housing), [Residents](https://ylvapedia.wiki/wiki/Elin:Residents) and [code
  analysis](https://ylvapedia.wiki/wiki/Elin:Code_Analysis/Housing).

noa says a feedback management system and a Nightly build beside Stable made more than 200 updates in 2025 workable.
Factory automation waits until after full release, because early access cannot "drag on forever"
([AUTOMATON](https://automaton-media.com/en/wp-json/wp/v2/posts/55686), [AUTOMATON
JP](https://automaton-media.com/articles/interviewsjp/roguelike-rpg-elin-20260108-401356/)). The November 2026 State of
the Game says residents crafting over time is "already there, but balancing it is the challenge" ([Steam
news](https://store.steampowered.com/feeds/news/app/2135150/)).

Where it meets Ageforge: Elin is the opposite model to whole-world simulation.

### King of Dragon Pass (and Six Ages)
A Sharp (David Dunham, Robin D. Laws and team). 1999, iOS 2011, Six Ages 2018 and 2023. The team's latest game is
Thousand Hells: The Underworld Heists ([blog, November
2026](https://kingofdragonpass.blogspot.com/2026/11/one-of-hundred-best.html)).

A clan leader makes two decisions in each of five seasons, answers illustrated scenes, and is advised by a seven-member
clan ring ([Wikipedia](https://en.wikipedia.org/wiki/King_of_Dragon_Pass)). There are 544 distinct interactive events,
462 news scenes and 84 heroquests. On Dunham's quick working assumption of about 5 random scenes a year over 53 years,
any given scene has over a 61% chance of being missed in one game. He kept branching low so that scenes stay independent
([How Many Scenes?](https://kingofdragonpass.blogspot.com/2012/09/how-many-scenes.html)). A scene script has a condition
and casts roles, preferably from the ring. The script `scene_228LetsPretend` requires a pro-dragonewt ring member and
casts them as `p`. Responses carry their own conditions, so who sits on the ring changes both the answers on offer and
the advice. The example script includes a saga line. Dunham says casting named leaders makes scenes richer because
players already care about them ([KoDP on the
web](https://kingofdragonpass.blogspot.com/2021/08/kodp-on-web-50-years-of-text-games.html)).

Where it meets Ageforge: this is the classic model of a ruler asked a few times a year inside a running simulation.
Ageforge has council seats in its data (`COUNCIL_SEATS`), but its councillors do not speak, and a played ruler sees the
same controls every year.

### Fallen London and quality-based narrative
Failbetter Games. Running since 2009 (as Echo Bazaar) and live. The next serial, Songs of Innocence, will be free, with
details due in the new year ([2026
recap](https://www.failbettergames.com/news/fallen-london-2026-recap-and-roadmap-for-early-2027)).

"Every object in EB is a quality": stats, items and progress are all integers, and storylets carry requirements and
effects over them. A progress quality (for example Investigating >= 5) gives a chain a beginning, middle and end without
a graph. Finishing an arc grants a quality that its storylets require to be absent, which makes the arc once-only.
Failbetter found the simple chain too limited for moral and social stories ([narrative structures part
two](https://www.failbettergames.com/echo-bazaar-narrative-structures-part-two)). Opportunity cards are weighted by
frequency class, from Rare (10 copies) to Standard (100), according to a community member's analysis
([forum](https://community.failbettergames.com/t/fallen-london-nuts-bolts-frequency/16874), [fan
guide](https://www.cs.helsinki.fi/u/vajo/fallenlondon/Chapter2a.html)). Menaces such as Scandal act as a soft failure
track: a "red menace wheel" punishes without blocking progress ([Emily
Short](https://emshort.blog/2020/01/21/pacing-storylet-structures/)). Short notes that StoryNexus "requires the author
to track story progression very much by hand" ([Beyond
branching](https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/)).

Where it meets Ageforge: core/src/requests.rs is already close to parametrised storylets, with 29 kinds raised from
world needs. What is missing is a layer that offers a seat situational choices each year.

### Storylets as a design space
Max Kreminski and Noah Wardrip-Fruin (ICIDS 2018), and Emily Short's essays from 2016 to 2020. Kreminski's group
published storylet systems built on language models in 2025: Drama Llama and Dramamancer
([paper](https://mkremins.github.io/publications/Storylets_SketchingAMap.pdf),
[publications](https://mkremins.github.io/publications/), [Drama Llama](https://arxiv.org/abs/2501.09099)).

A storylet is content plus preconditions plus effects ([Short
2019](https://emshort.blog/2019/11/29/storylets-you-want-them/)). Preconditions can be queries that cast characters into
named parameters, so the binding chosen changes both text and effects (Starfreighter). A storylet can be never
repeatable, repeatable unless guarded, or flagged one way or the other by its author. Selection can be by player choice,
uniform or weighted random, salience, pathfinding or a drama manager, and these "may be combined in arbitrary ways"
([paper](https://mkremins.github.io/publications/Storylets_SketchingAMap.pdf)). Under salience selection the most
specific match wins and generic storylets serve as fallbacks, so "you're never committed to having uniform coverage".
The risk is an ending that fires on an unplanned match ([Beyond
branching](https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/)).
Pacing comes from wheels, costs, push-your-luck storylets and tightly constrained aftermath storylets
([pacing](https://emshort.blog/2020/01/21/pacing-storylet-structures/)).

Where it meets Ageforge: this is the data model to lay over its event stream.

### Reigns
Nerial (François Alliot), published by Devolver Digital. Reigns: The Witcher came out on 25 Feb 2026
([Wikipedia](https://en.wikipedia.org/wiki/Reigns_(video_game))). In October 2026 Nerial let all its staff go and
entered hibernation
([WorthPlaying](https://worthplaying.com/article/2026/10/2/news/151137-reigns-and-the-crush-house-developer-nerial-lets-go-of-all-employees-goes-into-hybernation/)).

Each card is a petition answered with a swipe that moves four meters: church, people, army and treasury. A reign ends
when any meter empties or fills, so every stat is a balance rather than a score. The next monarch starts at once, and
some effects carry across reigns ([Wikipedia](https://en.wikipedia.org/wiki/Reigns_(video_game))). A card that is highly
relevant to the current state can be dealt into the deck several times ([Kreminski and
Wardrip-Fruin](https://mkremins.github.io/publications/Storylets_SketchingAMap.pdf)). The description of Alliot's GDC
2017 talk says the rules were reached by "constant iteration" and "never dictated the writing" ([GDC
Vault](https://www.gdcvault.com/play/1024278/The-Casual-(but-Regal)-Swipe)).

Where it meets Ageforge: two-sided bounded meters would make the extreme tyranny scores of child rulers visible at a
glance. `ruler_view` shows raw numbers.

### I Was a Teenage Exocolonist
Northway Games (Sarah Northway), with writer and artist Lindsay Ishihiro, published by Finji. Released 2022. Steam
Workshop support for story mods came in build 6602, August 2026 ([Northway Games](https://northwaygames.com/)).

A life from age 10 to 20 on a colony planet. The player picks one activity a month, and events fire from about 800
triggered events and 1,800 barks. When two sequential threads collide, "I try to pick the highest priority one and delay
the others" ([Game
Developer](https://www.gamedeveloper.com/programming/deep-dive-the-narrative-octopus-of-i-was-a-teenage-exocolonist)).
In Exoscript, stories play once by default. Commented examples show repeat cooldowns such as `~if repeat_years = 2`.
`~if` hides a choice and `~ifd` shows it disabled. Variables prefixed `hog_` "stick around between multiple games on one
computer"
([example.exo](https://raw.githubusercontent.com/sarahnorthway/Exoscript/main/Assets/StreamingAssets/Stories/example.exo)).
On later playthroughs, "new choices appear in events you've previously encountered". Northway says the approach "only
worked because both of us were able to hold the entirety of the narrative in our heads". In 2022 they had been unable to
localise the game because of its size, nearly 600K words ([Game
Developer](https://www.gamedeveloper.com/programming/deep-dive-the-narrative-octopus-of-i-was-a-teenage-exocolonist)).

Where it meets Ageforge: once-by-default and cooldowns are what its yearly asking lacks. Memory across games would break
replay unless it were recorded.

### Choice of Games / ChoiceScript, with Alter Ego
Choice of Games (Dan Fabulich, Adam Strong-Morse), from 2009. Alter Ego is by Peter J. Favaro (Activision, 1986),
republished by Choice of Games.

Fairmath bounds percentage stats: x %+ y = x + (100 - x) × y/100, so 90 %+ 20 = 92, and high values are hard to raise.
`*selectable_if` greys out an option, which "gives players a hint" for another play, and `*hide_reuse` and
`*disable_reuse` control repeats
([commands](https://www.choiceofgames.com/make-your-own-games/important-choicescript-commands-and-techniques/)). Opposed
stats share one bar ([stats
screen](https://www.choiceofgames.com/make-your-own-games/customizing-the-choicescript-stats-screen/)). The advanced
docs say to use `*rand` sparingly because randomness makes testing harder
([advanced](https://www.choiceofgames.com/make-your-own-games/choicescript-advanced/)). Alter Ego runs seven life phases
as trees of experiences, built from Favaro's interviews about widely shared experiences
([Wikipedia](https://en.wikipedia.org/wiki/Alter_Ego_(1986_video_game))).

Where it meets Ageforge: the orders screen (game/src/ui/agents_tab.rs) hides wars without a cause instead of greying
them out, although `ruler_view` already carries `why_not`.

### Long Live the Queen
Hanako Games and Spiky Caterpillar, 2012.

Keep a 14-year-old princess alive for 40 weeks. Each week she takes two lessons from seven subjects, and four mood axes
change how fast she learns each topic. Skill checks fall on her, sometimes with no input from the player, and one low
score can mean one of 11 deaths ([Wikipedia](https://en.wikipedia.org/wiki/Long_Live_the_Queen_(video_game))).

Where it meets Ageforge: core/src/court.rs draws a child's education with no say for a played parent. Silent checks
exist in Ageforge; the scheduling of a child's learning does not.

### Taiko Risshiden V DX
Koei Tecmo. Original 2004, DX 19 May 2022; the last updates were in June 2022 ([Koei
Tecmo](https://www.gamecity.ne.jp/taikou5dx/)).

One person in Sengoku Japan, among 960 playable generals ([Koei Tecmo](https://www.gamecity.ne.jp/taikou5dx/)). There
are four main careers, each with a defined way out:

- samurai, who can rebel to become a daimyo;
- merchant, who rises from apprentice to head of a branch house;
- ninja, who must win a duel against a superior to leave;
- pirate, who can take the fortress if their stats exceed the leader's.

Four side careers combine with any of them. A merchant opens trade routes and invests in a town's guild to unlock goods.
Fame and infamy are separate scores, and both decay ([Japanese Wikipedia](https://ja.wikipedia.org/wiki/太閤立志伝V)).
Skipping the training mini-games forgoes technical points ([Wikipedia](https://en.wikipedia.org/wiki/Taiko_Risshiden)).

Where it meets Ageforge: Ageforge has the trades, guild ranks, goods and pirates, but no act lets a seat climb a
merchant or sailor ladder.

### The Sumerian Game
Westchester County BOCES with IBM: Mabel Addis (design and writing), William McKay (programming), Richard L. Wing
(project lead). 1962 to 1967. Wikipedia and the Steam page say the original code is lost. A recreation has been on Steam
since 15 Jul 2024 ([1967 report](https://archive.org/stream/ERIC_ED014227/ERIC_ED014227_djvu.txt),
[Wikipedia](https://en.wikipedia.org/wiki/The_Sumerian_Game), [Steam](https://store.steampowered.com/app/2699250)).

A student rules Lagash as three priest-rulers in turn. Each season a report gives population, land and harvest, and the
student splits grain between food, seed and storage. Population change follows food per head, with the best at 18
bushels, and an adviser rates the ration in five word bands from "far too little" to "far too much". Disasters strike in
about 5/16 of seasons, and stored grain rots at a rate set by how it is stored. Innovations come in a fixed order, and
some are earned, for example by feeding the people well for two seasons running. The 1966 revision cut Luduga I to
thirty plays and condensed the messages "to reduce the repetitious nature of the economic reports" ([1967
report](https://archive.org/stream/ERIC_ED014227/ERIC_ED014227_djvu.txt)).

Where it meets Ageforge: `ruler_view` gives a seat its treasury, army, legitimacy, tyranny and leanings. It does not
give the poverty, debt and distress that the house doctrine reads.

### Hamurabi
Doug Dyment (DEC, 1968). The BASIC version and end appraisal are by David H. Ahl, printed in 1973 and 1978
([Wikipedia](https://en.wikipedia.org/wiki/Hamurabi_(video_game))).

Ten years of "I beg to report". Each year the player buys or sells land, feeds 20 bushels a head, and plants fewer than
10 acres per person. One die variable, rolled afresh for each step, drives yield, rats and immigration in turn, and
plague halves the population roughly one year in five. Starving more than 45% of the people in one year ends the reign
at once ([listing](https://raw.githubusercontent.com/philspil66/hamurabi/master/hammurabi.bas)). Ahl added an appraisal
based on average starvation and acres per head, running from impeachment through "NERO AND IVAN IV" to "A FANTASTIC
PERFORMANCE", after a similar idea in Storer's The Pollution Game
([Wikipedia](https://en.wikipedia.org/wiki/Hamurabi_(video_game))). The BBC Micro conversion was Yellow River Kingdom
(1981).

Where it meets Ageforge: a seat's death record holds the cause, the name and the next holder, and nothing judges the
reign.

### Santa Paravia en Fiumaccio
George Blank (BASIC, SoftSide, December 1978). ANSI C port by Thomas Knox (2000, GPL), and C99 reformat by darkf (2017)
([GitHub](https://github.com/darkf/paravia)).

One to six players rule Italian city-states from 1400, with five classes, taxes, justice and buildings, and climb eight
titles ([Wikipedia](https://en.wikipedia.org/wiki/Santa_Paravia_en_Fiumaccio)). Released grain must be 20% to 80% of the
reserve. A shortfall raises deaths and lowers births, releasing more than 1.3 times demand draws migrants, and harsh
justice (above 2) makes serfs flee ([paravia.c](https://raw.githubusercontent.com/darkf/paravia/master/paravia.c)). Tax
yields fall as the combined burden rises, through a factor y = max(1, 150 - sales - customs - income)/100
([paravia.c](https://raw.githubusercontent.com/darkf/paravia/master/paravia.c)). Moves (1981) said its factors "interact
in complex, irreversible ways" ([Wikipedia](https://en.wikipedia.org/wiki/Santa_Paravia_en_Fiumaccio)).

Read literally, the darkf source's `Random()` uses integer division and returns 0 except when `rand()` equals
`RAND_MAX`. Harvest, rats, serf migration and the ruler's death year (always 1420) would then lose their spread. The
price factor and merchant migration call `rand()` directly and keep theirs
([paravia.c](https://raw.githubusercontent.com/darkf/paravia/master/paravia.c)).

Where it meets Ageforge: Ageforge's taxes scale linearly with the rate (core/src/civics.rs), with no burden factor.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Kenshi | Lo-Fi Games squad sandbox (full release 6 Dec 2018). "The world does not level up along with you", and defeat can mean capture, slavery or conscription. Kenshi 2 is recruiting | Failure short of death for a played person; notable deaths reshape towns | [Lo-Fi Games](https://lofigames.com/), [Wikipedia](https://en.wikipedia.org/wiki/Kenshi_(video_game)) |
| Star Traders: Frontiers | Trese Brothers captain career (2018). Events reach the player as rumours, wars bring embargoes for smugglers, and the game "does not revolve around the player" | Rumour-delivered news; a trade act for exploiting embargoes | [Wikipedia](https://en.wikipedia.org/wiki/Star_Traders:_Frontiers) |
| Space Rangers 1 and 2 | Elemental Games (2002, 2004). Wars are "ongoing non-scripted conflicts"; ships have "individual capabilities, goals and relations" | The player as one peer among many, as Ageforge's heroes and guilds already are | [Space Rangers](https://en.wikipedia.org/wiki/Space_Rangers_(video_game)), [Space Rangers 2](https://en.wikipedia.org/wiki/Space_Rangers_2:_Dominators) |
| Sid Meier's Pirates! (2004) | Age slows duels and presses the pirate into retirement; the player is ranked on a top-ten list | A career clock and a ranking shown to the player; Ageforge's Guild tab ranks heroes only for the watcher | [Wikipedia](https://en.wikipedia.org/wiki/Sid_Meier%27s_Pirates!_(2004_video_game)) |
| Medieval Dynasty | Render Cube (2020 early access, 2021). The player continues as a grown child; reviews criticised the shallow story and repetitive quests | Continuation alone does not give pull | [Wikipedia](https://en.wikipedia.org/wiki/Medieval_Dynasty) |
| The Sims 3 | Story Progression lets a whole neighbourhood live on without control | Ageforge already simulates everyone under one set of rules | [Wikipedia](https://en.wikipedia.org/wiki/The_Sims_3) |
| Kingdom Come: Deliverance II | Warhorse (4 Feb 2025, over 6 million sold by June 2026). Witnessed and deduced crime, graded punishments, talking one's way out. Hardcore mode hides the compass, map location and health bars | Graded punishment; part of the audience wants to know less | [Wikipedia](https://en.wikipedia.org/wiki/Kingdom_Come:_Deliverance_II) |
| Project Sid | Altera.AL preprint (31 Oct 2024): 10 to over 1,000 language-model agents in Minecraft; the authors call the results "preliminary" | Ageforge puts a few agents into a reproducible world | [arXiv](https://arxiv.org/abs/2411.00114) |
| Princess Maker 2 | Gainax (1993; Refine 2004, English 2016; Regeneration 2024). Months split into thirds; a look back over the upbringing before the 74 endings | A life review before the verdict | [Wikipedia](https://en.wikipedia.org/wiki/Princess_Maker_2) |
| Chinese Parents | Moyuwan Games (2018). Study against stress up to the gaokao; "Your child in the next game will benefit from your achievements" | Generational carry-over shaped by choices | [Steam](https://store.steampowered.com/app/736190/Chinese_Parents/) |
| The Life and Suffering of Sir Brante | Sever (2021). Life stages as chapters; commoners get up to three Lesser Deaths, the highest rank only one. Sequel Prince Jerian (Schisma Games, 101XP) released 20 Jul 2026 | Stages change what is offered; RPGFan hit a bug that ruined its ending | [Wikipedia](https://en.wikipedia.org/wiki/The_Life_and_Suffering_of_Sir_Brante), [gamespress](https://www.gamespress.com/The-Life-and-Suffering-of-Prince-Jerian-is-now-available-on-Steam-beco) |
| Real Lives | Educational life simulator built on country statistics, in yearly rounds, with a "Learn More" button | Explaining why something happened to a played person | [Wikipedia](https://en.wikipedia.org/wiki/Real_Lives_(video_game)) |
| BitLife | Candywriter (Stillfront). "Own your life one tap at a time"; 174M+ downloads; Movie Director expansion pack | A one-tap loop holds a very large audience | [BitLife](https://bitlifeapp.com/) |
| Democracy 4 | Positech (early access 6 Oct 2020, full release January 2022). Dilemmas must be answered before the turn ends; policy changes cost political capital | A must-answer class of choice, and a cost to changing leanings | [Wikipedia](https://en.wikipedia.org/wiki/Democracy_4) |
| Yes, Your Grace and Suzerain | Weekly petitioners with delayed consequences; Suzerain ends a term with a results screen | An end-of-reign summary | [Yes, Your Grace](https://en.wikipedia.org/wiki/Yes,_Your_Grace), [Suzerain](https://en.wikipedia.org/wiki/Suzerain_(video_game)) |
| Tale of Immortal | Guigu Studio (1.0 26 May 2023). Disciple, Elder and Sect Leader ranks; leaders compete for Spirit Mines. Patches keep fixing NPC grudge edge cases | Ranks a seat can seek; grudges driven by state break at the edges | [Steam](https://store.steampowered.com/app/1468810/), [Steam news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1468810&count=15&maxlength=600&feeds=steam_community_announcements) |
| Amazing Cultivation Simulator | GSQ Games (2019, 2020). Disciples with social webs; rival sects whose power shifts. On delaying the sequel: "our ambition is bigger than our ability" | Magic orders as rival factions | [Steam](https://store.steampowered.com/app/955900/), [Steam news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=955900&count=15&maxlength=600&feeds=steam_community_announcements) |

## What holds across the family

- **What passes down a line is a design decision, not a default.** Bannerlord moved renown to the clan so that an heir
  inherits standing. Guild 1410 lets the player name heirs and takes a city's cut. Taiwu passes the title down a
  generational line. Reigns carries effects across reigns. Chinese Parents gives the next child the last generation's
  gains. Wildermyth caps how many old heroes return. Every one of them decides what crosses a death. Ageforge passes the
  person and drops the `Hand`.
- **News reaches one person as rumour: limited, local and ageing.** Daggerfall expires rumours, binds them to regions
  and gives one answer per conversation. Star Traders delivers events as rumours. Dwarf Fortress plans tips, rumours and
  overheard talk.
- **A few choices per turn, drawn from a large conditional pool.** King of Dragon Pass, Fallen London, Reigns and
  Exocolonist all draw each turn's few choices from far more content than one game shows. Repeats are controlled
  explicitly: Exoscript plays once by default, Fallen London has exile qualities, ChoiceScript has `*hide_reuse`.
- **A short, rated report before each decision.** The Sumerian Game, Hamurabi and Santa Paravia open every turn with the
  state of the realm. The Sumerian Game's revision cut the report because repetition hurt. Antyweb's complaint about
  Taiwu's numberless effect text shows the opposite failure: words with no scale.
- **A verdict at the end.** Hamurabi's appraisal, Suzerain's results screen, Princess Maker 2's retrospective and
  Pirates!'s top-ten list each close a life or reign with a judgement.
- **Advisers voice the choice.** King of Dragon Pass's clan ring, the Sumerian Game's taped adviser councils and
  Reigns's petitioning advisers all put people between the player and the numbers.
- **Long simulations are slow to test and break at the edges.** Taiwu's test cycle takes a week. Guild 1410's babies
  pressed charges. Tale of Immortal keeps patching grudge logic, and Medieval Ascendant needed guards against price and
  population feedback. Read literally, Paravia's C99 port loses most of its randomness (not run), and a single bug
  ruined RPGFan's ending in Sir Brante.
- **Breaking changes are handled by keeping the old build.** Taiwu keeps the EA Classic Edition, Guild 1410 kept
  pre-0.5.0 saves on a beta branch, and Exocolonist kept an old build on a beta branch for a fan mod its update broke.

## Where Ageforge stands

What it already does that the family does not:

- **Everyone is simulated, played or not.** Playing someone moves no other draw: a played hero's guild "still draws its
  usual dice" (core/src/agency.rs). Watch Dogs: Legion fills in a person only when looked at. Daggerfall's world is a 7-
  and 38-day dice clock. Elin advances only the zone being entered.
- **Every order and every handover goes into the world's record and replays byte for byte.** No game here records a
  career as a replayable log. Choice of Games advises against randomness because it is hard to test, and Ageforge
  answers that with replay and golden hashes.
- **Requests come from real needs.** They are raised from needs in the simulation, cast with real people and places, and
  settled by the world (29 kinds in core/src/requests.rs). Fallen London, Reigns and BitLife draw from authored cards.
- **Conversation has patience and asks back.** It reacts to each line, weighs boasts against what the world knows, and
  runs to at most 8 exchanges (core/src/sitting.rs). Daggerfall's talk is a reaction table with one news answer.
- **A played person has 38 acts at 3 a year,** all under the same rules as anyone else (core/src/acts.rs).
- **Any program speaking JSON lines can hold a seat,** including a language-model agent with a private journal.
  Immersive seats are told their life in words with no numbers. Daggerfall and Bannerlord expose reputation and renown
  as numbers.
- **A seat is asked early when its person's situation changes** (`signature()` in game/src/agents.rs). Fixed-schedule
  raising sims ask on the calendar.
- **Outcomes are checked against history.** They are set beside ranges from pre-modern history, and a test pools twelve
  seeded worlds, weighted by sample, and holds them inside the demographic bands. Upbringing weights cite historical
  sources. Paravia shows how a model can stop varying with no check to notice.
- **The economy is wider.** 29 goods are priced in every town and routed along roads and sea lanes, against Medieval
  Ascendant's five provinces.

What the family does that Ageforge lacks:

- what a seat is told: rumour with distance, delay and expiry (Daggerfall, Star Traders);
- standing with groups (Daggerfall);
- a chosen heir, a fallback beyond children, and a predecessor's knowledge carried over (Guild 1410, Taiwu, Bannerlord);
- situational choices each year, with repeat control and greyed options (King of Dragon Pass, Fallen London, Exoscript,
  ChoiceScript);
- a ruler's yearly report with rated words, and an appraisal or life review at the end (Sumerian Game, Hamurabi,
  Suzerain);
- a say for a played parent in upbringing (Long Live the Queen, Chinese Parents);
- a voice in realm decisions for lords who are not rulers (Bannerlord);
- merchant and sailor careers for a seat (Taiko);
- pull after an ambition is met (Wildermyth hooks; the Vaelith run).

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| A rumour mill. Each chronicle event becomes a rumour at its town, spreads along roads and sea lanes, and expires after a few years. A seat hears only what has reached its town, capped per dispatch, with more for spymasters | Daggerfall (expiry, region filter, one answer per talk), Star Traders, Dwarf Fortress (planned) | game/src/agents.rs `news_for`; game/src/immersion.rs | 5 | M | Game-side only: replay holds. If NPCs act on rumours, bump the rules version; spread must come from state or a separate seeded stream |
| Yearly matters: 2 to 4 situational choices offered by salience, cast from the world, with gated responses written as ordinary orders | King of Dragon Pass, Fallen London, Kreminski and Wardrip-Fruin, Short, Reigns, Democracy 4 | New core module beside requests.rs; `hand_view`; agents_tab.rs; immersion.rs | 5 | L | Draw from a hash of seed, year, person and matter, never the world's dice. Writing load: start from existing systems |
| A yearly ruler ledger: population, births, deaths, the starved and fled, food against need, poverty, debt, distress, income by line, and what each leaning did | Sumerian Game, Hamurabi, Santa Paravia | core/src/agency.rs `ruler_view`; stewardship.rs | 5 | M | Read-only if stored on the realm rather than recomputed. Keep it short (the Sumerian Game's lesson) |
| Name an heir, then fall back through spouse, siblings and house before the seat empties; offer a short list from the dead person's circle | Guild 1410, Taiwu, Watch Dogs: Legion, Bannerlord | game/src/agents.rs `heir_of`, `after_year`; an order in agency.rs | 4 | S | A recorded order keeps replay. If it also moves titles or wealth, it is a rules change |
| Carry the predecessor's `Hand` to the heir: known leads, hooks, journal, remembered prices, and a first-dispatch passage on what was left. Stat inheritance stays a world rule (the existing `teach` act) | Bannerlord, Wildermyth (hook resolutions always carry, history for promoted heroes), Medieval Dynasty, Taiwu, Medieval Ascendant (tiered legacies) | agency.rs `take` and `release`; game/src/agents.rs | 4 | S | Save-format step. Played worlds only |
| Repeat control: a per-person seen-set with cooldowns, once-only by default, and an exile flag to close an arc | Exoscript, Fallen London, ChoiceScript | `Hand`; requests.rs; sitting.rs asks | 4 | S | Save-format step. Rules bump for played worlds only |
| Council voices: one or two advice lines per choice from the sitting councillors | King of Dragon Pass | `ruler_view` (`COUNCIL_SEATS`); agents_tab.rs; immersion.rs | 4 | M | Read-only. Advice must read the same inputs as the house mind |
| A consequence ledger and a review at death or the end of a reign: choices, outcomes, how the realm moved, and the nearest past rulers | Hamurabi, Suzerain, Princess Maker 2, Yes Your Grace, King of Dragon Pass | `Hand.log`; game/src/books.rs; the death message | 4 | M | Causes only from recorded links. New per-reign counters change the save format |
| Rated word bands with a named target (granaries, poverty, debt, army) for immersive rulers | Sumerian Game | game/src/immersion.rs (its wealth bands are the pattern) | 4 | S | Band edges must match the rules' own thresholds |
| Upbringing orders: a played parent weights a child's education and fostering, at a cost in the child's stress when it goes against their nature | Long Live the Queen (mood changes learning speed), Chinese Parents, Princess Maker 2, Exocolonist | agency.rs orders; core/src/court.rs | 4 | M | Rules bump. Played houses may drift outside the calibration bands; flag it, do not forbid it |
| A voice for played lords and councillors: back or oppose a pending realm decision; the ruler overrules at a cost that grows with the support | Bannerlord | core/src/acts.rs; minds.rs; dynasty.rs | 4 | L | If NPC lords also vote, every world changes: rules bump, hashes, crown bands |
| A next pull after an ambition is met: two or three aims drawn from world state; origin, anecdote and motivation lines that seed hooks at the start of a played life | Wildermyth; the Vaelith run | agency.rs ambition order; requests.rs; immersion.rs | 4 | M | Played persons only. Any change to NPC ambitions is a rules bump |
| Merchant and sailor seats: apprentice, venture a lot along a route, invest, sign on with a crew, with defined exits | Taiko Risshiden V, Guild 1410 | acts.rs; guilds.rs; trade.rs; sea.rs | 4 | L | Lots must clear through the same town prices. NPC merchants need the same acts. Rules bump |
| Show unavailable choices greyed with their reason (wars without a cause, ambition years left) | ChoiceScript `*selectable_if`, Exoscript `~ifd` | agents_tab.rs `open_orders`; `why_not` already in `ruler_view` | 3 | S | Display only |
| Standing with groups (realms, houses, guilds, colleges, faiths), spread at half strength to allies and against enemies | Daggerfall, Dwarf Fortress (planned) | `Hand`; acts.rs; sitting.rs patience | 3 | M | Check core/src/opinion.rs first so there is not a second reputation model. Save-format step |
| Escheat: an extinct line's titles revert to the overlord or council; alliances end on war. Test it against one house holding 41 of 49 thrones | Guild 1410 (0.5.2), Medieval Ascendant | core/src/dynasty.rs; titles.rs | 3 | M | Rules bump. A hypothesis about the cause; measure with the calibration report |
| Omens, some false, and remembered prices for immersive seats | Medieval Ascendant | game/src/immersion.rs; core/src/criers.rs | 3 | S | Omen draws from a stream keyed on the seat; remembered prices are display only |
| Ranks a seat can seek in a college or guild, and heads contending for scarce sources | Tale of Immortal, Amazing Cultivation Simulator | heroes.rs; tables.rs `GUILD_KINDS`; callings.rs | 3 | L | Rules bump. Must not fight the guild networks' learnt values |
| Bring a legend into a new world: tiered by renown, versioned, and spread thinly | Wildermyth, Taiwu (Imprinted Characters) | god-mode creation; `arrive_year` staging in agents.rs | 3 | M | Write the import into the receiving world's record as a full act. Fix the stray spells in `create_character` first |
| Spread checks: flag near-zero variance in ages at death, harvests, plague onset and reign lengths | Santa Paravia (most draws would collapse in the C99 port, read literally) | game/src/books.rs calibration; the demographic test | 3 | S | Report only. Reuse the "too few to judge" rule |
| Paced asking: ask on salience or a life-stage change, aiming at about 40 to 60 asks a life | Reigns, Sir Brante, Exocolonist, King of Dragon Pass (about 5 scenes a year was Dunham's working assumption, beside ten seasonal decisions) | `signature()` and the due check in game/src/agents.rs | 3 | S | Orders are recorded, so replay holds |
| Tax yield that falls as the combined burden rises | Santa Paravia | core/src/civics.rs | 3 | M | Rules bump. The doctrine networks were selected under the old curve |
| Recognition: a speaker recognises a famous visitor or marks a stranger | Dwarf Fortress (planned), Daggerfall greeting tiers | core/src/sitting.rs | 2 | S | Computed from state, so it changes played worlds only |
| Fill ranks by weighting which children take which trade | Taiwu (newborn tiers; marriages blocked when an organisation lacks enough adults) | core/src/lives.rs `chosen_trade`; guilds.rs; crafts.rs | 2 | M | Rules bump. Check against calibration |
| A modest boost to innovation for realms kept out of distress for N years | Sumerian Game | core/src/civics.rs | 2 | S | Rules bump. Apply it per realm so it does not feed the runaway house |

## Not confirmed

- **Planetary Life.** No checked entry exists for it in this family, so nothing about it is stated.
- **Crusader Kings III, Roads to Power (landless adventurers).** The dev diaries, wiki and press pages all failed to
  load. It is known only from a search summary.
- **Dwarf Fortress.** Adventure-mode mechanics as shipped (rumours, retiring adventurers) could not be checked, because
  the wiki returned HTTP 429. The Siege Update (November 2025), and Kitfox Games as publisher of the Steam and itch.io
  edition, are known from a search listing only.
- **Kenshi.** The world-state trigger rules are unconfirmed beyond Wikipedia's one line.
- **Kingdom Come: Deliverance NPC schedules, Space Rangers 2 NPC rangers and ranking, Starsector, UnReal World
  mechanics, The Guild series, Sims 4 story progression and Growing Up** were not reached.
- **Bannerlord.** The clan tier thresholds appear only in fan-site summaries.
- **Wayward Realms.** Its site names Ted Peterson and Julian LeFay at Once Lost Games and a Kickstarter for an Early
  Access build. No dates are given, and no Daggerfall lineage is stated.
- **Watch Dogs: Legion.** The GDC 2021 Census talk was not opened.
- **Wildermyth.** The ageing rules page returned 404.
- **Release years.** Those for Daggerfall, Watch Dogs: Legion, Wildermyth and The Sims 3 are left unstated.
- **Smaller gaps in the life sims.** BitLife's yearly "age up" structure is unconfirmed. So are Reigns's card weights,
  King of Dragon Pass's magic and general advice generation, Fallen London's menace thresholds and its deck numbers
  (which come from a community member and a fan guide), and whether Wounds and Nightmares are menaces on the cited
  pages. Also unconfirmed: Democracy 4's effect delays, Drama Llama's data model, Chinese Parents's turn structure,
  Princess Maker 2's ending mapping, Yes, Your Grace's resources, and Real Lives's current site, which did not resolve
  (its Wikipedia gameplay section is unsourced).
- **Taiwu.** The successor rules, what carries over (a successor is said to inherit knowledge, wealth and enemies, but
  no page opened confirms it), the console ports and the NPC count are unconfirmed.
- **Taiko.** Whether NPCs live, marry and die on their own, and whether the player continues as an heir, is unconfirmed.
- **Tale of Immortal.** NPC family simulation and the 1.8 million sales figure are unconfirmed.
- **Amazing Cultivation Simulator.** The sect-war rules and a date for the sequel are unconfirmed.
- **Guild 1410.** Birth odds, rules for several successors, AI rival dynasties and the announcement date are
  unconfirmed.
- **Medieval Ascendant.** It publishes no numbers for genetics, dowry, succession laws or omens, and the January 2027
  window may move.
- **Santa Paravia.** Blank's BASIC and Knox's 2000 port were not opened, so it is unknown whether they share the
  `Random()` bug, and the code was not run. That the repository is archived is from a search summary only.
- **The Sumerian Game.** Wikipedia credits Andrea Contato with an August 2024 recreation, while Steam credits HareSoft
  with 15 July 2024. The 1967 report gives the opening harvest as 13,000 in its figure and 5,000 in its prose.
- **Hamurabi.** The listing was not compared with the atariarchives scans.
- **Elin.** Whether NPC adventurers roam and rank is unconfirmed. The tax formulas come from a deprecated fan code
  analysis. The cap values for catch-up were not shown. A claim that fame raises rewards and monster strength was
  removed for lack of a source, and so was a claim that the game is set before Elona (fan page only).
- **Corrected and left out.** An earlier reading that Daggerfall Unity never expires rumours was wrong: they expire, and
  the rumour idea rests on that. An idea to show a seat a Paravia-style score for its next title was left out, because
  Paravia never shows that score. No entry was dropped as wrong.

## Sources

- [Daggerfall Unity repository](https://github.com/Interkarma/daggerfall-unity)
- [Daggerfall Unity,
  PersistentFactionData.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/Player/PersistentFactionData.cs)
- [Daggerfall Unity,
  PlayerEntity.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/Entities/PlayerEntity.cs)
- [Daggerfall Unity,
  TalkManager.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/Game/TalkManager.cs)
- [Daggerfall Unity,
  FactionFile.cs](https://raw.githubusercontent.com/Interkarma/daggerfall-unity/master/Assets/Scripts/API/FactionFile.cs)
- [Bannerlord renown blog, GameBanshee](http://www.gamebanshee.com/kccy3)
- [Bannerlord kingdom decisions blog, GameBanshee](http://www.gamebanshee.com/3whda)
- [Mount & Blade II: Bannerlord, Wikipedia](https://en.wikipedia.org/wiki/Mount_%26_Blade_II:_Bannerlord)
- [Wildermyth wiki, Legacy](https://wildermyth.com/wiki/Legacy)
- [Wildermyth wiki, History](https://wildermyth.com/wiki/History)
- [Watch Dogs: Legion missions, PCGamesN](https://www.pcgamesn.com/watch-dogs-legion/missions)
- [Hocking on Watch Dogs: Legion, Game
  Developer](https://gamedeveloper.com/design/why-clint-hocking-wanted-every-npc-in-i-watch-dogs-legion-i-to-be-playable)
- [Dwarf Fortress development page, Bay 12](http://www.bay12games.com/dwarves/dev.html)
- [Dwarf Fortress adventure mode release,
  gamespress](https://gamespress.com/DWARF-FORTRESS-ADVENTURE-MODE-NOW-AVAILABLE)
- [Lo-Fi Games](https://lofigames.com/)
- [Kenshi, Wikipedia](https://en.wikipedia.org/wiki/Kenshi_(video_game))
- [Star Traders: Frontiers, Wikipedia](https://en.wikipedia.org/wiki/Star_Traders:_Frontiers)
- [Space Rangers, Wikipedia](https://en.wikipedia.org/wiki/Space_Rangers_(video_game))
- [Space Rangers 2, Wikipedia](https://en.wikipedia.org/wiki/Space_Rangers_2:_Dominators)
- [Sid Meier's Pirates! (2004), Wikipedia](https://en.wikipedia.org/wiki/Sid_Meier%27s_Pirates!_(2004_video_game))
- [Medieval Dynasty, Wikipedia](https://en.wikipedia.org/wiki/Medieval_Dynasty)
- [The Sims 3, Wikipedia](https://en.wikipedia.org/wiki/The_Sims_3)
- [Kingdom Come: Deliverance II, Wikipedia](https://en.wikipedia.org/wiki/Kingdom_Come:_Deliverance_II)
- [Project Sid, arXiv 2411.00114](https://arxiv.org/abs/2411.00114)
- [Failbetter, narrative structures part two](https://www.failbettergames.com/echo-bazaar-narrative-structures-part-two)
- [Fallen London 2026 recap](https://www.failbettergames.com/news/fallen-london-2026-recap-and-roadmap-for-early-2027)
- [Fallen London frequency analysis, community
  forum](https://community.failbettergames.com/t/fallen-london-nuts-bolts-frequency/16874)
- [Fallen London fan guide](https://www.cs.helsinki.fi/u/vajo/fallenlondon/Chapter2a.html)
- [Emily Short, pacing storylet structures](https://emshort.blog/2020/01/21/pacing-storylet-structures/)
- [Emily Short, beyond
  branching](https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/)
- [Emily Short, storylets: you want them](https://emshort.blog/2019/11/29/storylets-you-want-them/)
- [Kreminski and Wardrip-Fruin, Sketching a Map of the Storylets Design
  Space](https://mkremins.github.io/publications/Storylets_SketchingAMap.pdf)
- [Kreminski, publications](https://mkremins.github.io/publications/)
- [Drama Llama, arXiv 2501.09099](https://arxiv.org/abs/2501.09099)
- [King of Dragon Pass, Wikipedia](https://en.wikipedia.org/wiki/King_of_Dragon_Pass)
- [Dunham, How Many Scenes?](https://kingofdragonpass.blogspot.com/2012/09/how-many-scenes.html)
- [Dunham, KoDP on the web](https://kingofdragonpass.blogspot.com/2021/08/kodp-on-web-50-years-of-text-games.html)
- [A Sharp blog, November 2026](https://kingofdragonpass.blogspot.com/2026/11/one-of-hundred-best.html)
- [Reigns, Wikipedia](https://en.wikipedia.org/wiki/Reigns_(video_game))
- [Nerial hibernation,
  WorthPlaying](https://worthplaying.com/article/2026/10/2/news/151137-reigns-and-the-crush-house-developer-nerial-lets-go-of-all-employees-goes-into-hybernation/)
- [Alliot, GDC 2017 talk](https://www.gdcvault.com/play/1024278/The-Casual-(but-Regal)-Swipe)
- [Exocolonist deep dive, Game
  Developer](https://www.gamedeveloper.com/programming/deep-dive-the-narrative-octopus-of-i-was-a-teenage-exocolonist)
- [Exoscript
  example.exo](https://raw.githubusercontent.com/sarahnorthway/Exoscript/main/Assets/StreamingAssets/Stories/example.exo)
- [Northway Games](https://northwaygames.com/)
- [ChoiceScript commands and
  techniques](https://www.choiceofgames.com/make-your-own-games/important-choicescript-commands-and-techniques/)
- [ChoiceScript advanced](https://www.choiceofgames.com/make-your-own-games/choicescript-advanced/)
- [ChoiceScript stats
  screen](https://www.choiceofgames.com/make-your-own-games/customizing-the-choicescript-stats-screen/)
- [Alter Ego (1986), Wikipedia](https://en.wikipedia.org/wiki/Alter_Ego_(1986_video_game))
- [Long Live the Queen, Wikipedia](https://en.wikipedia.org/wiki/Long_Live_the_Queen_(video_game))
- [Princess Maker 2, Wikipedia](https://en.wikipedia.org/wiki/Princess_Maker_2)
- [Chinese Parents, Steam](https://store.steampowered.com/app/736190/Chinese_Parents/)
- [Sir Brante, Wikipedia](https://en.wikipedia.org/wiki/The_Life_and_Suffering_of_Sir_Brante)
- [Prince Jerian release,
  gamespress](https://www.gamespress.com/The-Life-and-Suffering-of-Prince-Jerian-is-now-available-on-Steam-beco)
- [Real Lives, Wikipedia](https://en.wikipedia.org/wiki/Real_Lives_(video_game))
- [BitLife](https://bitlifeapp.com/)
- [Democracy 4, Wikipedia](https://en.wikipedia.org/wiki/Democracy_4)
- [Yes, Your Grace, Wikipedia](https://en.wikipedia.org/wiki/Yes,_Your_Grace)
- [Suzerain, Wikipedia](https://en.wikipedia.org/wiki/Suzerain_(video_game))
- [The Scroll of Taiwu, Steam](https://store.steampowered.com/app/838350/)
- [The Scroll of Taiwu, Wikipedia](https://en.wikipedia.org/wiki/The_Scroll_of_Taiwu)
- [Taiwu Steam news,
  patches](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=838350&count=20&maxlength=1500&feeds=steam_community_announcements)
- [Taiwu Steam news, 1.0
  period](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=838350&count=6&maxlength=3000&enddate=1781800000&feeds=steam_community_announcements)
- [Taiwu review,
  antyweb](https://antyweb.pl/recenzja-the-scroll-of-taiwu-beyond-the-dome-chinski-fenomen-ktory-nie-bierze-jencow)
- [Guild 1410, Steam](https://store.steampowered.com/app/2977260/)
- [Guild 1410 dev diary, THQ
  Nordic](https://thqnordic.com/news/love-legacy-and-lineage-the-latest-the-guild-europa-1410-dev-diary-explores-dynasty-life)
- [Guild 1410 Steam news, dynasty
  diary](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=3&maxlength=0&enddate=1773400000&feeds=steam_community_announcements)
- [Guild 1410 Steam news,
  patches](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=20&maxlength=1500&feeds=steam_community_announcements)
- [Guild 1410 Steam news,
  rename](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2977260&count=1&maxlength=0&enddate=1787400000&feeds=steam_community_announcements)
- [Medieval Ascendant, Steam](https://store.steampowered.com/app/4860010/)
- [Medieval Ascendant Prologue, Steam](https://store.steampowered.com/app/4895130/)
- [Medieval Ascendant Steam news,
  updates](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=15&maxlength=2000&feeds=steam_community_announcements)
- [Medieval Ascendant Steam news,
  v0.7](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=1&maxlength=0&feeds=steam_community_announcements)
- [Medieval Ascendant Steam news,
  0.3.0](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=4860010&count=1&maxlength=0&enddate=1785990000&feeds=steam_community_announcements)
- [Taiko Risshiden V DX, Koei Tecmo](https://www.gamecity.ne.jp/taikou5dx/)
- [Taiko Risshiden V, Japanese Wikipedia](https://ja.wikipedia.org/wiki/太閤立志伝V)
- [Taiko Risshiden, Wikipedia](https://en.wikipedia.org/wiki/Taiko_Risshiden)
- [Tale of Immortal, Steam](https://store.steampowered.com/app/1468810/)
- [Tale of Immortal Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1468810&count=15&maxlength=600&feeds=steam_community_announcements)
- [Amazing Cultivation Simulator, Steam](https://store.steampowered.com/app/955900/)
- [Amazing Cultivation Simulator Steam
  news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=955900&count=15&maxlength=600&feeds=steam_community_announcements)
- [The Sumerian Game, 1967 report (ERIC ED014227)](https://archive.org/stream/ERIC_ED014227/ERIC_ED014227_djvu.txt)
- [The Sumerian Game, Wikipedia](https://en.wikipedia.org/wiki/The_Sumerian_Game)
- [The Sumerian Game recreation, Steam](https://store.steampowered.com/app/2699250)
- [Hamurabi, Wikipedia](https://en.wikipedia.org/wiki/Hamurabi_(video_game))
- [Hamurabi BASIC listing](https://raw.githubusercontent.com/philspil66/hamurabi/master/hammurabi.bas)
- [Santa Paravia en Fiumaccio, Wikipedia](https://en.wikipedia.org/wiki/Santa_Paravia_en_Fiumaccio)
- [Santa Paravia C99 repository](https://github.com/darkf/paravia)
- [Santa Paravia, paravia.c](https://raw.githubusercontent.com/darkf/paravia/master/paravia.c)
- [Elin, Steam](https://store.steampowered.com/app/2135150/Elin/)
- [Elin Steam news feed](https://store.steampowered.com/feeds/news/app/2135150/)
- [Elin decompiled Zone.cs](https://elin-modding-resources.github.io/Elin-Decompiled/Zone_8cs_source.html)
- [Elin decompiled VirtualDate](https://elin-modding-resources.github.io/Elin-Decompiled/classVirtualDate.html)
- [Elin Housing, Ylvapedia](https://ylvapedia.wiki/wiki/Elin:Housing)
- [Elin Residents, Ylvapedia](https://ylvapedia.wiki/wiki/Elin:Residents)
- [Elin housing code analysis, Ylvapedia](https://ylvapedia.wiki/wiki/Elin:Code_Analysis/Housing)
- [Elin interview, AUTOMATON](https://automaton-media.com/en/wp-json/wp/v2/posts/55686)
- [Elin interview, AUTOMATON JP](https://automaton-media.com/articles/interviewsjp/roguelike-rpg-elin-20260108-401356/)
