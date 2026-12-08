# The talk grammar

What people say in conversation (`core/src/talk.rs`) is composed from the fragments in these files. Each file is a
list of sections of short spoken lines, chosen by conditions on who is speaking, to whom, and what is happening in the
world; a topic's line is composed from several fragments, so a few thousand fragments say millions of distinct lines.

| File | Holds |
|---|---|
| `core.talk` | how each topic's line is composed from its fragments (generated: `python3 tools/gen_talk_core.py > core/data/talk/core.talk`) |
| `voice.talk` | greetings and refusals (`narr.*`), openers and closers (`voice.*`), what the one who came to talk does (`pc.*`), not knowing and referrals |
| `social.talk` | the topics of a life: weather, harvest, town, self, family, work, past, ambition, faith, love, grief, you |
| `world.talk` | the realm's affairs: gossip, ruler, council, history, war, peace, famine, plague, raid, beast, calamity |
| `knowledge.talk` | what some know and others do not: ruin, relic, book, magic, trade, road, sea, crime, heresy, death; and the reveals |
| `society.talk` | crowning, wedding, birth, strangers, poverty, taxes, building, plots, rumours |
| `requests.talk` | troubles asked for help with (`say.need.*`) and the life of a request (`say.quest.*`) |
| `approaches.talk` | answers to persuasion, reason, inspiration, deceit, probing, intimidation, flattery, comfort, threats and bribes |
| `barks-a.talk`, `barks-b.talk` | street talk overheard about the year's news (`bark.*`) |
| `sittings.talk` | a conversation held over several exchanges: questions asked back (`say.ask.*`), reactions to the answers (`say.answer.*`), patience wearing thin, the talk ended, farewells |
| `hearing.talk` | reactions to what the listener said in their own words (`say.heard.*`), picking up a name asked about (`say.echo`), the openers of later exchanges (`voice.again`), and beats between them (`narr.continue`) |
| `focus.talk` | talk of another town (`place.*`) or realm (`realm.*`) the listener named, and of a named person as the speaker knows them (`gossip.*` by `subj:`), or a named dead (`death.*`) |
| `requests2.talk` | the troubles added to `requests.talk` (`say.need.*`, `say.quest.done.*`), and the signs of every trouble (`narr.trouble.*`) |
| `folk.talk` | the townsfolk of each trade: their work (`work.*` by `trade:`), how they receive you (`narr.meet`), and who they say they are (`say.heard.whoami`) |
| `threads.talk` | going on with what the talk is of: a trouble opened out when asked to go on (`say.need.more.<kind>`, every kind), then pressed (`say.need.pressed`); nothing more to tell (`say.thread.done`); a question of theirs put again (`say.ask.again`); a trouble left unanswered brought back (`say.thread.back`) |
| `repairs.talk` | what was said, weighed: a second name (`say.repair.name`), a stranger who is from here (`say.repair.stranger`), a false home (`say.repair.origin`), a death, a life, a war or a ruler that is not so (`say.repair.alive`, `.dead`, `.war`, `.ruler`), news taken as news or known (`say.news.true`, `.known`); and two acts or more answered in one line (`say.heard.multi`) |

**Facts on every line.** Besides the speaker's traits, station, people, sex, age and mood: `fam:` married widowed unwed,
and children childless, and bereaved (so a line that says "my wife" or "my children" needs `fam:` or `has:spouse` /
`has:child`); `lsex:` man woman, the listener's sex (so "lad", "sir" and "my lady" need it); `trade:` for an ordinary
townsperson; `{trade}` (what the speaker is: innkeeper, smith, druid) and `{craft}` (what they do, as an activity:
innkeeping, smithing, druidry, or "work": used after my, of, at or in, never after a or the).

**One turn, a thread, and a voice.** An exchange is said in one breath: the other's lines (`talk.rs` keeps them as
beats, `beats.rs`) are joined under one name, with the game's notes after them, so lines are written to follow one
another. The conditions of the moment add:
- `heard:` each act of the player's words (greet, thanks, apology, insult, praise, farewell...): `say.heard.multi`
  answers two or more together, and every one of its sections names at least two;
- `local:` yes no, whether the listener lives in the speaker's town (a visitor's tip, such as where to mind one's
  purse, is `local:no`);
- `grudge:` insult threat lie, what the speaker holds against the listener from this year or last;
- `closing:` yes, on a farewell that ends the sitting (read with `heard:`, so a farewell can take an apology and the
  thanks with it);
- `deep:` yes, when the thread has been opened out before;
- slots `{known}` (the name the listener gave before) and `{claimed}` (what was claimed: dead, alive, at war, at
  peace, on the throne).

No line is said twice to the same ears while another is left to say (`Hand::heard_lines`), and a topic's line names
something real of the world where one can be had. With a voice set (`tools/agents/voice.py`), a model says the reply
in its own words from these lines; the lines are its drafts and the floor it falls back to.

**Checking and measuring.**
- `python3 tools/talk_check.py core/data/talk/*.talk` checks the files against the rules below: conditions, slots,
  undefined symbols, dashes, quote marks, duplicate lines and minimum counts; and the seams: a line that claims the
  speaker's sex, a spouse or children, or calls the listener lad, sir or my lady, under a section that does not
  guarantee it; `a {slot}` where `{a.slot}` is meant; and words from after the world's time (radio, weekdays named for
  other worlds' gods).
- `cargo test --release -p ageforge_core --test depth -- --ignored --nocapture` measures talk from a played person's
  seat in a grown world: reach, answers per topic, repetition, grounding, conversations, troubles and untrue lines.
- `python3 tools/talk_check.py --spec <part>` lists what a part must define.
- `cargo test --release -p ageforge_core --test talk -- --nocapture` prints the census: fragments, sections, and the
  distinct lines they compose. It also prints how many distinct lines are actually said to real people in a grown
  world.
- `cargo test --release -p ageforge_core --test talk show -- --ignored --nocapture` prints a run of conversations to
  read.

**How a line is chosen.**
- A section's lines are eligible when all its conditions hold.
- Each eligible line weighs by its section's conditions: a plain line counts 1, a line written for one condition of
  the moment 3, for two 5.
- A composition weighs by the square root of the lines it can compose.
- The pick is a hash of the speaker, listener, topic, year and how often the topic has come up between them, so a
  conversation replays exactly and a topic raised again reads differently.

## The file format

A file is a list of **sections**. A section is a header line, then one alternative per line:

```
== war.view [trait:brave station:soldier]
I have stood in two shield-walls, and I would stand in a third before I let them take this valley.
Let them come; a man who fears the spear has already lost his half of the field.
== war.view
Nobody asked us whether we wanted this war, and nobody will ask us when it ends.
~
```

- `== symbol [criteria]`: the symbol is lowercase with dots. Criteria are optional, space-separated, inside one pair of
  square brackets: `key:value`, `key:v1|v2` (any of), `!key:value` (none of), `has:slot` (only when that slot is
  known). All criteria in a header must hold for its lines to be said. A section with more criteria is preferred over
  a plainer one when both fit, so write specific sections for the situations that deserve them and plain sections as
  the fallback.
- One alternative per line. Blank lines and lines starting with `#` are ignored. A line that is just `~` is the empty
  line (only use it where the contract says).
- `{slot}` is filled with a name or fact (see the slot list). `{a.slot}` puts the right article before it: `{a.beast_kind}`
  becomes "an owlbear" or "a wyvern". A line whose slot is not known in the moment is simply not said, so lines that
  use slots are fine anywhere, but every symbol needs its minimum of lines under a header with no criteria at all, and
  most of those should use no slots (or only `{town}`, `{realm}`, `{listener}`, `{speaker}`), so the symbol is never
  silent.
- `[symbol]` inside a line expands another symbol. You may define small helper symbols of your own, named with your
  part's prefix (for example `world.oath`), and use them inside your lines to add variety. Do not reference symbols
  that are not yours or listed here.

## Voice and perspective

- **Topic fragments** (`X.view`, `X.detail`, `X.turn`, `X.more`), **requests** (`say.need.*`, `say.quest.*`),
  **approaches** (`say.approach.*`), `say.dontknow`, `say.referral`, `say.reveal.*`, `say.topic.need.none`,
  `voice.open`, `voice.close` and **barks** are SPOKEN by the speaker, in the first person, to the listener ("you").
  Never put quote marks in a line; never begin with the speaker's name.
- **Narration** (`narr.meet`, `narr.refuse`, `pc.*`) is third person, present tense, with no quote marks: `narr.meet`
  says how `{speaker}` receives `{listener}` ("{speaker} sets the ledger aside and looks {listener} over."); `narr.refuse`
  says how they refuse to talk; `pc.<approach>` says what `{listener}` (the one who came to talk) does when they take
  that approach without words of their own ("{listener} reminds {speaker} of old debts, gently.").
- **What each topic fragment is for.** The four fragments of a topic compose in any order (view+detail,
  view+detail+turn, detail+view, detail+turn, view+turn), so each must be a whole sentence (or two short ones) that
  reads naturally beside any sibling:
  - `X.view`: how the speaker feels about it, in their own temper.
  - `X.detail`: something concrete they have seen or heard (use the topic's slots).
  - `X.turn`: what they would do, wish, warn, or ask the listener.
  - `X.more`: what they add when the listener raises it again (may say "as I told you", "I keep thinking").
  Do not refer to "that", "this", "it" as if a previous sentence had named the thing; name it ("the war", "the beast",
  `{beast}`).
- `voice.open` is a short opener said before the topic ("Hm.", "Well, {listener},", "Listen.", "Gods, where do I
  start."), and `voice.close` a short tag after it ("Mark me.", "But what do I know.", "That is all I will say.").
  Both need several `~` lines in their plain section (about one line in four), so that most lines have no opener or
  closer.

## Style

- British spelling (armour, honour, colour, grey, neighbour, harbour, plough, traveller, rumour, defence).
- A plain, grounded, pre-modern register. People speak as farmers, smiths, priests, lords, soldiers and mages would:
  concrete, sometimes earthy, never modern ("okay", "guys", "cool", "stuff", "deal with it", "awesome", "boss" are
  out).
- No dashes of any kind; use commas, colons and semicolons.
- Vary the length (from five words to thirty) and the shape. No two lines of a symbol should open with the same three
  words; avoid stock phrases repeated across lines.
- **Original writing only.** Do not use or echo any name, place, catchphrase, oath, quotation or line from any book,
  game, film or show (no famous oaths, no recognisable quotes, no franchise terms). Invent your own oaths and turns of
  phrase. Do not invent proper names of people or places: names come only from slots. Gods are spoken of as "the
  gods" or `{god}`.
- Mild oaths and darkness are fine (this world has war, plague and murder); no explicit sex, no slurs.
- Let the conditions matter: a `trait:cruel` line should sound cruel, a `trait:craven` line afraid, a
  `station:ruler` line like someone who rules, a `mood:grieving` line heavy, a `rel:rival` line barbed, an `op:cold`
  line cold.

## The conditions you can use

On every line (the speaker, and how they stand to the listener):

| Key | Values |
|---|---|
| trait | brave craven ambitious content cruel kind zealous cynical greedy generous paranoid trusting wrathful calm honest deceitful diligent lazy gregarious shy lustful chaste gluttonous temperate arrogant humble forgiving vengeful patient impatient just arbitrary compassionate callous stubborn fickle |
| station | ruler council lord hero priest merchant smith sailor mage scholar rogue soldier commoner (spymaster on the plots topic) |
| people | human elf dwarf orc |
| sex, age | man woman; young grown old |
| mood | grieving weary sad glad even |
| rel | spouse lover kin friend rival liege (the listener rules them) vassal (they rule the listener) known stranger |
| op | warm fair cool cold (how the speaker feels about the listener) |
| listener | famous unknown ruler mage hero stranger (a newcomer from beyond the world) undead foreign wanted |
| rank | above below even (the speaker's standing against the listener's) |
| again | yes (this topic has come up between them before) |
| school | arcane divine nature rune necromancy spirit (the speaker's magic, if any) |
| amb, amb_met | glory wealth knowledge faith power love home vengeance; yes no |
| origin | hearth hunger plague war highborn heroblood temple forge trade sea poor founder wanderer |
| season | spring summer autumn winter |
| undead | yes (the speaker is undead) |
| approach, outcome | ask persuade reason inspire deceive probe intimidate flatter comfort threaten bribe; win lose |

Slots on every line: `{speaker}` `{listener}` `{realm}` `{ruler}` `{town}` `{season}` `{year}` `{people}` `{faith}`
`{god}` `{craft}` (the speaker's calling), and when they exist `{spouse}` `{child}` `{rival}`.

Each topic adds its own (only on that topic's lines):

| Topic | Conditions | Slots |
|---|---|---|
| weather | season | season |
| harvest | harvest: famine good poor | town |
| town | town: capital port poor thriving middling walled; port: yes | town |
| self | (mood, the speaker's traits) | |
| family | fam: married widowed unwed children childless bereaved | spouse, child |
| work | (station, class, school, trade) | craft, trade |
| past | origin | |
| ambition | amb, amb_met | |
| faith | faith: same other; zeal: zealous cynical plain | faith, god |
| love | love: lost unrequited affair happy none | lover |
| grief | dead: spouse child parent ruler friend (and, for one named, stranger famous), and violent age illness other | dead |
| you | (rel, op, listener, rank) | listener |
| gossip | subj: friend rival lover ruler, and for a person named kin spouse child parent councillor hero outlaw stranger enemy; kind: a trait of the one gossiped about | subject, seat (a councillor's) |
| ruler | ruler: loved hated doubted tyrant new old | ruler |
| council | | councillor, seat |
| history | | battle, event |
| war | war: winning losing even, and new long ongoing | foe |
| peace | war: truce none | foe (when there is a truce) |
| famine | famine: here near | place |
| plague | plague: here near | place |
| raid | raid: beast raiders | place, beast (when a beast did it) |
| beast | beast: the beast's kind (troll, dragon, demon, wolf, wyvern...), size: small fell great | beast, beast_kind, place |
| calamity | size: calamity | beast, beast_kind, place |
| ruin | ruin: crypt cave fortress temple mine tower lair, and cleared deep shallow | ruin, guardian, place |
| relic | relic: borne treasury ruin hoard lost | relic, bearer (borne), place (treasury), ruin (ruin), beast (hoard) |
| book | book: treatise philosophy chronicle epic theology | work, author |
| place (a town named) | place: here ours foreign enemy near far capital port walled poor thriving famine plague raided born kin unknown | place, realm2, beast, kin |
| realm (a realm named) | realm: foe truce ally foreign overlord vassal great small; faith: same other | realm2, ruler2, place |
| magic | magic: caster fearful wondering | spell |
| trade | price: dear fair | good |
| road | | town2 |
| sea | port: yes | |
| crime | kind: outlaw quiet | outlaw (outlaw) |
| heresy | faith: same other; zeal | faith, god |
| death | dead: as grief | dead |
| crowning | ruler (as ruler, always new) | ruler |
| wedding, birth | | kin (the speaker's child who wed, or the newborn) |
| strangers | listener: stranger (when the stranger is the listener) | stranger |
| poverty | town: poor | town |
| taxes | ruler; price: dear fair | ruler |
| building | | item (a building: "mill and granary", "school", "harbour"...) |
| plots | station: spymaster (or their usual station) | |
| rumours | | |

Requests (`say.need.<kind>`, `say.quest.*`, `narr.trouble.*`): `kind:` is the request's kind; slots `{target}` (what
it is about: a beast's, person's, town's, ruin's, thing's or realm's name), `{place}`, `{reward}` ("40 gold"),
`{giver}` (the speaker), `{deadline}` (a year), `{item}` (a building, for build), `{amount}` (gold, for lend, deliver,
collect, offering, dowry), `{beast_kind}` (slay), `{dead}` (mourn), `{kin}` (dowry), `{beast}`, `{ruin}` or `{relic}`
(seek); `subj:` spouse child parent (heal; and news and deliver, with lover friend), `place:` famine plague raided
(news, deliver).
The kinds: slay (a beast troubling their town), delve (a ruin to clear), fetch (a lost heirloom in another's hands),
relieve (their town is starving), cure (sickness in their town), avenge (kin's killer alive), slander (a rival's
name), message (carry words to someone dear, far off), woo (speak to someone they love who does not love them back),
petition (speak for them to the ruler), teach (their child), build (pay for a building in their town), ward (set a
ward or wall on their raided town), scout (find who plots in the realm), war (fight in the realm's war against
`{target}`), bounty (bring an outlaw to justice), lend (lend them gold); deliver (carry their coin, in trust, to
someone dear in another town), reconcile (make peace with a rival), collect (a debt owed them), heal (sickness or a
wound in the household), protect (stand between them and one who menaces them), learn (teach them something of your
skill), seek (find out where a beast lairs, what lies in a ruin, or who bears a relic), news (bring word of someone
dear far off), offering (make an offering for them at a temple elsewhere), vouch (speak for them before their lord,
under a bounty or a disgrace), mourn (a song, a carving or a book for their dead), dowry (help with a child's
wedding). `narr.trouble.<kind>` is narration: a sign of the trouble anyone could see, never the trouble stated.

Conversations (`sittings.talk`, `hearing.talk`): on every line of an exchange, `turn:` first next late, `patience:`
eager willing tiring spent, `tone:` courteous plain rude (how the listener has been speaking). `say.ask.<kind>` asks
the listener something (name purpose whence news ruler faith war beast family help advice deed stay; slots `{ruler}`,
`{faith}`, `{foe}`, `{beast}`, `{town2}`, `{deed}`: "slew the wyvern Ghessa"); `say.answer.<kind>` reacts to the
answer, with `answer:` yes no warm cold named none, `agree:` yes no, `claim:` true false, and `{given}` (a name),
`{from}` (a place, with `place:`), `{topic}`, `{asked}`. `say.heard.<act>` reacts to the listener's own words (thanks
apology insult threat praise flirt condolence greeting name origin boast unknown offer rude courteous promise unclear
whoami), with `welcome:` yes no (flirt), `claim:` true false unknown (boast), `{given}`, `{from}`, `{asked}`.

Reveals (`say.reveal.*`, when the speaker tells what they know): beast (`{beast}` `{beast_kind}` `{place}`), ruin
(`{ruin}` `{guardian}` `{place}`), relic (`{relic}` with relic: borne + `{bearer}`, treasury + `{place}`, ruin +
`{ruin}`, hoard + `{beast}`, lost), plot (`{subject}`, the one who plots).

Referral (`say.referral`): `{referee}` (who to ask), `{role}` ("the spymaster", "a merchant"), `{topic}` (what about).

Barks (`bark.<event>`): a line overheard in the streets about the year's news, said by a townsperson to whoever is
near; use the base conditions and `{town}` `{realm}` `{ruler}`. Events: war, plague, monster, crowning, death,
market, magic, bounty, heresy.

Approaches (`say.approach.<approach>.win|lose`): the speaker's answer when the listener tries that approach and it
works (win) or does not (lose). Win lines yield, warm, fear or give way, as the approach would; lose lines resist,
cool, bristle or laugh. Failure is content: a lost bribe is an insult, a lost threat a challenge.
