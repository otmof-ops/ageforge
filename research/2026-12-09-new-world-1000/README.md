# The New World presets, played for three hundred years (2026-12-09)

The YGGDRASIL players of the New World presets were each played by an agent and set down in one world at the year the
lore gives them:
- the Platinum Dragon Lord at year 0;
- the Six Great Gods at year 100;
- the Eight Greed Kings at year 200.

Rigrit Bers Caurau (500), Fluder Paradyne (550) and the four of Nazarick (700) were staged too. The run was planned for
a thousand years and stopped at year 300 at the operator's word, so they were never reached. Two earlier attempts found
faults in the rules and the presets; #99 and #100 fixed them before the third. Every word the agents were told, and
every answer they gave, is in this folder.

- [The setup](#the-setup)
- [Three attempts](#three-attempts)
- [The world at year 300](#the-world-at-year-300)
- [The lives](#the-lives)
- [What the run shows](#what-the-run-shows)
- [The files](#the-files)
- [Replaying the world](#replaying-the-world)

## The setup

**The world.**
- Seed 600, 480 x 270, under rules 44.
- The run's build was made from `2acd7e5`, the tree #100 merged as `96e4439`.
- The presets and the seat tools were copied when the run began (`tools/SOURCE.txt`), so work on the repository during
  the run could not reach it.

**The seats.** Sixteen were seated, in three waves. Each design is the preset's own (`presets/scenarios/overlord-new-world.json`,
`presets/six-great-gods/`, `presets/eight-greed-kings/`), set down in the realm its wave was given (`tools/build_seats.py`).

| Wave | Year | Realm set down in | Seats |
|---|---|---|---|
| The Dragon Lord | 0 | realm 0 (Oxhaven) | the Platinum Dragon Lord |
| The Six Great Gods | 100 | realm 0, by then the Kingdom of Oxhaven (40 towns) | Surshana, Alah Alaf, the God of Earth, the God of Fire, the God of Water, Kikotenshin Nekonyan |
| The Eight Greed Kings | 200 | realm 58, the Kingdom of Aldbridge (79 towns, the largest that was not the gods') | the Conqueror, the Witch, King Hougan, the Beast-Lord, the Merchant, the Necrolord, the Priest-King, the Shadow, the Tyrant |
| Not reached | 500, 550, 700 | | Rigrit Bers Caurau; Fluder Paradyne; Ainz Ooal Gown, Albedo, Shalltear Bloodfallen, Demiurge |

**The agents.**
- Each seat is a program (`tools/seat_cc.py`) that plays by `tools/agents/claude_agent.py`'s rules, answering through
  Claude Code (`claude -p`, Sonnet 5.5, no tools).
- Every seat is immersive. It is given the preset's brief, the year's word (the game's dispatch) and its own two earlier
  turns. It is never told it is in a game.
- It answers as often as the preset says (every two or three years), or sooner if it asks to.

**The chain.**
- `tools/run_chain.sh` grows each wave's years.
- At each wave's year it sets the next wave down in the realm `tools/nw_pick.rs` picks: the largest standing realm of the
  wave's people, the gods' own aside.

## Three attempts

| Attempt | Build | Reached | What it showed | What was done |
|---|---|---|---|---|
| `attempt-1-rules-43/` | rules 43, with #99 | year 111 | Three of the Six Gods (Surshana, a lich; the God of Fire, one of the elemental-born; Nekonyan, one of the fae-born) died "of illness" within eleven years, though all three lines are immune to disease. The Platinum Dragon Lord rated 5,878, about one adult dragon. In year 50 he was hunted down by an elder frost-wyrm he had helped drive off in year 6. | #100, rules 44: the death roll honours immunity to disease; a grown being of an ageless line is no longer rolled as an infant; a fighter's strength grows by rank as a caster's grows by tier; a dragon does not hunt one stronger than itself; four presets older than their lines live were brought within them. |
| `attempt-2-rules-44/` | `1586a55` (rules 44, first cut) | year 100 | The Dragon Lord died of illness in year 23. The presets named his line "the dragons", a line the world has none of, so he had been set down among the dragon-blooded: dragon-kin with a span of 1,500 years and no immunity to disease. | #100's second commit: a new line, the true dragons (ageless; immune to disease, mind and poison; racial calling Dragon-blooded). A played person's word now names their line ("of the liches") instead of "of the Humans". |
| `run/` | `2acd7e5` (rules 44) | year 300 | This record. | |

How #99 and #100 came about is in their pull requests, and #100 is also in `core/PORT.md` under rules 44. In short:
- before #99, none of the 92 seats in the presets could be seated;
- before #100, a fighter of the hundredth level rated about one dragon, and Albedo below Fluder Paradyne, a caster of
  the fortieth level.

## The world at year 300

- **The world:** 302,374 people in 662 towns, 38 realms, 33 wars.
- **The Six Gods' realm:** the Duchy of Oxhaven, where they sat on the council, became the Empire of Oxhaven, the
  largest realm of the world at 125 towns.
- **The Greed Kings' realm:** the Kingdom of Aldbridge became the Empire of Aldbridge, with 71 towns.

## The lives

Turns are the agent's own (years' turns and conversations). Five of the sixteen died before year 300, four of them of
illness; eleven were alive when the run stopped.

**The Platinum Dragon Lord** (the true dragons; 62 turns; died 208).
- In year 2 he slew Ushganth Stormwing, the frost-wyrm that killed him in the first attempt. In year 8 he slew Glaghul
  the Pale, and in 74 the Great Wyvern of Ashen Fen.
- He was knighted and made lord of Halmoor, Edmere, Coldmoor and Marstead. In 106 he took the throne of Stanmere, which
  he ruled as king for 102 years.
- He took 59 young people into his household to raise over his two centuries, and wrote *Of the Calendar and the Moon*.
- He was taken prisoner three times (in 144, 177 and 205).
- In 161 Duke Wilias of Oxhaven fell at the Battle of Oxhaven, and his daughter Gwenelle, born the year before, held
  the Dragon Lord to blame. In 201, with the Six Gods on her council, she made war on him to avenge her father, and won
  it in 208.
- Her crown's force came for him, 262,458 strong, most of it her marshal Nekonyan (247,691). He rated 153,386 and, his
  stance being to flee, met it at twice that: a 58% chance of coming through. He did not, and was executed in
  vengeance, aged 1,008.

**Surshana** (the liches; 74 turns; alive).
- In his first year he slew Zarthyss the Sleepless, a frost-wyrm, and took up the Dragonslayer's calling.
- He was made lord of Coldmoor, Corwick and Corstead, and became a Dread Lord.
- He chose study every turn and taught 68 times.
- At year 205 he rated 1.44 million, the strongest of Oxhaven's council. He was taken prisoner four times all the same.

**Alah Alaf, "the Shield of Oxhaven"** (the angel-born; 113 turns; alive).
- Healer of Kings, Master of Lore and Living Scripture.
- Wrote philosophies on mills, arches, bridges and engines.
- Lived through an attempt by the Quiet Hand in 145.
- Lord of Aldton, Thornfield and Karak; slew a sea serpent in 219.
- His stance was to submit when taken: he was taken three times.

**The God of Earth** (the fae-born; 71 turns; alive).
- Mastered the workings of earth and stone.
- Came to bear the Crown of Kings, the Horn of the Tide and the Axe of Iron.
- Paid for mills, granaries and housing in town after town (12 buildings).

**The God of Fire, "the Warlord"** (the elemental-born; 74 turns; alive).
- Chose war every turn.
- Lord of Stanmere (after the Dragon Lord's fall), Dunhaven, Oxbury, Oggzuggul, Stanford and Lynbury.
- Taken three times.

**The God of Water** (the dark elves; 34 turns; died 160).
- Wrote *Of the Essences of Things* and lived through the Quiet Hand in 145.
- Died of illness at 560. His line is not immune to disease.

**Kikotenshin Nekonyan** (the fae-born; 98 turns; alive).
- War, glory and fight, every one of his turns.
- Lord of Aldbury, Corbridge, Halbury and Hargate, and Oxhaven's marshal. It was his strength that took the Dragon Lord.
- Taken prisoner seven times.

**The Conqueror, "the Delver"** (the dragon-blooded; 76 turns; died 280).
- Lord of Dunwick, Aldholm, Lynharholm and Coldbridge.
- Died of illness at 180.

**The Witch** (the dark elves; 52 turns; died 284).
- Studied the soul's wild magic for twenty years, and how to ward against it.
- Lady of Thornholm, then queen of the orcs: the Warband of Kraggul from 217 and the Horde of Zugrok from 270.
- In 242 she finished *On Fevers and Their Cure*. She died of illness at 184.

**King Hougan** (the fae-born; 52 turns; alive): studied every turn and petitioned 19 times.

**The Beast-Lord** (the werebeasts; 42 turns; alive): hunted every turn; lord of Harstead, Thornholm, Marton and
Lynharholm; taken twice.

**The Merchant** (the fae-born; 60 turns; alive): rested and sought wealth; promised a friend in 204 to fight in their
war; slew the trolls of the Bitter Thicket in 209; lord of Coldbridge, Coldthorngate and Branhalstead from 289.

**The Necrolord** (the liches; 53 turns; alive): mastered death magic and the binding of souls; lord of Halholm and
Narbad; took the throne of the dwarven Hold of Karforge in 254; finished *On the Transmutation of Matter* four times
over.

**The Priest-King** (the angel-born; 140 turns, answering every year; alive).
- Talked 33 times, taught 25 and cast 11.
- Came to bear a legendary greatsword and spear.
- Lord of Halmere; left the Empire of Aldbridge for the Empire of Oxhaven in 280.

**The Shadow** (the night-blooded; 37 turns; alive): served and sought power; lord of Oxmarbury, Coldford, Ralkingsmere
and Ashton.

**The Tyrant** (the dragon-blooded; 5 turns; died 207): died of illness at 507, seven years after he came.

| Year | Died | Line | How | Age |
|---|---|---|---|---|
| 160 | the God of Water | the dark elves | illness | 560 |
| 207 | the Tyrant | the dragon-blooded | illness | 507 |
| 208 | the Platinum Dragon Lord | the true dragons | executed in vengeance by Gwenelle of Oxhaven | 1,008 |
| 280 | the Conqueror | the dragon-blooded | illness | 180 |
| 284 | the Witch | the dark elves | illness | 184 |

## What the run shows

**The fixes held.**
- No being of a line immune to disease died of sickness.
- No seat was hunted down by a dragon. The one dragon that hunted anyone down (Kalondor the Sleepless, in 198) took a
  thief of the world's own, weaker than itself.
- The Dragon Lord, rated as one of the strongest of the world, killed the wyrm that had killed him in the first attempt.

**Illness still takes the mortal lines, and quickly.**
- Four of the five deaths were illness among the dark elves and the dragon-blooded, seven to 84 years after they came.
- At their scaled ages the yearly chance is one to two in a hundred.
- The world has a third-tier working that lifts sickness (`cure_disease`). Alah Alaf had been Healer of Kings in Oxhaven
  for 44 years when the God of Water died there of illness. The Witch finished *On Fevers and Their Cure* and died of
  one.
- The yearly roll weighs a court physician (the ruling house's chance times 0.7) and no magic at all.
- **Proposed:** illness weighs the healers within reach.

**Capture never weighs strength.**
- The sixteen were taken prisoner 27 times: Nekonyan seven times, Surshana (1.44 million) four.
- A person is taken in three ways, and each draws a flat chance or none: a broken host's nobles; a fallen town's lord
  and ruler; a pirate driven off by a navy.
- Rules 27 weighed every killing deed against the force sent. The captures rules 43 added did not.
- **In progress** (branch `capture-by-strength`): weigh every capture against the victor's crown force, as an arrest is.
  It also frees the world's own greatest heroes from small realms, as their arrest already does, so it is being judged
  on twelve seeds before it goes up.

**The Dragon Lord's death was the world working.**
- The war was Oxhaven's vengeance for its duke, who fell at the Battle of Oxhaven, and the Dragon Lord its object.
- The duchy he made his enemy had the Six Gods on its council and a marshal stronger than himself.
- Rules 27's odds gave him 58% when its force came. The lore has the Dragon Lords and the players at war, and here they
  were.

**How the agents played.**
- 1,043 turns: 930 years' turns and 113 conversations. No answer failed.
- The median answer took 6.9 seconds, nine in ten under ten. That pace is why the run went at four to seven years a
  minute.
- They never declared a war and never plotted against a ruler. They offered peace 66 times, wrote in their private
  journals 930 times and spoke 831 times.
- Most chose one work and held it: Nekonyan war, the Merchant rest, the Witch, King Hougan and Surshana study.
- Their deeds were mostly teaching, talk, gifts, petitions and building. The Priest-King asked to answer every year.

**Smaller faults.**
- A research topic is told as the agent wrote it, in the first person, inside a third-person line: "After 4 years of
  study into to weave the soul's wild magic into my own circles of craft, and to ward myself , finds nothing they can
  use."
- A seat's name grows with its bynames and titles, and the seat program wrote one log per name. They are merged here,
  one file per character (`run/turns/`).
- The world has no measure for the Dragon Lord's Wild Magic. His word told him "Your sorcery reaches the second circle".

## The files

```
run/
  turns/<character>.jsonl   every turn: the word the game gave, the agent's answer, when, how long it took
  world/                    the books at year 300, the record (meta.json), the seats (agents.json, agents/), maps
  seats/                    the seat files of the three waves as they were seated
  logs/                     the game's own log of each stretch, and the chain's (chain.log)
attempt-1-rules-43/         the first attempt, to year 111: turns, books, record, logs, seats
attempt-2-rules-44/         the second, to year 100
rules-44-judgement/         the twelve-seed medians of rules 43, rules 43 nudged once, and rules 44 (#100)
tools/                      the seat program, the wave builder, the chain, the realm picker, the source commit
```

The world's snapshots are not kept. Each record replays to its world (below), as the earlier research folders keep
them. The tools hold paths relative to the repository's root; their world folder was `worlds/new-world-1000/`.

## Replaying the world

The world in `run/world/` was grown and played under rules 44. Its record holds every year, every act of the gods (the
sixteen settings-down) and every order the agents gave, so a rules-44 build replays it exactly, without the agents:

```sh
git checkout 96e4439          # rules 44 (#100)
cargo build --release -p ageforge
mkdir -p /tmp/new-world && cp research/2026-12-09-new-world-1000/run/world/meta.json /tmp/new-world/
target/release/ageforge run --years 0 --dir /tmp/new-world     # replays the record (about 8 s) and writes the snapshot
target/release/ageforge verify --dir /tmp/new-world            # "the snapshot and the record are the same world"
```

Checked on 2026-12-09: the record replays to year 300 in 7.8 s and verifies in all 46,340,750 bytes. Copy `agents.json`
beside it to see the seats on the Live tab.

The attempts' records replay with their own builds:
- `attempt-1-rules-43/` with `3c5eddb`, rules 43 with #99;
- `attempt-2-rules-44/` with `1586a55`.
