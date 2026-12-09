# Dynasty, grand strategy and character simulators

This family covers games and tabletop systems in which named people, houses and realms are the moving parts: heirs
succeed, marriages join bloodlines, vassals turn disloyal, and realms grow, overreach and break. Most are commercial
games played by one person steering one house or nation. A few are tabletop rules, one is a small browser simulator that
the player only watches, and one is an academic model. Ageforge shares the family's subject almost entirely: traits and
opinion, houses with claims and regencies, partition, factions, plots, eras and bloodlines. It differs in two ways. It
is built to be watched and replayed exactly, with a calibration report against history. Its rulers' policy comes from an
inherited network that is selected over generations, not from scripted AI.

## The projects

### Crusader Kings III

Paradox Development Studio, 2020 to now, live. Update 1.19 'Scribe' shipped with the Chapter V pass on 20 April 2026
([patched.gg](https://patched.gg/games/crusader-kings-iii/119-scribe-update-available-now)). Update 1.20.0 'Crozier'
followed with By God Alone on 30 September 2026
([patchbot](https://patchbot.io/games/crusader-kings-iii/articles/1612-now-available-by-god-alone-1200-crozier-update)).

This is the closest commercial model of people, houses and realms. Every ruler and courtier is a character with traits,
opinion and schemes. Seven parts of it matter here.

**Schemes (2024).** [Dev Diary #157](https://devtrackers.gg/crusader-kings/p/69618989-dev-diary-157-schemes-stories)
replaced yearly-chance schemes with phased ones:
- A scheme opens at a low success chance set mostly by the target, 'sometimes below 0%'. Each phase adds success, mostly
  from the schemer's intrigue, up to a ceiling ('potential') whose base is 30%.
- Each phase gives an advantage point. Points recruit typed agents into about five slots, paid with gold, hooks, the
  treasury, one's 'good word', land or scheme progress.
- After a grace period of about six months the scheme can be discovered. Every notice that reaches the target is a
  breach, and reaching the maximum ends the scheme.
- Repeatable blockers such as bodyguards are summed up to a 75% cap.

The diary calls the old system 'very… binary' and set out to 'significantly widen the gap in the middle'. It replaced
the exact percentage with 'Odds' that give a general idea of the chance. It also kept sway and seduction simple, because
adding agents to every scheme 'proved very unfit for purpose during play-testing'. Scheme tweaks continued in 1.20
([patchbot](https://patchbot.io/games/crusader-kings-iii/articles/1612-now-available-by-god-alone-1200-crozier-update)).

**House Unity (2023).** [Dev Diary
#137](https://devtrackers.gg/crusader-kings/p/48cf563f-dev-diary-137-machinations-of-a-clan) gives each clan house one
number from 0 to 200, in five bands from Antagonistic to Harmonious. Acts against kin (revoking titles, imprisonment)
lower it. Alliances and wards raise it. Each effect is 'fairly small' but they stack.

Unity sets the partition share. At Antagonistic 'all eligible children inherit equal shares'. At Harmonious 'the primary
heir inherits the majority of the titles (at least two thirds)', with easier access to 'a superior version of High
Partition'. High Unity makes casus belli dearer and removes the Invasion casus belli. Low Unity gives 'a great deal of
military might'. That a united house therefore expands more slowly is an inference, not the diary's claim. Before the
rework clans were 'very similar to Feudal'. The fix made the house the unit of play and moved some vassal-contract
aspects into it.

**Population and speed (2025).** All Under Heaven and update 1.18 'Crane' grew the map 30 to 40% in land and living
characters ([Dev Diary #187](https://devtrackers.gg/crusader-kings/p/0fbce8e3-dev-diary-187-performance-optimization)).
The expansion was released on 28 October 2025
([Paradox](https://www.paradoxinteractive.com/media/press-releases/press-release/establish-a-new-hegemony-in-all-under-heaven)).
The diary describes how speed was held:
- **Staggered updates.** Most systems update once a month, and each day only '1/30th of all people, all construction,
  all epidemics etc' are updated.
- **Fixed order.** A parallel pre-update reads frozen state, and a sequential step then applies the changes. The diary
  says a deterministic order of observable changes is needed for multiplayer, and to understand and predict outcomes.
- **No culling.** The team cut the sources of 'boring, useless, random or invisible' characters, which 'can count in the
  tens of thousands' after a couple of hundred years, and reused interesting existing characters instead.
- **Smaller pools and caches.** Lowborn candidates were limited to where they live. Succession scoring was parallelised
  and ran three times faster, but it remained the third-most-expensive system. An opinion cache was removed because it
  had become costly.

The result was comparable to the live game: slightly slower early, on par or slightly faster in the mid to late game,
over test runs of 150 to 250 years from 1066.

**The director's review (2024).** [Dev Diary
#147](https://devtrackers.gg/crusader-kings/p/818beeed-dev-diary-147-some-words-from-the-game-director) says 'CK3 is not
a particularly hard game when you've mastered it', and 'the lack of mid-to-late game AI challengers makes this
difficulty peter out quickly'.
- **Conquerors.** The director rejected 'traditional Hard difficulties'. Instead, Conqueror AI rulers now appear
  dynamically and carry a trait of boons, which the diary itself calls an AI handicap that a game rule can switch off.
- **Choose a New Destiny.** At death the player may switch to one of three dynasty members chosen by an interest score.
- **Release.** Conquerors and Choose a New Destiny shipped in 1.13.0 'Basileus' with Roads to Power in September 2024
  ([notes](https://devtrackers.gg/crusader-kings/p/f7bd8ba3-roads-to-power-free-1-13-0-basileus-update-available-now)).
- **Plague.** Larger counties had defended better against plague, the opposite of history, so resistance moved to the
  barony.

**Regency, office and 2026.**
- **Regency.** A 1.18.1 fix concerns a faction war that installs a ruling regent and had imprisoned the 'ceremonial
  liege'. So the regent governs as a separate actor while the child keeps the title ([devtrackers
  index](https://devtrackers.gg/crusader-kings)). Update 1.20.0 changed the regent succession score and barred
  foreigners from becoming diarch
  ([patchbot](https://patchbot.io/games/crusader-kings-iii/articles/1612-now-available-by-god-alone-1200-crozier-update)).
- **Administrative government.** Under Roads to Power, 'a web of Governors jockeys for position'. Families build
  influence, keep a Family Estate as a power base, and can spend influence on a preferred heir
  ([Paradox](https://www.paradoxinteractive.com/games/crusader-kings-iii/add-ons/crusader-kings-iii-roads-to-power)).
- **Update 1.19.** It shipped a nine-page Ledger of world data. Its Squires replaced manual successor assignment for
  knights with an automatic successor chosen by Squire aptitude
  ([patched.gg](https://patched.gg/games/crusader-kings-iii/119-scribe-update-available-now)). The director called 2026
  'a year of depth'
  ([GameWatcher](https://www.gamewatcher.com/crusader-kings-3-chapter-5-promises-a-year-of-depth-at-least-one-donkey-2026-chapter-4-retired-january)).

**All Under Heaven's China.** A dynastic cycle runs through stable eras to an Unstable era and then a Chaotic one. In
the Chaotic era the Hegemony is suspended and realms splinter, competing to found a new dynasty. The lead designer calls
it 'a work in progress'. Japanese houses hold relations moved by marriages and murders, and form Blocs whose members
'will join the factions and wars of their leader' ([Dev Diary
#172](https://devtrackers.gg/crusader-kings/p/1c5e4d84-dev-diary-172-the-full-medieval-world)).

**A historian's reading.** Devereaux
([ACOUP](https://acoup.blog/2022/09/23/collections-teaching-paradox-crusader-kings-iii-part-iia-rascally-vassals/))
calls CK3 'one of the few games that leans into the complexity of actual political systems'. He describes how it works:
- **Contracts.** Each vassal's contract is 'unique to them (though inherited by their heirs)'.
- **Opinion.** Opinion drives factions rather than obligations, so 'keeping vassals out of factions thus becomes
  crucial'.
- **Revolt.** Vassals send a fraction of their strength in peace but field all of it in revolt.

He names two simplifications: one liege per vassal, and an innovation sequence that 'tends to drive over time towards
centralization'. He treats inheritance and marriage, backed by force, as a major route alongside conquest: 'there are
bound to be several heiresses or brother-to-brother successions in each generation'.

**Where it meets Ageforge.**
- **Plots.** Ageforge rolls each court's plot once a year as a single odds figure calibrated to Eisner's regicide rate
  (`core/src/dynasty.rs` plots, `PLOT_ODDS`). It has no plot that persists or can be discovered.
- **Partition.** Partition is a fixed chance for tribal and clan realms. Acts against kin are remembered per person
  (`opinion.rs` remember_kin) but never add up to a house state.
- **Regency.** `dynasty.rs` regency() names a regent. `governance.rs` grow_tyranny charges acts to the realm's ruler,
  and during a regency that is the child. Read from the code, this is the likely cause of child rulers with extreme
  tyranny.
- **Speed.** Ageforge already computes opinion on demand with no cache, and keeps succession pools small. It makes up
  consorts rather than drawing first on unmarried nobles.

### Old World

Mohawk Games (designer Soren Johnson), published by Hooded Horse. Released 2021, on Steam 18 May 2022
([Steam](https://store.steampowered.com/app/597180/Old_World/)). Seven DLCs by March 2026
([Wikipedia](https://en.wikipedia.org/wiki/Old_World_(video_game))). A fan reference was synced to the game's build on 2
December 2026 ([owreference](https://alcaras.github.io/owreference/)).

It is a 4X game with mortal leaders, heirs and noble families.
- **Orders.** Actions are paid in Orders, and legitimacy grants more of them each year. Ruling capacity follows the
  ruler's standing, not the realm's size ([Mohawk](https://mohawkgames.com/2020/04/14/old-world-first-post/)).
- **Families.** Four noble families are given cities. Those with too many 'will begin to think they deserve the throne',
  and those with too few 'will grow envious' ([Mohawk](https://mohawkgames.com/2020/04/14/old-world-first-post/)).
- **Opinion.** Opinion 'only ever flows in one direction' (characters to families, religions and nations). This rule
  came after an infinite-loop crash. Because families felt abstract, the family head's opinion is added straight into
  the family's ([Designer Notes #8](https://www.designer-notes.com/?p=1722)).
- **Archetype powers.** Leader archetype powers 'disappear when the leader dies', and a new leader brings 'a new set of
  relationships, memories, and opinions' ([Designer Notes #7](https://designer-notes.com/?p=1714)).
- **Cognomens.** These come from weighted deed scores. The Warrior gets +200 per unit killed and -200 per unit lost,
  with a minimum of 1,000. The Settler gets +1,000 per city, minimum 2,000. The leader holds the qualifying title with
  the highest legitimacy, from the Bloody (-100) up to the Great (+100)
  ([owreference](https://alcaras.github.io/owreference/cognomens)).

Johnson kept powers leader-bound because 'give the player a giant hammer too early, and the rest of the game is a nail'
([Designer Notes #7](https://designer-notes.com/?p=1714)). IGN noted 'intimidating complexity'
([Wikipedia](https://en.wikipedia.org/wiki/Old_World_(video_game))).

Ageforge's epithets (`dynasty.rs` end_reign) are cosmetic, and every new ruler starts at legitimacy 50. A house holding
many of a realm's towns gains no ambition for the throne. A seat's handful of yearly choices is already an order budget.

### Mount & Blade II: Bannerlord

TaleWorlds Entertainment. Early access 30 March 2020, 1.0 on 25 October 2022
([Steam](https://store.steampowered.com/app/261550/)). The War Sails expansion came in late November 2025. Update 1.4
was in beta from 9 April 2026 and live by 21 May, and BL v1.5.7 went live on PC on 11 November 2026 ([Steam
news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=261550&count=30&maxlength=300)).

**Kingdom votes.** Clans vote with influence on laws, war, peace and annexations ([dev blog via
GameBanshee](https://www.gamebanshee.com/news/123138-mount-blade-ii-bannerlord-developer-blog-kingdom-decisions.html)).
Each clan weighs:
- its interest in the outcome;
- the chance the proposal succeeds;
- its remaining influence;
- its relationship with the sponsor.

The ruler can overrule by spending influence 'equivalent to the difference between the majority and minority vote'. A
voter gains relationship with the sponsor it backed and loses it with the other sponsors.

**The early-access patch e1.5.7.** It added child education in six stages at ages 2, 5, 8, 11, 14 and 16, and a skills
tooltip on the heir-selection popup. It also made 'relations between lords' affect their choice of targets
([guided.news](https://guided.news/spiele/mount-blade-2-update-e1-5-7-patchnotes/)).

**Update 1.4.** It shifts alliances 'away from a default everyone opts into, and towards something that responds to
actual threats', so that 'prolonged inactive wars should occur less often'
([PCGamesN](https://www.pcgamesn.com/mount-blade-ii-bannerlord/beta-war-sails-raids)).

Ageforge's elective law takes the single highest claim_score with no votes and no record of who backed whom. Its
education comes from upbringing tables (`court.rs`), not staged menus.

### Europa Universalis IV

Paradox Development Studio, later Paradox Tinto. Released 13 August 2013
([Steam](https://store.steampowered.com/app/236850/Europa_Universalis_IV/)). It is the reference design for external
brakes on growth ([fan guide](https://www.fandomspot.com/eu4-handling-aggressive-expansion-coalitions/)).

**Aggressive expansion.** Conquest, vassalising, enforcing a personal union, war without a casus belli, breaking a truce
and demanding an heir all generate aggressive expansion (AE). AE is a per-observer opinion penalty:
- **Weighting.** It is weighted by kinship with the loser, for example +50% for the same religion. It counts 2/3 for
  your allies and 10% for your subjects.
- **Decay.** It decays by 2 a year.

**Coalitions.** A coalition forms when at least four nations meet every condition: no truce with you, not your ally,
'rivalry or outraged attitude towards you', and AE of -50 or worse towards you. Its members cannot be peaced out
separately.

Devereaux shows conquest was cheaper than development: incorporating land costs about 10 points against about 40 for
developing a province. He calls EU4 'one of the best interstate anarchy simulators'. He also says the AI 'doesn't engage
in as much effective balancing as historical states did'
([ACOUP](https://acoup.blog/2021/05/07/collections-teaching-paradox-europa-universalis-iv-part-ii-red-queens/)).

Nothing in Ageforge's core makes neighbours combine against a growing realm or house. A second crown that comes to a
ruler is absorbed at once (`titles.rs` unite_crowns).

### Imperator: Rome

Paradox Development Studio, 2019 to 2021. Development was paused in spring 2021 after update 2.0, a pause Paradox called
temporary
([GamingOnLinux](https://www.gamingonlinux.com/2021/05/imperator-rome-from-paradox-is-put-on-hold-to-focus-on-other-projects)).
The rules below are from Devereaux's analysis
([ACOUP](https://acoup.blog/2024/08/31/collections-teaching-paradox-imperator-part-iiib/)).
- **Loyalty.** A character below 33 loyalty is disloyal.
- **Civil war threshold.** A civil war fires on 'the percentage of a country's power base that is disloyal'. The
  threshold is 25% by default, then 22%, 20% and 17% for regional, major and great powers. Each point of tyranny lowers
  it by 0.12%.
- **Countdown.** Crossing the threshold starts a 40-month timer. When the war fires, the disloyal character's friends
  and family join 'even if they themselves are loyal'.
- **Families and revolts.** Major families number 3, 4 or 5 by realm size. The capital region cannot revolt.

Devereaux ran aggressive expansion 'substantially above 60' and 'recovered just fine'. He partly accepts that size
strains stability but rejects monarchy as the endpoint. He notes 'there is no mechanic for the discontent of citizen
pops in the capital region to bubble up to press for political change'.

Ageforge's factions form by each duke's boldness, gated to moments of weakness with a 20-year cooldown (`war.rs`
weakness). It has no realm-wide trigger based on the share of power that is disloyal.

### Victoria 3

Paradox Development Studio, 2022 to now. Update 1.12 shipped with Iberian Twilight, and 1.13 is planned as a naval
update ([PCGamesN](https://www.pcgamesn.com/victoria-3/main-quest-naval-update)).

**Pops and political strength.** Pops are cohorts of one profession. Their political strength is 'derived primarily from
their size and wealth, modified by the country's laws', and is spread across the interest groups they support
([DD57](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-57-the-journey-so-far)).

**Movements.** A movement has support and radicalism. Blocked long enough, there is 'an increasing chance that its
revolutionary fervor burns out and the movement disbands'. A revolt takes states in proportion to the movement's
strength, where its supporters live. The rebel state has the 'same technology as you but with some differences in laws'
([DD41](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-41-revolutions)). Worked example: 25% of
political strength against you in an eight-state country takes two states
([DD57](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-57-the-journey-so-far)). These are the 2022
rules ([DD41](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-41-revolutions)); movements were
reworked in 1.8 and the current details are unconfirmed.

**Trade.** Trade routes priced at market midpoints with per-route bureaucracy cost
([DD54](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-54-trade-revisions)) belong to the 2022
system. Dev Diary #143, 'Trade Rework: The World Market' (26 March 2025), replaced it for update 1.9 ([news
index](https://www.paradoxinteractive.com/games/victoria-3/news)).

The team stopped updating its 2025 roadmap because work turned into 'side quests', and hotfix 1.12.2 still had to fix
the AI's handling of goods shortages ([PCGamesN](https://www.pcgamesn.com/victoria-3/main-quest-naval-update)).

Ageforge prices 29 goods in every town, which is finer than Victoria 3's markets. It has no interest groups with clout,
and its risings come from town mood.

### Europa Universalis V

Paradox Tinto. Released 4 November 2025 ([Steam](https://store.steampowered.com/app/3450310/Europa_Universalis_V/)).
Update 1.1 'Rossbach' went live on 5 March 2026
([PCGamesN](https://www.pcgamesn.com/europa-universalis-5/update-1-1-rossbach-patch-notes)).
- **Pops.** Pops of class, culture and faith live 'in almost every location' of about 30,000. The Black Death can be
  disabled, or its date and place randomised ([PCGamesN](https://www.pcgamesn.com/europa-universalis-5/dev-diary-pops)).
- **Control.** Control falls with distance from the capital, so 'you can absolutely have hinterlands in which state
  power barely exist'
  ([ACOUP](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/)).
- **Estates.** Estate privileges lock in the 'values' sliders. Breaking one costs stability that scales with the
  estate's power, so 'a country might become trapped in a stable but stagnant situation'
  ([ACOUP](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/)).
- **Complacency.** Rossbach added complacency, 'the slow decline of an empire when faced with no tangible threats'. It
  rises while you have no threatening rivals and falls quickly in conflict. The same update made AI aggression a game
  rule ([PCGamesN](https://www.pcgamesn.com/europa-universalis-5/update-1-1-rossbach-patch-notes)).

Devereaux found that the trade automation ignored downstream production, and says some systems 'clearly need balancing
and refinement' ([ACOUP](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/)).

Ageforge's overstretch acts only past a count-based cap (`war.rs` hold_cap, limits_year). It has nothing like
complacency.

### Birthright

Rich Baker and Colin McComb for TSR, a 1995 AD&D setting. It won the Origins Award (given in 1996) for Best Roleplaying
Supplement of 1995. The line was cancelled after Wizards of the Coast bought TSR, which later recognised the fan 3.5e
project as the setting's official fan site ([Wikipedia](https://en.wikipedia.org/wiki/Birthright_(campaign_setting))).

The rules below are from the d20 fan conversion.
- **Blood strength** ([BRCS ch. 2](https://forum.birthright.net/uploads/short-url/jPnKiuEHwYu4R61bMI5vuX90ZW3.doc)).
  Strength is rolled on a d100: minor, major or great. A child's strength is generally the weaker-blooded parent's.
- **Investiture.** Investiture hands a whole bloodline to a chosen heir.
- **Usurpation.** A violent death releases regency points (RP) equal to 5 times the victim's score. People, animals and
  occasionally objects nearby may absorb part of it, and the slayer up to twice their own score. This raises the
  absorber's bloodline score but does not transfer the bloodline.
- **Regency cap.** The RP a ruler can absorb is capped by bloodline score, and the chapters disagree on the size.
  Chapter 2 sets the score per season with a reserve of 2 times; chapter 5 sets 2 times per turn with a store of 5
  times. The excess is lost ([ch. 5](https://forum.birthright.net/uploads/short-url/xOZ20e1sFwgncxbNNiD5U6HBNXo.doc)).
  Holdings themselves are not capped.
- **Loyalty.** Each season a d20 check sets each province's loyalty. Handling a major event gives +5, failing an event
  -2, martial law -10 and an unjustified war -5 ([ch.
  5](https://forum.birthright.net/uploads/short-url/xOZ20e1sFwgncxbNNiD5U6HBNXo.doc)).

Maliszewski found the domain system 'compelling' but said it 'required a lot of bookkeeping'
([Grognardia](https://www.goodreads.com/author_blog_posts/25410094-retrospective-birthright-campaign-setting)). Stoddard
said it 'works a hell of a lot better with electronic aids' and that the line 'was not a commercial success'
([Tribality](https://www.tribality.com/?p=16195)).

Ageforge's limits are per realm (`war.rs` limits_year), so a house on many thrones pays nothing extra for the total.

### Fire Emblem: Genealogy of the Holy War

Intelligent Systems and Nintendo, director Shouzou Kaga. Super Famicom, Japan, 1996, re-released up to Nintendo Classics
in 2021. Japan only ([Fire Emblem Wiki](https://www.fireemblemwiki.org/wiki/FE4)). The rules are from that fan wiki.

**Holy blood.** Holy blood comes as minor or major, and major doubles minor's growth bonuses. Children inherit their
parents' types at least as minor. The [Holy Blood page](https://www.fireemblemwiki.org/wiki/Holy_Blood) caps this at two
types, and the [Inheritance page](https://www.fireemblemwiki.org/wiki/Inheritance) states no cap. Major blood passes to
the child of the same sex as the major-blooded parent. Two parents with the same minor blood give major blood to both
children. Major blood 'will often only manifest in just one of the children'.

**Stats and gold.** A child's growth is the same-sex parent's growth, plus half the other parent's, plus its own blood
bonuses. Its gold is the parents' sum divided by 10, plus 2,000
([Inheritance](https://www.fireemblemwiki.org/wiki/Inheritance)).

**Substitutes.** If a mother is unmarried or dead, her children are replaced by substitutes who inherit nothing. Each
substitute has a special event, though Hermina's and Jeanne's are mutually exclusive. Couples form at 500 love points
([Love](https://www.fireemblemwiki.org/wiki/Love)).

Later games kept the idea: Fates' Dragon Veins work on 'a similar principle' ([Holy
Blood](https://www.fireemblemwiki.org/wiki/Holy_Blood)).

Ageforge's power genes are binary, with hidden carriers and chances to show of 0.45, 0.3 or 0.12 (`state.rs`). Nothing
caps them. When no heir exists, the seat retires (`game/src/agents.rs` heir_of).

### Romancing SaGa 2

Square, director Akitoshi Kawazu, 1993. The remake, Revenge of the Seven, was developed by Xeen and published by Square
Enix in 2024. It reached Switch 2 on 31 July 2025 and Xbox Series on 25 September 2025
([Wikipedia](https://en.wikipedia.org/wiki/Romancing_Saga_2)).

**Succession.** You play a line of emperors. A succession follows loss of LP, a party wipe or a time skip. LP drops when
HP reaches 0 and with each further hit while down. The remake also allows abdication, though not by two emperors in a
row ([RPG
Site](https://rpgsite.net/news/16112-romancing-saga-2-revenge-seven-details-story-structure-characters-battle-basics-inheritance-system-free-form-scenario-more)).
The game offers four candidates, partly random, and each character can be emperor only once.

**What carries over** ([fan guide](https://romancing-saga-2.blogspot.com/p/gameplay.html)):
- The successor keeps the higher of the two emperors' HP, SP and MP, and the techniques and spells carry over.
- Empire-wide Master Levels, fed by every user of an art (117 TP for level 1, up to 65,535 TP for level 40), set new
  recruits' starting skill.
- The battle count raises enemy strength: the last boss acts 2 + BC/500 times a turn, up to 7.

**Lessons.**
- Siliconera says 'every emperor is generally getting stronger and stronger with each new generation'
  ([Siliconera](https://www.siliconera.com/how-to-pick-a-new-emperor-in-the-inheritance-system-in-romancing-saga-2/)).
- RPGamer's Michael Apps said Inheritance 'undermined the story potential'
  ([Wikipedia](https://en.wikipedia.org/wiki/Romancing_Saga_2)). RPGFan's Ben Love found 'a lack of character-driven
  storytelling', which he put down to the centuries-long structure
  ([RPGFan](https://rpgfan.com/review/romancing-saga-2-revenge-of-the-seven)).
- The remake added a Casual setting because difficulty had been 'a barrier for some potential players'
  ([Wikipedia](https://en.wikipedia.org/wiki/Romancing_Saga_2)). Its harder modes unlock only after completion
  ([Gematsu](https://www.gematsu.com/2024/10/romancing-saga-2-revenge-of-the-seven-details-more-character-classes-supporting-characters-and-post-game-content)).

Ageforge's heir_of picks one heir with no choice offered, and nothing the dead person learned carries over except halved
legacy points, heirlooms and treatises.

### King Arthur Pendragon (sixth edition)

Greg Stafford and Chaosium, 1985 to now. David Larkins is the line editor, later styled Creative Director
([Chaosium](https://www.chaosium.com/blog/tag/the+boy+king)). The sixth-edition core rulebook came out in 2024 ([Gnome
Stew](https://gnomestew.com/pendragon-core-rulebook-6th-edition-review/)) and the Gamemaster's Handbook in 2025
([Chaosium](https://chaosium.com/pendragon-gamemasters-handbook-hardcover)). The Boy King was released on 21 October
2026 after an August plan ([Chaosium](https://www.chaosium.com/blogcoming-in-october-pendragon-the-boy-king/)).

**Traits** ([wiki](https://pendragonwiki.chaosium.com/rules/traits-and-passions.html)). Characters have 13 opposed trait
pairs that always sum to 20. Before acting against a Famous trait (16 or more) the player must roll it, and an Exalted
trait never fails.

**Passions** ([wiki](https://pendragonwiki.chaosium.com/rules/traits-and-passions.html)). Passions sit in four courts
capped at 40. Inspiration gives +10 on a critical and +5 on a success; Adoration gives +10 on a success. A failed
Passion roll can bring Melancholy or Madness.

**Winter Phase** ([wiki](https://pendragonwiki.chaosium.com/rules/the-winter-phase.html)). It is a fixed yearly
sequence:
1. an experience roll for each check earned that year;
2. one training choice (characteristics cannot be trained after 35);
3. the Glory tally;
4. a Prestige reward for every 1,000 Glory.

**Glory and Honour** ([wiki](https://pendragonwiki.chaosium.com/rules/aspirations.html)). Glory never falls. Honour
does: lying costs 1 and murder 10.

**Family and ageing.** A fan summary of unstated edition adds ageing rolls from 35, childbirth and child-survival rolls
([summary](https://www.mk-rpg.org.uk/Pendragon_winter_phase_summary)).

**Lessons.**
- Larkins says the trait pairs 'have hardly changed' ('Why mess with perfection?'). The Passions were reworked so
  players concentrate on a few ([Design Journal
  #4](https://www.chaosium.com/blogpendragon-design-journal-4-refining-traits-and-passions)).
- Gnome Stew calls the trait-roll procedure 'a little bit confusing and unintuitive', and says the Child Survival roll
  'really doesn't sit well' ([review](https://gnomestew.com/pendragon-core-rulebook-6th-edition-review/)).

Ageforge's people hold 4 of 18 axes as binary picks, with no drift. A seat cannot choose a marriage or a training focus.

### Oreshika: Tainted Bloodlines

Alfa System and Sony, designer Shoji Masuda. Original 17 June 1999 (Japan), Vita sequel 2014 to 2015, PlayStation Plus
Classics 16 April 2024 ([Japanese Wikipedia](https://ja.wikipedia.org/wiki/俺の屍を越えてゆけ), [English
Wikipedia](https://en.wikipedia.org/wiki/Oreshika:_Tainted_Bloodlines)).

The clan lives about 18 to 24 months a person and comes of age at 8 months. It continues only through unions with gods,
paid in offering points earned in battle. Stronger gods cost more, and there are 108 of them. Each of 12 parameters
carries a maternal and a paternal genetic line. Only one is expressed, and the hidden one can return in later
generations. If the clan reaches 256 members first, the final boss counts as defeated and the ending is forced
([Japanese Wikipedia](https://ja.wikipedia.org/wiki/俺の屍を越えてゆけ)).

The sequel moved to 3D because fans asked to see family resemblance ([English
Wikipedia](https://en.wikipedia.org/wiki/Oreshika:_Tainted_Bloodlines)). Kotaku credits the generational structure with
what makes the game memorable
([Kotaku](https://kotaku.com/why-oreshika-tainted-bloodlines-is-a-game-made-of-memo-1622088580)).

Ageforge's latent genes match this in spirit. Its god-mode acts are free, and a seat cannot choose a mate.

### Civilization VII

Firaxis and 2K, creative director Ed Beach. Released 10 February 2025. Update 1.4.0 'Test of Time' is dated 18 May 2026
in its body and 19 May in its URL
([notes](https://civilization.2k.com/civ-vii/game-update-notes/2026-may-19-patch-1-4-0/)). Update 1.5.1 came on 10
November 2026, and a fourth Age is planned ([index](https://civilization.2k.com/civ-vii/game-update-notes/)). Steam
reviews are Mixed: 51% of 30,362 all-time, 61% of 465 recent
([Steam](https://store.steampowered.com/app/1295660/Sid_Meiers_Civilization_VII/)).

**Ages and Crises.** History splits into Ages. Each ends in a staged Crisis, 'a series of historically-themed, cascading
events', with forced negative Crisis Policies, and then a shared transition
([glossary](https://civilization.2k.com/civ-vii/glossary/)). Ages exist because more than half of Civilization VI
players never finished a campaign ([Ages diary](https://civilization.2k.com/civ-vii/game-guide/dev-diary/ages/)).

**Settlement Limit.** It is 'a soft cap on how many Settlements a player can possess before incurring a Happiness
penalty' ([glossary](https://civilization.2k.com/civ-vii/glossary/)).

**Update 1.4.0** ([notes](https://civilization.2k.com/civ-vii/game-update-notes/2026-may-19-patch-1-4-0/)):
- Triumphs and cost-free Dedications replaced Legacy Paths.
- Changing civilisation became optional, where 1.3.0 had said switching 'isn't going anywhere'
  ([1.3.0](https://civilization.2k.com/civ-vii/game-update-notes/2025-nov-04-patch-1-3-0/)).
- Conquest penalties reset each Age.
- A Victory needs a lead that shrinks from 6x to 1.25x over the game.

Ageforge has eras per people and random golden and dark ages (`civics.rs`). It has no crisis at an era break and no cap
on what one house holds.

### Six Ages and King of Dragon Pass

A Sharp (David Dunham). King of Dragon Pass 1999, Six Ages 2018. A Sharp's next game, Thousand Hells, was released on 8
September 2026 ([Steam](https://store.steampowered.com/app/3794210/Thousand_Hells/)).

**Advice** ([Advice post](https://blog.sixages.com/?p=714)):
- Advice comes from a council of named advisers. An insight appears only if someone qualifies for it.
- Advice tied to the current event ranks highest. Some duplicates are suppressed, and fallback lines keep every adviser
  speaking.
- Personality colours advice, but advisers 'may be biased, but they aren't stupid'. The post says a recommendation that
  does not match what the adviser says 'might seem like a minor bug' but undercuts the advice.

**Clan magic.** Representing all Seven Families gives +1 magic, and each vacancy costs 1 a year
([manual](https://sixages.com/manual/desktop/Manual-StormAge.html)).

**Kin-aware dialogue.** Lights Going Out added kin-aware dialogue tokens so that advisers read as 'real people'
([Kinship](https://blog.sixages.com/index.php/2022/06/30/kinship/)).

**Myth.** Dunham says King of Dragon Pass fixed its myth surprises, so on a replay 'it's always in the game' ([Game
Developer](https://www.gamedeveloper.com/design/how-i-six-ages-i-builds-a-game-around-the-power-of-myth)).

Ageforge's `explain.rs` gives truthful reasons, but in an impersonal voice.

### Romance of the Three Kingdoms 8 Remake

Koei Tecmo, October 2024.
- **Trust and bonds.** Trust runs over seven levels. A Synergetic bond forms after four Sympathy triggers
  ([manual](https://www.koeitecmoamerica.com/manual/rtk8-remake/en/3500.html)).
- **Antagonism.** Antagonistic rulers 'frequently march against each other'.
- **Sworn enemies.** Killing an officer's parent, child, spouse or sibling makes you their sworn enemy, unless they
  disliked the victim.
- **Rivals.** Rivals form between officers with close ability and close rank.
- **Children.** A child can be played from 16.
- **Parliament.** Only rulers, viceroys and governors act there; others can only propose
  ([manual](https://www.koeitecmoamerica.com/manual/rtk8-remake/en/4100.html)).

Random events grow likelier the more people you interact with
([manual](https://www.koeitecmoamerica.com/manual/rtk8-remake/en/3400.html)). The roster rose from about 600 to 1,000
officers
([Gematsu](https://www.gematsu.com/2023/10/romance-of-the-three-kingdoms-8-remake-details-new-features-enhancements)).

Ageforge records killers (`dynasty.rs` kill_by) and gives orphans vengeance ambitions. It has no ruler-to-ruler
antagonism.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Crusader Kings II: Holy Fury (2018) | Last listed CK2 expansion (13 Nov 2018); CK2 free since 18 Oct 2019 | Shattered World start (no title above duke) and Random World generation; bloodlines pass a founder's prestige to descendants | [Wikipedia](https://en.wikipedia.org/wiki/Crusader_Kings_II:_Holy_Fury), [CK2](https://en.wikipedia.org/wiki/Crusader_Kings_II) |
| ck3-tiger | Rust validator for CK3 mods; latest crate 1.19.0 targets CK3 1.19 | CK3's trait schema separates `inherit_chance` from `both_parent_has_trait_inherit_chance`; ai_* values are accepted as character modifiers | [traits.rs](https://raw.githubusercontent.com/amtep/tiger/main/src/ck3/data/traits.rs), [modifs.rs](https://raw.githubusercontent.com/amtep/tiger/main/src/ck3/tables/modifs.rs), [docs.rs](https://docs.rs/ck3-tiger/latest/src/ck3_tiger/lib.rs.html) |
| Stellaris 4.0 | Space strategy; pops batched 'in groups of 100' for late-game speed | The lead worried that the higher starting Pop count could make early conquest 'too easy of a snowball', and named possible counters; sprawl over administrative capacity (30 at the start, raised by ethics, civics, technology and traditions) is a soft additive tax (2019 guide figures, possibly stale) | [PCGamesN](https://www.pcgamesn.com/stellaris/4-0-population-rework), [GameWatcher](https://www.gamewatcher.com/stellaris-administrative-capacity-guide) |
| Dominions 6 (2024) | God-design strategy: 'If your dominion dies, so do you' | Belief moves province scales (chance 10% x gap + 5% x dominion); every bought bonus costs something at the extreme | [illwiki](https://illwiki.com/dom5/dom6/scales), [Steam](https://store.steampowered.com/app/2511500/) |
| RimWorld: Royalty and Ideology | Colony sim with titles and rituals | Titles demand rising upkeep and an invested heir; the fan wiki's tested approximation of ritual odds (exact formula unknown) grades outcomes by quality | [Rituals](https://rimworldwiki.com/wiki/Rituals), [Titles](https://rimworldwiki.com/wiki/Titles) |
| Total War: Three Kingdoms | Campaign of named characters | Declaring war on a faction a general sympathises with may make him defect | [PC Gamer](https://pcgamer.com/learn-how-personal-relationships-affect-the-tides-of-conflict-in-total-war-three-kingdoms) |
| Total War: Pharaoh | Bronze Age Collapse campaign | Setup offers random starting positions, resource settings and adjustable natural disasters | [Steam](https://store.steampowered.com/app/1937780/Total_War_PHARAOH/) |
| Field of Glory: Kingdoms | Medieval grand strategy (AGEOD, Slitherine) | One Authority value replaces Empires' Culture and Decadence; unjust wars spend it; loyalty is hidden until revealed; disloyal characters stage coups | [Authority](https://www6.slitherine.com/news/field-of-glory-kingdoms-the-concept-of-authority-in-kingdoms), [Dynasties](https://www6.slitherine.com/news/field-of-glory-kingdoms-dynasties-and-characters) |
| Knights of Honor II | Real-time medieval strategy | Rapid expansion, war exhaustion and a king's death lower stability; rebels left alone spread across borders | [AltChar guide](https://www.altchar.com/guides/knights-of-honor-2-sovereign-tips-how-to-increase-stability-aoyGh0C7xgV4) |
| Turchin et al. (2013) and asabiya | Agent-based models of empire | Model explained 65% of variance, 16% without spreading military technology; cohesion grows on frontiers and decays inside | [Turchin](https://peterturchin.com/publications/war-space-and-the-evolution-of-old-world-complex-societies/), [CoMSES](https://www.comses.net/codebases/15a2fc42-90bd-42c4-b21b-dfba428cdb16/) |
| Norland | Early-access kingdom sim | A fallen ruler is 'dropped to a politician'; patch 54 beta cut political demands after player feedback | [Summer update](https://simulationdaily.com/news/norland-big-summer-update/), [Patch 54](https://simulationdaily.com/news/norland-patch-54-beta/) |
| Nobunaga's Ambition: Awakening | Sengoku strategy with autonomous officers | Retainers were 'too smart' and expanded alone, so they were tuned down for the player's sake | [Siliconera](https://www.siliconera.com/interview-how-nobunagas-ambition-awakening-builds-on-the-past-entries/) |
| The Guild 3 | Medieval dynasty life sim | Higher office holders elect lower ones; three judges average a sentence; a family's reach through offices is capped 'up to a certain point' | [Worthplaying](https://worthplaying.com/article/2016/8/25/news/100489-the-guild-3-explains-political-offices-court-trials/) |
| Great Houses of Calderia | House-led strategy, Mixed (59%) | Family members as an assignable workforce with traits that drift | [Steam](https://store.steampowered.com/app/1812910/) |
| Wildermyth | Procedural tactics RPG | Legacy tiers (costing 1 to 5 Legacy Points) carry heroes' history into later campaigns | [Wiki](https://wildermyth.com/wiki/Legacy) |
| Terra Invicta | Grand strategy, 1.0 on 5 Jan 2026 | Seven ideological factions acting through councillors; little dynastic overlap | [CogConnected](https://cogconnected.com/2026/01/terra-invicta-finally-launches-out-of-early-access/) |
| Noble | Indie family-tree sim, demo April 2026 | Rank-specific income and written event summaries; confirms the genre trend | [80.lv](https://80.lv/articles/grow-your-dynasty-from-barons-to-kings-in-this-medieval-family-tree-simulator) |
| Dynasty Chronicles | Watch-only browser dynasty sim on itch.io | Eight founder origins; exports a character CSV, a family tree as SVG or PNG, and Markdown house histories; one player report shows the same country and commander on both sides of a war | [itch.io](https://jpmd.itch.io/dynasty-chronicles), [topic](https://itch.io/t/6777909/interesting-game-concept) |

## What holds across the family

**Every long game fights the late-game snowball, and the makers admit the brakes are soft.**
- CK3's director says difficulty 'peter[s] out quickly'
  ([DD147](https://devtrackers.gg/crusader-kings/p/818beeed-dev-diary-147-some-words-from-the-game-director)).
- Devereaux says EU4's AI under-balances
  ([ACOUP](https://acoup.blog/2021/05/07/collections-teaching-paradox-europa-universalis-iv-part-ii-red-queens/)) and
  that he ran Imperator's aggressive expansion 'substantially above 60' and 'recovered just fine'
  ([ACOUP](https://acoup.blog/2024/08/31/collections-teaching-paradox-imperator-part-iiib/)).
- Romancing SaGa 2's emperors grow 'stronger and stronger'
  ([Siliconera](https://www.siliconera.com/how-to-pick-a-new-emperor-in-the-inheritance-system-in-romancing-saga-2/)).

The answers fall into three kinds:
- **External:** EU4 coalitions, Bannerlord's threat-driven alliances.
- **Internal:** House Unity's war cost, Imperator's disloyal share, EU5 complacency.
- **Structural:** Civ VII's Settlement Limit and shrinking Victory lead, Romancing SaGa 2's battle-count scaling, The
  Guild 3's cap on one family's offices.

**Inheritance concentrates power unless a rule damps it.** FE4 makes major blood sex-linked. Birthright gives the child
the weaker parent's strength. CK3's schema treats a both-parent chance separately
([ck3-tiger](https://raw.githubusercontent.com/amtep/tiger/main/src/ck3/data/traits.rs)). Oreshika keeps a hidden line
that can return.

**Revolt follows power, not head count.** Victoria 3 sizes uprisings by political strength
([DD57](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-57-the-journey-so-far)), and Imperator by the
share of power base that is disloyal. Devereaux's CK3 vassals field full strength only in revolt.

**Scale is handled by generating less and grouping more.** CK3 1.18 cut the sources of filler characters. Stellaris 4.0
batched pops into groups of 100.

**Makers move towards legibility and away from micromanagement.**
- CK3 replaced exact percentages with Odds and kept basic schemes simple.
- Victoria 3 automated routes and then rebuilt trade around a World Market.
- Civ VII made the change of civilisation optional.
- Romancing SaGa 2 added Casual.
- Norland cut AI demands, and Nobunaga's retainers were throttled.
- Bannerlord added an heir tooltip.

**Personal ties drive war and defection.** Total War: Three Kingdoms defections, RTK8 antagonism, CK3 house relations
and Blocs, and Bannerlord's relations biasing targets all show it.

**Era breaks give long games a rhythm.** Civ VII's Crises, CK3's dynastic cycle, EU5's complacency and Turchin's
interior decay all build decline into the structure.

**Handing over between generations needs choice and information.** Examples are CK3's three-candidate Choose a New
Destiny, Romancing SaGa 2's four candidates, RTK8's switch to a child, FE4's substitutes and Bannerlord's tooltip.

## Where Ageforge stands

**Already does what the family does not:**
- **Calibration.** Outcomes are calibrated to history, for example plot odds to Eisner's regicide rate (`PLOT_ODDS`) and
  frays against researched bands. None of the CK3 diaries read, nor any game here, publishes such bands.
- **Exact replay.** A world replays byte for byte and a verify command proves it. CK3 keeps a deterministic order of
  changes for multiplayer and to make outcomes predictable
  ([DD187](https://devtrackers.gg/crusader-kings/p/0fbce8e3-dev-diary-187-performance-optimization)), but does not offer
  byte-for-byte replay of a whole world.
- **Evolving doctrine.** House policy is inherited and mutated under selection. The family uses trait-driven or scripted
  AI, and Old World's families follow fixed class rules.
- **Truthful explanations.** Minds explain themselves from the model that decided (`explain.rs`, `REASONS_MOST` 3). Six
  Ages' advice is hand-scripted.
- **Prices.** There is a price in every town for 29 goods, finer than Victoria 3's markets.
- **Risings.** Rising leaders are real townspeople drawn by grievance, and the commons petition before they rise
  (`populace.rs`, `PETITION_AT`).
- **Opinion.** Opinion has no cache, the direction CK3 moved in during 2025. Friendships are bounded (`MOST_TIES` 5).
- **Bloodlines and marriage.** Hidden bloodline carriers have published chances, and the marriage market has kin degrees
  (`KIN_DEGREES` 4).

**Lacks what the family has:**
- any brake on one house holding thrones across realms (EU4 coalitions, Civ VII's Settlement Limit, Birthright's capped
  regency, The Guild 3's office cap). This is the 41-of-49 problem;
- a regent who acts in their own name, so the child does not carry the regent's tyranny (CK3);
- house cohesion that sets partition and war cost (CK3), and family envy (Old World);
- persistent, discoverable plots (CK3);
- vassal votes with influence on great decisions (Bannerlord), which Ageforge could extend to elective succession;
- a staged crisis at an era break (Civ VII), or complacency in a long peace (EU5);
- seat choices about heirs, marriage and training (Romancing SaGa 2, CK3, Pendragon), and substitutes when the line
  breaks (FE4);
- on main, setup options beyond name, seed and size (CK2, EU5, Pharaoh, Dynasty Chronicles); the world-settings pull
  request ([#102](https://github.com/otmof-ops/ageforge/pull/102), rules 45) adds eighteen;
- data exports such as a character CSV and family-tree image (Dynasty Chronicles).

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Charge a regency's tyranny and temper drip to the regent; stage the child's education by the regent's leanings | [CK3 regency](https://devtrackers.gg/crusader-kings), [Bannerlord e1.5.7](https://guided.news/spiele/mount-blade-2-update-e1-5-7-patchnotes/) | `governance.rs` grow_tyranny, govern_year; `dynasty.rs` regency; `court.rs` | 5 | S | Rules bump, new golden hashes; recheck regicide bands |
| Soft cap on realms or titles held by one house across all crowns; excess raises unrest and breakaway chance; add a calibration line for the largest house's share | [Civ VII](https://civilization.2k.com/civ-vii/glossary/); [Birthright](https://forum.birthright.net/uploads/short-url/jPnKiuEHwYu4R61bMI5vuX90ZW3.doc) as precedent (excess regency is lost; holdings are uncapped there) | `war.rs` limits_year, `titles.rs`, `dynasty.rs`, calibration book | 5 | M | Over-fragmentation; doctrine selection shifts; iterate realms in index order |
| Grievance ledger per observer realm and coalitions against a realm that takes towns | [EU4](https://www.fandomspot.com/eu4-handling-aggressive-expansion-coalitions/), [Imperator](https://acoup.blog/2024/08/31/collections-teaching-paradox-imperator-part-iiib/) | `war.rs` wars_year, pick_target; `state.rs`; books | 5 | M | Standing world wars; needs a historical band; fixed RNG order |
| Personal-union stage before a second crown merges | [EU4](https://www.fandomspot.com/eu4-handling-aggressive-expansion-coalitions/) | `titles.rs` unite_crowns, `war.rs` may_fray | 4 | M | Moves fraying bands; save-format bump |
| Civil war when a share of the realm's strength is disloyal, after a countdown | [Imperator](https://acoup.blog/2024/08/31/collections-teaching-paradox-imperator-part-iiib/), [Victoria 3](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-57-the-journey-so-far) | `titles.rs` factions_year, `war.rs` answer_restless | 4 | M | Could double frays; gate on weakness and the cooldown |
| House cohesion score (0 to 200, five bands) setting partition share, kin plots and war cost | [CK3 DD137](https://devtrackers.gg/crusader-kings/p/48cf563f-dev-diary-137-machinations-of-a-clan) | House in `people.rs`, `titles.rs` partition, `dynasty.rs` succeed and plots | 4 | M | New feedback loop; save and rules bump; pull towards the middle |
| Complacency: years without a dangerous rival lower hold_cap; a hard war resets it | [EU5](https://www.pcgamesn.com/europa-universalis-5/update-1-1-rossbach-patch-notes), [Turchin](https://www.comses.net/codebases/15a2fc42-90bd-42c4-b21b-dfba428cdb16/) | `war.rs` hold_cap, weakness | 4 | S | Must not stack with overstretch into scheduled collapse |
| Vassal votes with influence for elective succession; override priced by the margin. Tying votes to candidates rather than sponsors is an adaptation | [Bannerlord](https://www.gamebanshee.com/news/123138-mount-blade-ii-bannerlord-developer-blog-kingdom-decisions.html), [The Guild 3](https://worthplaying.com/article/2016/8/25/news/100489-the-guild-3-explains-political-offices-court-trials/) | `dynasty.rs` succeed (elective branch), opinion | 4 | M | Rules bump; iterate lords in fixed order |
| Council members voice the mind's reasons, gated by skill and coloured by traits, never contradicting the computed leaning | [Six Ages](https://blog.sixages.com/?p=714) | `explain.rs`, realm pages, `governance.rs` council | 4 | M | Presentation only; keep the plain explanation one key away |
| Seat chooses its heir from up to four candidates; fall back to heir_of on timeout | [Romancing SaGa 2](https://romancing-saga-2.blogspot.com/p/gameplay.html), [CK3 DD147](https://devtrackers.gg/crusader-kings/p/818beeed-dev-diary-147-some-words-from-the-game-director) | `game/src/agents.rs` after_year, heir_of | 4 | S | Record the choice as an outside act; show timeouts in seat status |
| Yearly household summary for seats plus one 'train' order (Pendragon bars training characteristics after 35, though Prestige rewards are unrestricted) | [Pendragon](https://pendragonwiki.chaosium.com/rules/the-winter-phase.html) | `agency.rs` ORDERS, hand_view; `game/src/agents.rs` | 4 | M | Rules bump for the effect; no new draws when no order is given |
| Marriage as a seat order; a rare union with a god priced in renown, using latent genes | [Oreshika](https://ja.wikipedia.org/wiki/俺の屍を越えてゆけ), [Pendragon](https://www.mk-rpg.org.uk/Pendragon_winter_phase_summary) | `agency.rs`, `dynasty.rs` marriage, `state.rs` latent genes, `godmode.rs` | 4 | M | Deliberate bloodline breeding; cap and price it |
| World settings: Black Death-style plague toggle and random date, war aggression rule, random starts, resource richness, a shattered start with no realm above duchy | [EU5](https://www.pcgamesn.com/europa-universalis-5/dev-diary-pops), [EU5 1.1](https://www.pcgamesn.com/europa-universalis-5/update-1-1-rossbach-patch-notes), [Pharaoh](https://store.steampowered.com/app/1937780/Total_War_PHARAOH/), [Holy Fury](https://en.wikipedia.org/wiki/Crusader_Kings_II:_Holy_Fury) | new-world screen, world record, `titles.rs` rank_names | 4 | S | Defaults must match today's worlds; save bump |
| Plots as persistent schemes with progress, accomplices, discovery and breaches; bodyguard as a capped block | [CK3 DD157](https://devtrackers.gg/crusader-kings/p/69618989-dev-diary-157-schemes-stories) | `dynasty.rs` plots and constants, `snapshot.rs` | 3 | M | Recalibrate to Eisner; save bump; per-court cost |
| Draw spouses from existing unmarried nobles before making one up; narrow the grant_duchies scan; stagger per-person work in fixed slices | [CK3 DD187](https://devtrackers.gg/crusader-kings/p/0fbce8e3-dev-diary-187-performance-optimization) | `dynasty.rs` marriage_market, `titles.rs` grant_duchies | 3 | M | Demography moves; any parallel pass must keep RNG order |
| Envy: a house holding far more of a realm's towns leans claimant; houses holding few lose opinion | [Old World](https://mohawkgames.com/2020/04/14/old-world-first-post/) | `titles.rs` factions_year, lordships | 3 | S | More claimant wars; check the 42% claimant win share |
| Scored epithets that seed an heir's legitimacy, capped, with bad titles costing the heir | [Old World](https://alcaras.github.io/owreference/cognomens) | `dynasty.rs` end_reign, `governance.rs` govern_year | 3 | S | Could feed the snowball; cap the inherited term |
| Ruler antagonism as a war motive; sworn enemies from kin-slaying | [RTK8](https://www.koeitecmoamerica.com/manual/rtk8-remake/en/3500.html) | `opinion.rs`, war target selection, `dynasty.rs` kill_by | 3 | S | More neighbour wars; test both signs |
| Quality-graded coronations, investitures, funerals and weddings, using the fan wiki's tested approximation of outcome odds | [RimWorld](https://rimworldwiki.com/wiki/Rituals) | `court.rs`, `dynasty.rs` crown, succeed | 3 | S | One draw per ceremony at a fixed point; rules bump |
| Minor and major strength for power genes; major from a major parent or two matching minors; at most two bloodlines per child (Holy Blood page only); or the weaker parent's strength | [FE4](https://www.fireemblemwiki.org/wiki/Holy_Blood), [Birthright](https://forum.birthright.net/uploads/short-url/jPnKiuEHwYu4R61bMI5vuX90ZW3.doc) | `state.rs`, `tables.rs` BLOODLINES, `tongues.rs` | 3 | M | Save and rules bump; retune show rates |
| Substitute seat when no heir exists: nearest kin, a house member, or a new person who inherits nothing | [FE4](https://www.fireemblemwiki.org/wiki/Inheritance) | `game/src/agents.rs` heir_of None branch | 3 | S | New person is an outside act; mark substitutes in the books |
| Succession letter to a seated heir: journal, wars, debts, plots, foes; no strength carried | [Romancing SaGa 2](https://www.siliconera.com/how-to-pick-a-new-emperor-in-the-inheritance-system-in-romancing-saga-2/) | `game/src/agents.rs` death message and turn payload | 3 | S | Low; immersive seats see only what the heir would know |
| Matters of the realm a seated ruler handles or neglects, moving loyalty (+5 or +1 handled, -2 failed) | [Birthright ch. 5](https://forum.birthright.net/uploads/short-url/xOZ20e1sFwgncxbNNiD5U6HBNXo.doc) | `game/src/agents.rs` orders; civics or court | 3 | M | Seeded draws in fixed order; cap prompts per year |
| Three-stage crisis at an era or climate turn, with one forced crisis law per stage, chosen by doctrine or seat | [Civ VII](https://civilization.2k.com/civ-vii/glossary/) | `civics.rs`, `climate.rs`, `disease.rs`, `minds.rs` | 3 | M | Aligned crises could wipe out population; a setting with 'off' |
| Estates per realm with clout from size and wealth, feeding factions and risings | [Victoria 3](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-57-the-journey-so-far), [EU5](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/) | `economy.rs`, `populace.rs`, `titles.rs`, `guilds.rs` | 3 | L | Duplicates town mood; broad recalibration |
| Played founder from an origin on the new-world screen, created and seated through god mode | [Dynasty Chronicles](https://jpmd.itch.io/dynasty-chronicles) | settings, `godmode.rs` create, session, UI | 3 | S | Record as an outside act; normal claim rules |
| people.csv and an SVG tree per great house | [Dynasty Chronicles](https://jpmd.itch.io/dynasty-chronicles) | `game/src/books.rs` WRITTEN, `--fresh` cleanup | 3 | S | File size at half a million people; write on request |
| Trait strength 0 to 20 per opposed pair that drifts by checks; only Famous values force behaviour | [Pendragon](https://pendragonwiki.chaosium.com/rules/traits-and-passions.html) | `tables.rs` PERSONALITY, `state.rs`, every trait reader | 3 | L | Broad save and rules change; roll only for those with checks |

## Not confirmed

**Ideas left out because their premise failed checking:**
- Dynastic infamy for inherited thrones: EU4 counts forced unions as aggressive expansion, not inherited ones.
- Damping the snowball on the claim that CK3 uses 'challengers rather than handicaps': Conquerors carry boons that the
  diary calls a handicap.
- Event cooldowns with a 50% validity share: the 50% was hypothetical, and shipping is not shown.
- Splitting dynasty from house: the premise was untraced in the cited sources.
- 'Earned' golden and dark ages: Civ VII awarded these per Legacy Path, and 1.4.0 replaced the paths.
- Blood moved by the sword: Birthright moves regency, not strength, and 'A bloodline cannot be usurped'.

**Claims that could not be checked** (wiki and forum pages blocked, or only search snippets):
- **Crusader Kings III:** cadet-branch rules, dynasty renown and legacies, stress numbers, opinion values and hooks,
  regency details beyond the regent-versus-ceremonial-liege war, the game-rule list and `rule_shattered_world`, AI
  personality values per trait, and the succession laws beyond Confederate and High Partition.
- **Crusader Kings II:** pruning of dead characters and Random World settings.
- **Victoria 3:** the market price formula, infamy tiers, the details of the 1.9 World Market, and the 1.8 movement
  rework.
- **Europa Universalis IV:** overextension and governing-capacity formulas.
- **Europa Universalis V:** control and proximity numbers, and whether 1.1 made the default AI less aggressive. A
  February beta for 1.1 is unshown.
- **Stellaris:** 4.0 pop-group keys and setup options.
- **Total War:** Three Kingdoms satisfaction bands, Pharaoh's Sea Peoples strength settings, and the Dynasties release
  date.
- **Field of Glory:** Kingdoms stability numbers. A claimed reason for dropping decadence was not on the page and has
  been removed.
- **Turchin:** the 2013 model's rates.
- **Old World:** whether past cognomens add decayed legitimacy, and its family and event mechanics beyond what is above.
- **Bannerlord:** 1.3 diplomacy caps and the rule for who leads a clan after its leader dies.
- **Norland:** quotes about needs, and whether its politics turn on lords' or citizens' loyalty.
- **Others:** Great Houses of Calderia's 'four heirs'; Terra Invicta's councillor loyalty and turning rules; RTK8 and
  Nobunaga personality-driven proposals; The Guild 3's continuation on death; Dominions 6 dominion spread.
- **Pendragon:** the official sixth-edition rules for ageing, the estate economy, marriage and children. The figures
  above come from a fan summary that names no edition and marks its marriage procedure as superseded.
- **Oreshika:** the point costs and expression rules.
- **Civilization VII:** crisis timing, stages and slots; whether cities revert at transitions; the fourth Age's date.
  Some 1.1.0 changes appear only in the console notes.
- **Romancing SaGa 2:** 'memories' or formations passing to the heir are not supported. Abdication is a remake feature
  only.
- **Birthright:** the exact 2nd-edition regency cap.
- **RimWorld:** the outcome formulas are a fan-tested approximation. The claim that Biotech and Odyssey added rituals
  had no source and is left out.
- **Dynasty Chronicles:** publish date, engine, licence and internals.

**Dropped entries:** Star Dynasties, for lack of any readable primary page. No entry was dropped as wrong.

## Sources

**Crusader Kings III and II**
- [CK3 1.19 'Scribe' notes (patched.gg)](https://patched.gg/games/crusader-kings-iii/119-scribe-update-available-now)
- [CK3 1.20.0 'Crozier' notes
  (patchbot)](https://patchbot.io/games/crusader-kings-iii/articles/1612-now-available-by-god-alone-1200-crozier-update)
- [CK3 Dev Diary #157, schemes](https://devtrackers.gg/crusader-kings/p/69618989-dev-diary-157-schemes-stories)
- [CK3 Dev Diary #137, clans](https://devtrackers.gg/crusader-kings/p/48cf563f-dev-diary-137-machinations-of-a-clan)
- [CK3 Dev Diary #187,
  performance](https://devtrackers.gg/crusader-kings/p/0fbce8e3-dev-diary-187-performance-optimization)
- [CK3 Dev Diary #147, director's
  review](https://devtrackers.gg/crusader-kings/p/818beeed-dev-diary-147-some-words-from-the-game-director)
- [CK3 1.13.0 'Basileus'
  notes](https://devtrackers.gg/crusader-kings/p/f7bd8ba3-roads-to-power-free-1-13-0-basileus-update-available-now)
- [CK3 devtrackers index](https://devtrackers.gg/crusader-kings)
- [CK3 Dev Diary #172, All Under
  Heaven](https://devtrackers.gg/crusader-kings/p/1c5e4d84-dev-diary-172-the-full-medieval-world)
- [All Under Heaven press
  release](https://www.paradoxinteractive.com/media/press-releases/press-release/establish-a-new-hegemony-in-all-under-heaven)
- [Roads to Power
  page](https://www.paradoxinteractive.com/games/crusader-kings-iii/add-ons/crusader-kings-iii-roads-to-power)
- [GameWatcher on CK3
  2026](https://www.gamewatcher.com/crusader-kings-3-chapter-5-promises-a-year-of-depth-at-least-one-donkey-2026-chapter-4-retired-january)
- [ACOUP, Teaching Paradox
  CK3](https://acoup.blog/2022/09/23/collections-teaching-paradox-crusader-kings-iii-part-iia-rascally-vassals/)
- [Wikipedia, Holy Fury](https://en.wikipedia.org/wiki/Crusader_Kings_II:_Holy_Fury)
- [Wikipedia, CK2](https://en.wikipedia.org/wiki/Crusader_Kings_II)
- [ck3-tiger traits.rs](https://raw.githubusercontent.com/amtep/tiger/main/src/ck3/data/traits.rs)
- [ck3-tiger modifs.rs](https://raw.githubusercontent.com/amtep/tiger/main/src/ck3/tables/modifs.rs)
- [ck3-tiger on docs.rs](https://docs.rs/ck3-tiger/latest/src/ck3_tiger/lib.rs.html)

**Old World**
- [Wikipedia, Old World](https://en.wikipedia.org/wiki/Old_World_(video_game))
- [Steam, Old World](https://store.steampowered.com/app/597180/Old_World/)
- [Mohawk first post](https://mohawkgames.com/2020/04/14/old-world-first-post/)
- [Designer Notes #8](https://www.designer-notes.com/?p=1722)
- [Designer Notes #7](https://designer-notes.com/?p=1714)
- [Old World reference](https://alcaras.github.io/owreference/)
- [Old World cognomens](https://alcaras.github.io/owreference/cognomens)

**Bannerlord**
- [Bannerlord kingdom decisions
  (GameBanshee)](https://www.gamebanshee.com/news/123138-mount-blade-ii-bannerlord-developer-blog-kingdom-decisions.html)
- [Bannerlord e1.5.7 notes](https://guided.news/spiele/mount-blade-2-update-e1-5-7-patchnotes/)
- [Bannerlord 1.4 beta (PCGamesN)](https://www.pcgamesn.com/mount-blade-ii-bannerlord/beta-war-sails-raids)
- [Bannerlord Steam news](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=261550&count=30&maxlength=300)
- [Bannerlord on Steam](https://store.steampowered.com/app/261550/)

**Europa Universalis, Imperator, Victoria and Stellaris**
- [EU4 aggressive expansion guide](https://www.fandomspot.com/eu4-handling-aggressive-expansion-coalitions/)
- [ACOUP, Red
  Queens](https://acoup.blog/2021/05/07/collections-teaching-paradox-europa-universalis-iv-part-ii-red-queens/)
- [EU4 on Steam](https://store.steampowered.com/app/236850/Europa_Universalis_IV/)
- [ACOUP, Imperator IIIb](https://acoup.blog/2024/08/31/collections-teaching-paradox-imperator-part-iiib/)
- [GamingOnLinux on Imperator's
  pause](https://www.gamingonlinux.com/2021/05/imperator-rome-from-paradox-is-put-on-hold-to-focus-on-other-projects)
- [Victoria 3 news index](https://www.paradoxinteractive.com/games/victoria-3/news)
- [Victoria 3 DD57](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-57-the-journey-so-far)
- [Victoria 3 DD41](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-41-revolutions)
- [Victoria 3 DD54](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-54-trade-revisions)
- [PCGamesN on Victoria 3's naval update](https://www.pcgamesn.com/victoria-3/main-quest-naval-update)
- [EU5 on Steam](https://store.steampowered.com/app/3450310/Europa_Universalis_V/)
- [PCGamesN, EU5 pops](https://www.pcgamesn.com/europa-universalis-5/dev-diary-pops)
- [ACOUP, EU5 first
  impressions](https://acoup.blog/2025/10/31/miscellania-europa-universalis-v-confirmed-first-impressions/)
- [PCGamesN, EU5 1.1 Rossbach](https://www.pcgamesn.com/europa-universalis-5/update-1-1-rossbach-patch-notes)
- [PCGamesN, Stellaris 4.0](https://www.pcgamesn.com/stellaris/4-0-population-rework)
- [GameWatcher, Stellaris capacity](https://www.gamewatcher.com/stellaris-administrative-capacity-guide)

**Other strategy games and models**
- [PC Gamer, Three Kingdoms
  relationships](https://pcgamer.com/learn-how-personal-relationships-affect-the-tides-of-conflict-in-total-war-three-kingdoms)
- [Total War: Pharaoh on Steam](https://store.steampowered.com/app/1937780/Total_War_PHARAOH/)
- [Slitherine, Authority](https://www6.slitherine.com/news/field-of-glory-kingdoms-the-concept-of-authority-in-kingdoms)
- [Slitherine, dynasties and
  characters](https://www6.slitherine.com/news/field-of-glory-kingdoms-dynasties-and-characters)
- [AltChar, Knights of Honor II
  stability](https://www.altchar.com/guides/knights-of-honor-2-sovereign-tips-how-to-increase-stability-aoyGh0C7xgV4)
- [Turchin et al.
  2013](https://peterturchin.com/publications/war-space-and-the-evolution-of-old-world-complex-societies/)
- [CoMSES asabiya model](https://www.comses.net/codebases/15a2fc42-90bd-42c4-b21b-dfba428cdb16/)

**Six Ages and Romance of the Three Kingdoms**
- [Six Ages, Advice](https://blog.sixages.com/?p=714)
- [Six Ages manual](https://sixages.com/manual/desktop/Manual-StormAge.html)
- [Six Ages, Kinship](https://blog.sixages.com/index.php/2022/06/30/kinship/)
- [Game Developer on Six
  Ages](https://www.gamedeveloper.com/design/how-i-six-ages-i-builds-a-game-around-the-power-of-myth)
- [Thousand Hells on Steam](https://store.steampowered.com/app/3794210/Thousand_Hells/)
- [RTK8 Remake manual, relationships](https://www.koeitecmoamerica.com/manual/rtk8-remake/en/3500.html)
- [RTK8 Remake manual, parliament](https://www.koeitecmoamerica.com/manual/rtk8-remake/en/4100.html)
- [RTK8 Remake manual, tales and events](https://www.koeitecmoamerica.com/manual/rtk8-remake/en/3400.html)
- [Gematsu, RTK8
  Remake](https://www.gematsu.com/2023/10/romance-of-the-three-kingdoms-8-remake-details-new-features-enhancements)

**Smaller games**
- [Dominions 6 scales](https://illwiki.com/dom5/dom6/scales)
- [Dominions 6 on Steam](https://store.steampowered.com/app/2511500/)
- [RimWorld Rituals](https://rimworldwiki.com/wiki/Rituals)
- [RimWorld Titles](https://rimworldwiki.com/wiki/Titles)
- [Norland summer update](https://simulationdaily.com/news/norland-big-summer-update/)
- [Norland patch 54 beta](https://simulationdaily.com/news/norland-patch-54-beta/)
- [Siliconera, Nobunaga's Ambition:
  Awakening](https://www.siliconera.com/interview-how-nobunagas-ambition-awakening-builds-on-the-past-entries/)
- [Worthplaying, The Guild
  3](https://worthplaying.com/article/2016/8/25/news/100489-the-guild-3-explains-political-offices-court-trials/)
- [Great Houses of Calderia on Steam](https://store.steampowered.com/app/1812910/)
- [Wildermyth Legacy](https://wildermyth.com/wiki/Legacy)
- [CogConnected, Terra Invicta
  1.0](https://cogconnected.com/2026/01/terra-invicta-finally-launches-out-of-early-access/)
- [80.lv, Noble](https://80.lv/articles/grow-your-dynasty-from-barons-to-kings-in-this-medieval-family-tree-simulator)
- [Dynasty Chronicles](https://jpmd.itch.io/dynasty-chronicles)
- [Dynasty Chronicles player report](https://itch.io/t/6777909/interesting-game-concept)

**Pendragon**
- [Pendragon traits and passions](https://pendragonwiki.chaosium.com/rules/traits-and-passions.html)
- [Pendragon Winter Phase](https://pendragonwiki.chaosium.com/rules/the-winter-phase.html)
- [Pendragon aspirations](https://pendragonwiki.chaosium.com/rules/aspirations.html)
- [Pendragon Winter Phase fan summary](https://www.mk-rpg.org.uk/Pendragon_winter_phase_summary)
- [Pendragon Design Journal #4](https://www.chaosium.com/blogpendragon-design-journal-4-refining-traits-and-passions)
- [Gnome Stew, Pendragon review](https://gnomestew.com/pendragon-core-rulebook-6th-edition-review/)
- [Chaosium, The Boy King in October](https://www.chaosium.com/blogcoming-in-october-pendragon-the-boy-king/)
- [Chaosium, Boy King tag](https://www.chaosium.com/blog/tag/the+boy+king)
- [Pendragon Gamemaster's Handbook](https://chaosium.com/pendragon-gamemasters-handbook-hardcover)

**Oreshika and Civilization VII**
- [Japanese Wikipedia, Oreshika](https://ja.wikipedia.org/wiki/俺の屍を越えてゆけ)
- [English Wikipedia, Oreshika](https://en.wikipedia.org/wiki/Oreshika:_Tainted_Bloodlines)
- [Kotaku, Oreshika](https://kotaku.com/why-oreshika-tainted-bloodlines-is-a-game-made-of-memo-1622088580)
- [Civ VII Ages diary](https://civilization.2k.com/civ-vii/game-guide/dev-diary/ages/)
- [Civ VII glossary](https://civilization.2k.com/civ-vii/glossary/)
- [Civ VII 1.4.0 notes](https://civilization.2k.com/civ-vii/game-update-notes/2026-may-19-patch-1-4-0/)
- [Civ VII 1.3.0 notes](https://civilization.2k.com/civ-vii/game-update-notes/2025-nov-04-patch-1-3-0/)
- [Civ VII update notes index](https://civilization.2k.com/civ-vii/game-update-notes/)
- [Civ VII on Steam](https://store.steampowered.com/app/1295660/Sid_Meiers_Civilization_VII/)

**Romancing SaGa 2**
- [Wikipedia, Romancing SaGa 2](https://en.wikipedia.org/wiki/Romancing_Saga_2)
- [RPG Site on the
  remake](https://rpgsite.net/news/16112-romancing-saga-2-revenge-seven-details-story-structure-characters-battle-basics-inheritance-system-free-form-scenario-more)
- [Siliconera, RS2
  inheritance](https://www.siliconera.com/how-to-pick-a-new-emperor-in-the-inheritance-system-in-romancing-saga-2/)
- [RS2 fan mechanics guide](https://romancing-saga-2.blogspot.com/p/gameplay.html)
- [RPGFan, RS2 review](https://rpgfan.com/review/romancing-saga-2-revenge-of-the-seven)
- [Gematsu, RS2
  remake](https://www.gematsu.com/2024/10/romancing-saga-2-revenge-of-the-seven-details-more-character-classes-supporting-characters-and-post-game-content)

**Fire Emblem**
- [Fire Emblem Wiki, FE4](https://www.fireemblemwiki.org/wiki/FE4)
- [Fire Emblem Wiki, Holy Blood](https://www.fireemblemwiki.org/wiki/Holy_Blood)
- [Fire Emblem Wiki, Inheritance](https://www.fireemblemwiki.org/wiki/Inheritance)
- [Fire Emblem Wiki, Love](https://www.fireemblemwiki.org/wiki/Love)

**Birthright**
- [Wikipedia, Birthright](https://en.wikipedia.org/wiki/Birthright_(campaign_setting))
- [BRCS chapter 2](https://forum.birthright.net/uploads/short-url/jPnKiuEHwYu4R61bMI5vuX90ZW3.doc)
- [BRCS chapter 5](https://forum.birthright.net/uploads/short-url/xOZ20e1sFwgncxbNNiD5U6HBNXo.doc)
- [Tribality on Birthright](https://www.tribality.com/?p=16195)
- [Grognardia Birthright
  retrospective](https://www.goodreads.com/author_blog_posts/25410094-retrospective-birthright-campaign-setting)
