# Dialogue and quests at scale: research (2026-12-08)

How the games with the largest and deepest dialogue are built, how systemic and procedural dialogue works, and how
quests can come from simulated people's needs; then what Ageforge built from it (`core/src/talk.rs`,
`core/src/requests.rs`, `core/data/talk/`). Three research passes, summarised in our own words; figures carry their
sources, and estimates are marked.

## 1. What "insane depth" consists of

| Game | Scale | Source |
|---|---|---|
| Baldur's Gate 3 | about 2 million words; about 237 hours of recorded dialogue (a fan's count; the studio did not track it); some 1,900 characters with lines | [GamesRadar](https://www.gamesradar.com/games/baldur-s-gate/baldurs-gate-3-player-does-the-math-finds-larians-rpg-has-236-hours-of-recorded-dialogue-and-the-character-with-the-most-lines-is-exactly-who-youd-expect), [Guinness](https://www.guinnessworldrecords.com/world-records/764696-longest-script-for-a-videogame), [PC Gamer](https://www.pcgamer.com/baldurs-gate-3-tool-discovers-theres-around-1888-characters-with-dialogue-in-the-gamethough-justice-for-karlach-was-actually-the-main-reason-it-was-made) |
| Kingdom Come: Deliverance 2 | about 2.2 million words (secondary report) | [OpenCritic](https://opencritic.com/news/23669/baldurs-gate-3s-writers-mapped-out-every-dialogue-option-with-a-tree-that-looked-like-a-whole-brain-) |
| Fallen London | over 1.5 million words by 2017, grown from about 10,000 at launch | [Engadget](https://www.engadget.com/2017-05-27-fallen-london-gothic-horror-game-interview-writing.html) |
| Pathfinder: Kingmaker | about 1.2 million words | [RPG Codex](https://rpgcodex.net/article.php?id=11361) |
| Divinity: Original Sin 2 | about 1 million words, about 74,000 lines (outlets differ) | [WccfTech](https://wccftech.com/divinity-original-sin-ii-fully-voiced-lines/) |
| Planescape: Torment | 750,000 to 800,000 words (reported; may double-count) | [RPG Codex](https://rpgcodex.net/article.php?id=10604) |
| 80 Days | over 700,000 words, 16,000 choices; most runs see under a tenth of it | [IF50](https://if50.substack.com/p/2014-80-days) |
| The Witcher 3 | about 450,000 words, 950 speaking roles | [WccfTech](https://wccftech.com/witcher-3-script-450000-words-4x-larger-average/amp/) |
| Hades | 305,433 words, 21,020 voiced lines (Hades 2: over 400,000 words, 30,000 lines) | [Nintendo Wire](https://nintendowire.com/news/2020/12/30/hades-has-over-300000-words-of-voiced-dialogue-heres-a-handy-breakdown-of-who-speaks-most-and-least/), [GamesRadar](https://www.gamesradar.com/games/hades/hades-2-has-an-epic-script-of-over-400-000-words-and-30-000-voice-lines-around-50-percent-more-than-the-original-roguelike) |
| Starfield, Star Wars: The Old Republic, Fallout 4 | 250,000+, about 200,000, and 111,000+ voiced lines | [The FPS Review](https://www.thefpsreview.com/2022/10/13/starfield-already-has-250000-lines-of-dialogue-far-more-than-fallout-4-and-skyrim/), [PC Gamer](https://pcgamer.com/star-wars-the-old-republic-scoops-guinness-world-record-for-voice-acting), [PCGamesN](https://www.pcgamesn.com/fallout-4/fallout-4-is-going-to-talk-your-ear-off-with-over-111000-lines-of-spoken-dialogue) |

Words, lines, voiced hours and choices measure different things: a "line" can be a word or a paragraph, and the
largest scripts are mostly never seen by one player.

**Three recipes produce the feeling of depth:**
- **Dense authored combinatorics** (Baldur's Gate 3, Planescape, Pathfinder): many options gated by identity and past
  choices; failure written as content, not a soft reload.
- **Procedural recombination over authored atoms** (Hades, Fallen London, Skyrim's barks): a pool of lines chosen by
  conditions and priorities, with repetition throttled by the system (Hades lets a character open a conversation once a
  run; Bastion's narrator never repeats).
- **Scarcity with delayed consequence** (Disco Elysium, Pentiment): few choices, remembered for years, with internal
  voices that read the scene for the player.

**What goes wrong:**
- visible odds turn failure branches into dead content (Fallout: New Vegas is the usual example; Baldur's Gate 3
  answers it with failure that is content);
- morality meters push players into one lane;
- flat flag arrays sprawl until lines contradict earlier choices (Owlcat moved from flags to a tree);
- unconstrained templates feel mechanical: Skyrim's radiant jobs were gated to fitting roles, and its main story stayed
  hand-written;
- most content goes unseen.

Sources: [CGMagazine on Baldur's Gate 3](https://www.cgmagonline.com/articles/baldurs-gate-3-redefined-crpg-dialogue/),
[Game Developer on Hades](https://gamedeveloper.com/design/how-supergiant-weaves-narrative-rewards-into-i-hades-i-cycle-of-perpetual-death),
[Supergiant on Bastion](https://supergiantgames.com/blog/in-depth-writing-bastion),
[Ben Taber, "Talking Simulators"](https://gamedeveloper.com/design/talking-simulators),
[GamesBeat on Skyrim's Radiant Story](https://gamesbeat.com/bethesdas-nesmith-reflects-on-the-difficult-birth-of-skyrims-radiant-story-system/),
[Digital Trends on Pentiment](https://digitaltrends.com/gaming/pentiment-interview-alec-frey-choice).

## 2. How systemic dialogue is built

- **Response rules** ([Valve](https://developer.valvesoftware.com/wiki/Response_System);
  [Emily Short on Ruskin's GDC 2012 talk](https://emshort.blog/2012/03/16/gdc-2012-talk-on-dynamic-dialogue/)).
  - The game fires a concept with a dictionary of facts; rules are criteria over the facts.
  - The rule matching the most criteria wins, so a specific line beats a generic fallback.
  - Responses can be marked never to repeat.
- **Storylets and quality-based narrative** ([Kreminski and Wardrip-Fruin](https://mkremins.github.io/publications/Storylets_SketchingAMap.pdf);
  [Emily Short, "Beyond Branching"](https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/)).
  - Modular content gated by state, chosen by player, weight, salience or search.
  - Fallen London's qualities replace a master tree.
- **Grammars.**
  - [Tracery](https://link.springer.com/10.1007/978-3-319-27036-4_14) expands symbols recursively.
  - [Expressionist](https://www.arxiv.org/pdf/1607.06852) tags nonterminals and asks for lines with required and absent
    tags.
  - [RimWorld's resolver](https://rimworldwiki.com/wiki/Modding_Tutorials/GrammarResolver) runs every generated text
    through one rule bank.
  - [Caves of Qud](https://pcgworkshop.com/archive/grinblat2017subverting.pdf) picks events first and writes their
    reasons after, threading a life through one theme.
- **Social simulation.**
  - [Comme il Faut / Prom Week](https://www.cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf): social exchanges with
    intents, over 5,000 influence rules, and a database of past acts that later lines can recall.
  - [Versu](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf): social practices offering affordances,
    and quips that change several kinds of state at once.
  - [Talk of the Town](https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf): each person holds beliefs about
    others, with evidence by source; knowledge spreads in conversation, mutates and is forgotten.
- **Counting honestly** ([Rabii and Cook, "Why Oatmeal is Cheap"](https://ar5iv.labs.arxiv.org/html/2305.02131)).
  - A generator's output count says little unless its outputs are perceptibly different.
  - Report the authored fragments, the composable lines and the lines actually said in play.

## 3. How quests can come from people's needs

- **Motivations** ([Doran and Parberry 2011](https://ianparberry.com/pubs/pcg2011.pdf)).
  - Over 750 quests from four games reduce to nine NPC motivations: knowledge, comfort, reputation, serenity,
    protection, conquest, wealth, ability and equipment.
  - Each motivation has a few strategies, built from twenty atomic actions.
  - [CONAN](https://arxiv.org/abs/1808.06217) plans quests from each NPC's goals and preferences, and finds that quest
    variety follows the world's richness.
- **Templates filled from the world.**
  - Daggerfall typed its quest slots and filled them from the region; a live quest's rumours entered the gossip pool
    ([UESP](https://en.uesp.net/wiki/Daggerfall:Quests)).
  - Skyrim's radiant quests filled aliases the same way. Critics call the result fatigue when one standing giver always
    has another job ([UESP](https://en.uesp.net/wiki/Skyrim:Radiant)).
- **What makes them feel authored.**
  - Named specifics: real people, places and things.
  - An investigation before the fight, as in The Witcher 3's contracts.
  - Visible deadlines: Kingdom Come's hidden timers were hated.
  - Consequences on return, and quests the world closes without the player, as in Kenshi.
  - Chains carried by introductions from person to person.
  - Hooks that surface without visiting everyone: rumours, notice boards, letters.

## 4. What Ageforge built from it

**The talk grammar** (`core/src/talk.rs`, `core/data/talk/*.talk`):
- **Format.** Authored fragments under headers with criteria, in the manner of Valve's rules: the more specific
  section is likelier.
- **Expansion.** Recursive, like Tracery and RimWorld, with slots filled from the world and articles handled.
- **Choice.** A hash of speaker, listener, topic, year and how often the topic has come up between them, so a
  conversation replays exactly and a repeated topic reads differently. It never draws on the world's dice.
- **Topics.** Forty-four, each composed from four kinds of fragment (feeling, detail, turn, follow-up) and keyed to
  the topic's facts and the speaker's traits, station, mood and feeling for the listener.
- **The census** reports the fragments, the lines they compose, and, in a test, the distinct lines actually said by
  hundreds of people in a grown world.

**Conversations** (`talk`):
- **Approaches.** Ask, persuade, reason, inspire, deceive, probe, intimidate, flatter, comfort, threaten and bribe are
  speech checks with failure written as content.
- **Reveals.** A won check draws out what the speaker knows (a beast's lair, a ruin's guardian, a relic's bearer, who
  plots), and it is remembered.
- **Branches.** Topics lead to others, and a speaker who does not know sends the listener to someone who would. These
  are the branches between people.
- **Hooks and street talk.** People about show what is on their minds, and townsfolk are overheard on the year's news.

**Requests** (`requests`):
- **From need.** Seventeen kinds of request from the motivations, each read from a real world fact.
- **Terms.** Offered on terms; accepted, declined or haggled.
- **Markers and deadlines.** Each has a marker (who or where, then back to the one who asked) and a visible deadline.
- **Settled by the world.** The beast dead, the town fed, the killer slain, the words carried. A beast slain by
  another still counts, for a smaller reward.
- **Paid on return,** from the asker's purse or their realm's.
- **Remembered** by the asker and their friends.
- **Chained** to a friend's trouble.
- **Failed** when the deadline passes, and remembered.

## 5. Measured

The three counts the oatmeal paper asks for, taken from `cargo test --release -p ageforge_core --test talk -- --nocapture`:

| Measure | Value |
|---|---|
| Authored fragments | 7,827, in 3,240 sections of 344 symbols (`core/data/talk/`) |
| Distinct lines they compose | 2,622,478: spoken lines, greetings, approach answers, requests and street talk, counted before slots are filled and without the openers and closers wrapped around a topic's line |
| Lines said in a grown world | 252 people of a world in year 150 each spoke three times on every topic they had something to say about. That made 21,648 lines, of which 20,885 (96.5%) were distinct. Openers, closers and greetings are left out, so the sample measures the topic lines alone. |

How the picks were tuned, measured on that sample:

| Weighting | Distinct |
|---|---|
| Each section weighted by its specificity, each line uniform within it | 76% |
| Each line weighted by its section's specificity (1 + 3 × criteria) | 90% |
| Each composition, in addition, weighted by the square root of the lines it composes | 95.5% |
| As above, with a line's specificity weight at 1 + 2 × criteria (the setting kept) | 96.5% |
| As above, at 1 + criteria (flatter, for little more variety) | 96.6% |

- **What went wrong at first.** Uniform picks over a topic's five composition shapes sent four draws in five into the
  two-fragment shapes. Those shapes compose a few hundred lines each, and every speaker in the same situation shares
  them.
- **The setting kept.** A line written for one condition of the moment counts as three plain lines, and one written
  for two conditions as five. That keeps lines written for the speaker's temper common without wearing out small
  sections.

## 6. Measured again: from lines to conversations

After the first build, a measurement from the player's seat (`core/tests/depth.rs`; world seed 57, grown to year 150,
a played newcomer in a capital) found the system wide but shallow. Five gaps were found and fixed:
1. **One exchange per talk.** A conversation was a single answer.
2. **Words not read.** The player's own words were printed and never read.
3. **Few people.** A newcomer could reach 7 people.
4. **Samey troubles.** 251 of 252 people had one to raise, 64% of them "slay the beast", and a game hint closed almost
   every talk.
5. **Seams.** About 1 line in 100 said something untrue of the one speaking.

**How each was fixed:**
- **Sittings.** A conversation now runs over several exchanges, with the other side's patience.
- **Hearing.** The player's words are read by rule against the world's own names.
- **Townsfolk.** Every town has people to meet by name or trade.
- **Troubles.** Twelve new kinds, raised by urgency and trust, and shown by signs rather than hints.
- **Seams.** Every line now carries the speaker's household and the listener's sex. A lint stops a line claiming
  what its section does not guarantee.

Same world, same method, before and after (`cargo test --release -p ageforge_core --test depth -- --ignored
--nocapture`; the "before" figures from the same measurement run on the tree of PR #70, with identical checks):

| Measure | Before | After |
|---|---|---|
| People a newcomer in a capital can talk to | 7 | 22 (7 named, 15 townsfolk); 465 townsfolk in the world, 6 to 22 a town |
| Exchanges in a conversation | 1 | median 4 when asking up to 5; at most 8; 59% ended first by the other's patience |
| The other asks something back | never | in 27% of exchanges (who, whence, news, the ruler, the war, the faith, the beast, a deed, their own trouble...) |
| The player's own words | printed, not read | read for 16 acts, yes and no, a name, a home, a claimed deed, and every name of the world in them |
| A beast or a town asked after by name: answered about that very one | not at all (talk turned to the nearest beast) | 240 of 240 |
| Named people with a trouble to raise with a stranger | 251 of 252 (100%) | 156 of 252 (62%); lesser troubles go only to friends, kin and the warm |
| Kinds among first troubles; the commonest | 6; slay 64% | 11; war 28% (seed 57 is a world at war), then offering, bounty, seek, slay 8% |
| The game's hint after a talk ("seems to have something on their mind") | in almost every talk | gone: signs of trouble (`narr.trouble.*`) instead, in a first exchange, for pressing troubles |
| Topic lines untrue of the speaker (wrong sex; a spouse or children they lack) | 219 of 21,648 (1.0%) | 0 of 21,648 |
| Fragments; distinct lines they compose | 7,827; 2.62 million | 11,248; 5.92 million |
| Answers per person per topic; first word-for-word repeat | median 5,776; at the 56th ask | median 5,833; at the 55th ask |
| Lines naming something real in the world | 46% | 46% |

**What it reads like.** From a show run (`cargo test --release -p ageforge_core --test talk show -- --ignored
--nocapture`):
- **Asked after by name.** A newcomer asks someone of the town about a frost-wyrm. They pick up the name, say what
  they think of the old monsters, then tell where it lairs: "The dragon comes down from the pass above Araloth,
  Tamsin, I have seen the shadow of it cross the moon from my window." Their patience then runs out: "I have given
  what I have; I will keep what is left for the morrow."
- **Asked back.** The innkeeper asks "And where do you come from?" and takes the answer. Asked whether anything
  troubles them, they name their trouble: "Press Cedias for the 33 gold". That is a debt the knight Cedias owes, and a
  request with a marker and a reward.
- **An insult.** "You are a fool and a coward" draws "If you came for a quarrel, you will leave with one", and the
  talk is over. The insult is remembered.

**What is still thin.**
- **Requests in a world at war.** Requests follow the world. In a realm at war, the war is the commonest trouble of
  the great.
- **Names that repeat.** Two beasts can share a name (troll bands rise again under their old name). Hearing then
  takes the nearer living one.
- **Rule-based hearing.** Hearing is by rule, not understanding. It catches what is said plainly and names the
  world's things. It does not follow an argument, and a question it cannot place is met with "I am not sure I follow
  you" and the speaker's own concerns.
