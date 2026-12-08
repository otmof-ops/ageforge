# Agents at the table: the protocol

An agent is any program that plays one person of a world: a script that asks a language model, a hand-written
strategy, a random player. The game runs it, tells it what its person knows each turn, and gives the world the
orders it answers with. This page is everything a program needs to take a seat.

- [The shape of it](#the-shape-of-it)
- [Messages from the game](#messages-from-the-game)
- [Messages to the game](#messages-to-the-game)
- [The orders](#the-orders)
- [Turns and time](#turns-and-time)
- [The private journal](#the-private-journal)
- [Immersive seats](#immersive-seats)
- [What the world does with orders](#what-the-world-does-with-orders)
- [Seating agents](#seating-agents)
- [The programs in this folder](#the-programs-in-this-folder)

## The shape of it

- **One seat, one program, one person.** Seat several programs to have several agents in one world: rivals, allies,
  a dynasty and its enemies.
- **JSON lines.** The game writes one JSON object a line to the program's standard input, and reads one JSON object a
  line from its standard output. A line on standard output that is not a JSON object is kept in the seat's talk as
  text. Flush after every line.
- **Standard error is the program's own log**, kept in the world's folder as `agents/<seat>.log`.
- **Where it runs:** the command is run by the shell (`sh -c`, or `cmd /C` on Windows) in the world's folder, with
  `AGEFORGE_SEAT` (the seat's name) and `AGEFORGE_WORLD` (the world's folder) set.
- **Its life:** it is started at the seat's first turn, and ended when the world is closed, the seat is paused,
  edited or removed, or its person's line ends. A program that ends by itself is started again at its next turn,
  three times at most; after that its seat is paused.

The protocol's version is `1`, sent in `hello`. A change that would break a program written for it raises it.

## Messages from the game

Every message has a `type`.

### `hello`

Sent once, when the program starts.

| Field | Holds |
|---|---|
| `protocol` | `1` |
| `seat` | the seat's name |
| `prompt` | the starting prompt the player wrote: who the person is to be, what they want, how to play |
| `world` | `{"name", "seed", "year"}` |
| `person` | `{"id", "name"}`: the person the seat plays |
| `orders` | each order a program may give: `{"do", "takes"}` |
| `deeds`, `questions`, `ambitions` | the names an order may use, each with a word on what it means |
| `answer` | an example answer |

### `turn`

Sent before a year runs, when the seat is due ([Turns and time](#turns-and-time)). The program answers it with
`orders`.

| Field | Holds |
|---|---|
| `turn` | the turn's number; echo it in the answer |
| `year` | the year that has just ended |
| `you` | what the person knows of themself, their realm and their choices (below) |
| `news` | the chronicle's entries since the seat's last turn that name the person or their realm: `[year, kind, text]`, newest last, twenty at most |
| `private_journal` | the seat's own private entries, `[year, text]`, the newest eight ([The private journal](#the-private-journal)) |
| `every`, `timeout_s` | how often the seat is asked, and the seconds it has to answer |

`you` holds:

| Field | Holds |
|---|---|
| `id`, `name`, `alive`, `age`, `people`, `sex` | who they are |
| `level`, `classes`, `gold`, `renown`, `health`, `hp`, `stress`, `happiness`, `magic_tier` | how they stand |
| `personality`, `inborn`, `origin`, `ambition` | their nature, where they come from and what they want (`ambition.met` is the year it was reached) |
| `home`, `spouse`, `children`, `realm` | where and with whom they live: `realm` is `{"id", "name", "rank", "people", "ruler", "towns"}` |
| `hero`, `hero_view` | for a hero: the deed ordered, the guild's rating of each deed for them now (`guild_advice`, best first), the last deed done |
| `ruler_view` | for a ruler: their realm (treasury, army, legitimacy, tyranny, overlord, allies), each question of rule (`house`: the house's doctrine, `yours`: their own leaning, `this_year`), their wars (`score_for_you`, `their_weariness`, `would_take_peace`) and every realm within reach (`relation`, `truce_until`, `cause_for_war` or `why_not`) |
| `options` | what they can do now: `deed` (a list, for a hero), `road` (true or false), `ambition` (a list, or null when they cannot choose one now), `policy`, `journal`, `path` (the three lifestyle paths of their education, each with the perks taken in it, or null before they come of age) |
| `orders` | the orders they stand under, and the latest outcomes |
| `journal` | the newest lines of their life's story: `[year, kind, text]` |
| `offices` | `now`: the seats they hold at a court; `held`: the offices they have held |
| `callings` | `open` (callings they could take up now: rank, levels, what each asks, branches, capstone), `not_yet` (the rest and why), and `race` for a being from beyond the world (its line, what it is immune to and harmed more by) |
| `talk` | `people` about them and what is on each one's mind (`topic`): the notable of their town and its townsfolk (`trade`, and `met`: false for one never spoken with, who has no `id` yet and is named by name or trade), `leads` (people they were sent to, and why), `known` (what they learnt in talk: beasts, ruins, relics, plotters, with where), `talks_left` this year, the conversation in hand (`sitting`: `with`, `exchanges`, `patience`, `they_asked`), the `topics` and the `approaches` |
| `requests` | `taken` (with `asked_by`, `what`, `state`, `reward`, `due` and a `marker`: who or where to go, and, once done, back to the one who asked), `offered` (waiting for an answer), and the `past` ones (fulfilled, failed, void) |
| `spellbook` | for a caster: `known` and `cap`, `mana` and `mana_max` this year, `by_tier`, `best` (the strongest spell of each kind they know: `spell`, `tier`, `effect`, `what`, `on`, `cost`), `boosts`, `beyond_ready`, and the workings `on_you` |
| `around` | the world around them, the matter of their acts ([Acts](#acts)): `people` they know (each with `id`, `name`, `ties` to them, `roles`, `their_opinion_of_you`, `your_opinion_of_them`, `strength_against_yours`, the things they bear), `beasts` and `ruins` near their home, `relics` (the world's great things and where they are), the `market` of their realm, what they `carried`, `towns`, `faiths`, their realm's `council`, their `works`, their `pursuit` (the work or study they are engaged in), their `quarry`, `gold`, `bounty`, `jailed_until`, their best `skills`, their `strength`, `acts_left` this year, and the `acts` with what each takes |

### `results`

What came of each order of the last answer, in order: `{"do", "ok": true, "said"}` or `{"do", "ok": false, "error"}`.
A refused order changed nothing. The exchanges of a conversation held in the turn ([`talk`](#talk)) are among them.

### `talk`

Sent in the middle of a turn, to a program whose answer said `"converse": true`, after a `talk` order that left a
conversation open: the other side has answered, and waits for the program's person to speak again. The program answers
with `speak`. It is sent again after each exchange, until the program takes its leave, the other's patience runs out,
or the program says nothing within `timeout_s` (the conversation then rests where it is; the program is not asked to
converse again that turn, and the silence counts towards pausing its seat). A refused answer (an unknown approach, a
bribe without the gold) is told back in the next `talk`, and the conversation goes on. The year does not run, and
the world is not held, while the program thinks.

| Field | Holds |
|---|---|
| `turn`, `year` | the turn it belongs to; echo `turn` in the answer |
| `exchange` | the exchange it follows; echo it in the answer (an answer naming another exchange is set aside) |
| `with`, `id` | whom the conversation is with |
| `said` | the exchange just had, as the game told it (in an immersive seat, in the second person) |
| `they_asked` | the question they asked and wait to hear answered, as they put it, or null |
| `exchanges`, `exchanges_left` | exchanges so far, and the most that are left (a conversation holds 8) |
| `patience` | `eager`, `willing`, `tiring` or `spent`: how much longer they will talk |

### `death`

Their person died. `{"year", "person", "name", "cause", "next"}`: `next` is `{"id", "name"}` of the heir the seat now
plays, or null when the seat is left empty (the program is then ended). See
[Turns and time](#turns-and-time) for who the heir is.

### `bye`

The world is closing, or the seat was paused, edited or removed. The program should end.

## Messages to the game

### `orders`

The answer to a `turn`:

```json
{"type": "orders", "turn": 7, "orders": [{"do": "deed", "deed": "hunt"}], "say": "We hunt the wyvern.", "sleep": 0}
```

| Field | Holds |
|---|---|
| `turn` | the turn answered (optional; an answer that names an older turn is set aside) |
| `orders` | up to 12 orders (below); an empty list keeps the standing orders |
| `say` | optional: a line for the table, shown on the Agents tab |
| `private` | optional: an entry in the seat's private journal ([below](#the-private-journal)) |
| `sleep` | optional: how many years it is content to let pass before it is asked again (0 to 100); it is asked sooner if something changes for its person |

`converse` (optional, true): the program can hold a conversation there and then: a `talk` order that leaves a
conversation open is followed by [`talk`](#talk) messages, each answered with `speak`. A program that does not say
so has each `talk` order taken as one exchange, as before.

### `speak`

The answer to a `talk` message: the person's next words in the conversation.

```json
{"type": "speak", "turn": 7, "words": "Where does it lair, then?", "about": null, "approach": "probe", "reply": null, "leave": false}
```

| Field | Holds |
|---|---|
| `turn`, `exchange` | as the `talk` message gave them (optional) |
| `words` | what the person says, in their own words: heard and answered ([Talk](#talk-1)) |
| `about`, `approach`, `gold`, `reply` | as in a `talk` order: a topic or a thing named, a speech check, an answer to a request |
| `leave` | true to take their leave (with `words` as the parting words, if any) |
| `private` | optional: an entry in the seat's private journal |

Saying nothing (no `words`, `about` or `reply`) is a leave taken. Each `speak` becomes a `talk` order in the world's
record, so a reopened world replays the conversation word for word.

### `say`

`{"type": "say", "say": "..."}` at any time sets the seat's line on the Agents tab.

## The orders

The person is the seat's own: an order needs no `c`, and cannot name anyone else.

| `do` | Fields | Does |
|---|---|---|
| `deed` | `deed`: one of `rest`, `train`, `hunt`, `delve`, `war`, `guard`, `study`, `serve`, `bounty`, or null | the deed a hero goes to every year, until changed; null lets their guild choose again. Only a hero |
| `road` |  | take up the hero's calling: a grown person who rules nothing |
| `ambition` | `ambition`: `glory`, `wealth`, `knowledge`, `faith`, `power`, `love`, `home` or `vengeance` | the ambition their life turns on, at most once in ten years; it steers what they do of their own accord |
| `policy` | `question`: `relief`, `tax relief`, `thrift`, `forced loans`, `war` or `peace`; `lean`: -1 to 1, or null | as ruler, their own leaning on a question of rule, in place of their house's doctrine, until changed; null goes back to the doctrine. A leaning set before they rule holds once they do |
| `war` | `on`: a realm's id, or its name | as ruler, declare war: it needs contact, no truce or alliance, a grown ruler and a cause (a claim, vengeance, a holy war, something the realm lacks, conquest, or bad blood for a border war) |
| `peace` | `with`: a realm's id, or its name | as ruler, offer peace in a war: a foe that is winning and not weary refuses |
| `journal` | `text` | a line in their own journal (300 characters at most), kept in the world's books |
| `stance` | `stance`: `submit`, `flee` or `fight`, or null | how they answer when the powerful come to kill them (an execution, a purge, the gallows, a deposing, hunters): their strength against the force sent decides whether flight or a fight succeeds ([Deaths and the strong](#deaths-and-the-strong)) |
| `plot` | `on`: true or false | plot against their ruler, or stop. A played person never plots unless they choose to |
| `compose` | `work`: the title; `text`: the full text | write the full text of a finished book or treatise. When a played person finishes a written work, they may compose its content (up to 50,000 characters). The text is kept as the work's body and exported in the library |
| `path` | `path`: one of the three lifestyle paths of their education (for a martial education `Strategy`, `Chivalry` or `Authority`), or null | the path their next lifestyle perks go to, until it is finished; null leaves it to their nature and need (a brave knight to Chivalry, a ruler of doubtful claim to Majesty, a merchant to Commerce). Only a person who has come of age |

## Acts

What a person does with their own hands, beyond the standing orders. A year holds three acts; `rival`, `resign` and
`abandon` cost no time, and a refused act costs none. An act names what it is about by id or by name, as `around` shows
it; a name is found among those the person has most to do with first (kin and friends, their town, their realm). Every
act goes through the world's own rules, and what it does stays done: a friend is a friend in every opinion the world
weighs, a book is copied and read in the towns that keep it, a murder seen is punished by the realm.

| `do` | Fields | Does |
|---|---|---|
| `befriend` | `whom` | seek someone's friendship: it turns on how they see the person already, and on their grace and diplomacy |
| `rival` | `whom` | declare a rivalry (no time) |
| `reconcile` | `whom` | try to end a rivalry |
| `court` | `whom` | court someone both could be drawn to; they may become lovers. A spouse may learn of it |
| `marry` | `whom` | ask someone to marry: neither may have a living spouse; lovers nearly always say yes |
| `gift` | `whom`, `gold` | give gold; they remember it |
| `give` | `thing`, `whom` | give something the person carries |
| `teach` | `whom` | teach someone less skilled: they gain from the teacher's best skills and grow |
| `slander` | `whom` | ill words that cost them renown and their ruler's regard; they may be traced back |
| `duel` | `whom`, `to_the_death` | single combat, if they accept; strength decides it ([Deaths and the strong](#deaths-and-the-strong)) |
| `murder` | `whom` | a killing in secret, through their guard and against their strength; if it is seen, the realm's justice comes for the murderer, and their stance decides how that goes |
| `travel` | `to`: a town | go and live there; a town of another realm makes them its subject, and they give up what they held at the old court. A ruler cannot leave their realm |
| `donate` | `gold`, `town` | gold to a town's people (bread too, in a famine) |
| `build` | `building`, `town` | pay for one of the town's buildings (`mill and granary`, `mine works`, `workshops`, `market hall`, `harbour`, `school`, `housing`, `arcane college`) at twice what a crown pays |
| `fund` | `gold` | gold to the ruler's treasury |
| `petition` | `seat` | ask the ruler for a seat on the council (`marshal`, `steward`, `spymaster`, `court mage`, `loremaster`, `admiral`): their opinion and the person's fitness against the holder's decide it |
| `resign` | `seat` | give a seat up (no time) |
| `seize` | `town` (where they live), `as` | take the town by force and rule it as a new realm (named `as`); the crown that lost it wants it back. Failure brings the crown's men |
| `usurp` | | raise a banner against the ruler: a war for the throne, fought as the world fights its own |
| `write` | `form`, `title`, `about`, `field` | begin a work (`song`, `painting`, `carving`, `tapestry`, `epic`, `chronicle`, `treatise`, `theology`, `philosophy`; a philosophy's `field` is `medicine`, `agronomy`, `astronomy`, `mathematics`, `engineering` or `alchemy`). It takes one to three years; books need writing. Poor work is burned |
| `research` | `aim` | a course of study into the deep workings of their magic: years of it, and then a breakthrough or nothing; a breakthrough deepens their gift and may raise their circle |
| `abandon` | | set aside the work or study (no time) |
| `forge` | | forge a weapon or armour (needs smithing) |
| `enchant` | `thing` | enchant a weapon or armour they carry (needs enchanting) |
| `seek` | `thing`, `how`: `buy`, `steal` or `challenge` | go after a thing of renown: buy it from its bearer, the market or the treasury; steal it (irons if taken); or fight its bearer for it |
| `hunt` | `beast` | a hero goes after this beast each year until it is gone |
| `delve` | `ruin` | a hero goes down into this ruin each year until it is cleared |
| `convert` | `faith` | take up another faith |
| `cast` | `spell`; what it is cast on (`whom`, `town`, `beast`, `thing` or `realm`, as the spell needs; `on` stands for any); `boost`: any of `amplify`, `widen`, `extend`, `silent`, `twin` (with `also`: a second target), `quicken`; | cast a spell the person knows (`you.spellbook`). It costs mana by the square of its tier, multiplied by each boost; a year's mana is set by level, talent and circle. `quicken` takes no time from the year. A working beyond the circles costs years of life, and comes again only after seven years |
| `train` | `calling` | take up a calling the person qualifies for (`you.callings.open`; `not_yet` says what the rest ask): their next levels go to it. Callings are basic (up to 15 levels), advanced (10) or rare (5); racial callings belong to beings from beyond the world, in their line's order |
| `talk` | `whom` (an id, a name, or one of the townsfolk by name or trade: `"the innkeeper"`, `"Maren the fisher"`); `about` (a topic of `you.talk.topics`, or the name of a beast, ruin, thing, person, town or realm; left out, what the words name, or what is most on their mind); `approach` (`ask`, `persuade`, `reason`, `inspire`, `deceive`, `probe`, `intimidate`, `flatter`, `comfort`, `threaten`, `bribe` with `gold`); `words` (your own: heard, see [Talk](#talk-1)); `reply` (`accept`, `decline` or `haggle`, to a request they made); `leave` (true: take your leave of a conversation in hand) | one exchange of a conversation with someone within reach (same town, its townsfolk included; kin, friends and lovers anywhere; the ruler and council of one's own realm). A talk with someone you are not already talking with opens a conversation (one of the year's eight); later ones go on with it and cost nothing, until you take your leave or their patience runs out. The speaker answers in their own voice from the world's facts; an approach is a speech check whose outcome moves their heart and, won, draws out what they know (a beast's lair, a ruin's guardian, a relic's bearer, who plots), which becomes known (`you.talk.known`). What they do not know they send you to someone who would (`you.talk.leads`). They may ask you something back (`you.talk.sitting.they_asked`): answer it in your next words. Someone with a trouble may show it, or ask whether you would hear it: a request (see below). Costs no other act |
| `learn` | `spell` | study a spell of their circle or below that they do not know: of a school they work in, or of any school past the sixth circle |
| `converse` | `whom`, `about` | seek an audience with someone you know and speak with them about a subject; the conversation shapes both your opinions of each other, for good or ill, weighted by diplomacy, shared faith and chance |
| `read_work` | `thing`: the title of a book | read a book or treatise kept in your town or carried by you; you gain from its learning. If the book has composed text, you read its words |
| `persuade` | `whom`, `about` | try to convince someone through eloquence and reason. A **[Diplomacy check]**: your diplomacy + speech skill vs their willpower + level + stubbornness. Success shifts their opinion strongly in your favour and may change their stance. Failure leaves them thinking you tried to manipulate them |
| `intimidate` | `whom`, `about` | try to cow someone through martial prowess and force of personality. An **[Intimidation check]**: your martial + strength + renown vs their willpower + bravery. Success makes them fear you and raises their stress. Failure makes them bolder and lowers their opinion of you |
| `deceive` | `whom`, `about` | try to mislead someone through cunning and social engineering. A **[Deception check]**: your intrigue + speech + deceitful trait vs their willpower + paranoia + cynicism. Success plants a false positive memory. Failure brands you a liar: a severe, long-lasting opinion penalty |
| `inspire` | `whom`, `about` | try to move someone to action through passion and charisma. An **[Inspiration check]**: your diplomacy + renown + gregarious/zealous traits vs their willpower + cynicism + contentment. Success forges a deep bond, lowers their stress, and grants them experience. Failure is mild |

## Talk

A conversation is held over several exchanges (a *sitting*): one `talk` order each, or a `talk` order followed by
[`talk`](#talk)/[`speak`](#speak) messages for a program that converses. Each conversation opened costs one of the
year's eight and is greeted; its later exchanges cost nothing. How long the other will talk is their **patience**, read from how they feel about you, how close you are, their temper, their mood
and their station; rudeness, insults and threats wear it down, courtesy and talk of what is on their mind keep it up.
A sitting holds at most eight exchanges.

**Your words are heard.** What you say (`words`) is read as anyone would read it, by rule and against what the world
holds, never by chance: thanks, apologies, insults, threats, praise, flirting, sympathy, promises and offers of help;
a question; yes or no; your name and where you say you come from; a deed you claim (weighed against the world: a
beast still living was not slain, a realm you do not rule is not yours); and every name in it, looked up among the
living and lately dead, towns, realms, beasts, ruins, things of renown, faiths, books and spells. The speaker reacts to
what you said, then answers about the very thing you named: not the nearest beast but the one you asked after, the town
you asked about, the person you named as they know them. A name they have never heard of, they say so.

**They ask back.** At the end of an exchange they may ask you something: who you are, what brings you, where you come
from, whether you bring news, what you make of their ruler, the war or the faith, whether you would face the beast,
whether you are the one who did a deed the world talks of, or, if they have come to trust you, whether you would hear
their trouble. Answer in your next words; the answer is weighed against their own mind and moves their heart.

**Townsfolk.** Besides the world's named people, every town has its townsfolk (`you.talk.people` with a `trade`): an
innkeeper, a watchman, an acolyte, and as many more as the town's size allows, read from what it has (fishers in a
port, miners where there is a mine, refugees when trouble is near). Talk to one by name or trade; met, they become
one of the world's named people, and live on.

## Requests

People ask for help with real troubles, read from the world: a beast near their town, famine or sickness at home, a
kinsman's killer alive, a rival, an outlaw at large, a lost heirloom in another's hands, a child to teach, someone
dear far off, a war; coin to carry to someone dear, word to bring of them, a rival to make peace with, a debt to
collect, sickness in the family, a bully to stand up to, a skill to learn, a hidden thing to find out (where a beast
lairs, what lies in a ruin, who bears a relic), an offering owed, a name to clear before their lord, a song for their
dead, a child's wedding. Not everyone has one, and a lesser trouble is asked only of friends, kin and those they are
warm to. One who has a trouble may show it (a sign you may notice) or, once they trust you, ask whether you would hear
it. Talk with them about their trouble and they offer a request on terms: `reply` accept, decline or
haggle (a speech check that can raise the reward). A request taken has a deadline and a marker, and the world settles
it: the beast dead, the town fed (by gold or a spell), the killer slain, the words carried, the heirloom given back.
When it is done, talk to the one who asked: they pay what they promised (from their purse, or their realm's if they
rule or sit at court), remember it, tell their friends, and may send you to a friend with a trouble of their own. A
request not done by its deadline fails and is remembered; one whose asker or target is gone is void.

## Turns and time

- **When a seat is asked:** before a year runs, every `every` years (set when the seat is made), and sooner when
  their person's situation changes: a crown won or lost, the road taken, another realm, a spouse lost, an ambition
  reached; for a ruler, a war begun or ended; for a hero, a bad wound. A seat is asked at most once a year.
- **How long it has:** `timeout_s` seconds (120 unless set). An answer that comes later is set aside, and the
  person's standing orders hold that year. A seat that leaves five turns running unanswered is paused.
- **Waiting:** while the table waits for its seats the year does not run. Stop (`Esc`) ends the wait, and the
  standing orders hold.
- **The player at the keyboard** can take a seat too (*who sits there*: you). The run stops when that seat is due,
  and the orders screen opens. Without someone at the keyboard (`ageforge run`) such a seat is passed over.
- **When their person dies** the seat goes on with their heir (whoever took their throne, if of their house; else
  their eldest living child, the grown first; never someone another seat plays), or is emptied, as the seat was set.

## Deaths and the strong

Since rules 27 every deed of killing weighs the victim's strength (the combat rating fights use) against the force
sent: an execution, a purge, a hanging, a deposing, bounty hunters and the gallows of a crushed rising against the
realm's men under arms and its marshal; a plotter's knife, a regent's pillow, the Quiet Hand and a shinobi's needle
against the killer's strength, with surprise; a battle, a sinking flagship or a mission against the field. The chance
of coming through is the strength ratio squared over one more: an ordinary person, a tenth of a crown's force, almost
never does; an equal has an even chance to fight free and a better one to flee; a legend a hundred times the force
nearly always does. A played person answers as their `stance` says; everyone else by temperament (the brave and the
wrathful fight, the craven, the paranoid and the ambitious flee, the rest submit). One who flees goes into exile in
another realm and gives up their seat at court, their duchies and their lordships; a deposed ruler who comes through
keeps their life, not the throne. Age, illness, childbirth, plague, storms and curses are fortune, and fortune is
blind to strength.

## The private journal

An answer may carry `private`: whatever the program writes for itself alone (a model's reasoning, its plans, what it
really thinks). It is never part of the world: it does not enter the chronicle, the books, the person's journal or the
world's record. It is kept beside the world in `agents/<seat>.private.jsonl` (one `{"year", "text"}` a line, 4,000
characters an entry at most), shown on the Agents tab to whoever watches, and given back to the seat each turn
(`private_journal`, the newest eight), so a program can use it as its memory across turns and restarts.

## Immersive seats

A seat set to **immersive** (the seat screen's *What they are told*, or `"immersive": true` in a seat file) is told
only what a person living in the world would know. Everything stays visible to whoever watches: the game's screens,
books and the Agents tab are unchanged.

- **`hello`** carries `immersive: true`, `prompt`, `name`, `year`, and `decisions` (the work, matters of rule and
  hearts, each with a plain-words meaning, and the `deeds`: the acts, a year holding `deeds_a_year` of them). It says nothing of seats, orders or protocols beyond the answer's shape.
- **`turn`** carries, in place of `you`:
  - `dispatch`: the whole turn as prose ("The year is 201. You are Ithriel... In your craft you are beyond any living
    rival... What is said in the realm..."), with their private journal at its foot;
  - `view`: the same facts in words: `standing` ("a master of your craft"), `health`, `wounds`, `purse`, `fame`, `mind`,
    `mood`, `magic` ("your sorcery reaches the tenth circle"), their work, their heart, and for a ruler their realm,
    treasury, claim, wars ("going well for you") and neighbours by name, size, army ("stronger than yours") and feeling;
    and `around`: the people they know ("Eilriel I (your friend; ruler of the High Court of Yseorien; ...): thinks well
    of you; you think well of them; far weaker than you."), the beasts, ruins and towns near them, the world's things
    of renown and where they lie, the market, what they carry, the faiths, their realm's council, their works, their
    undertaking, their gold, and how many undertakings the year still holds;
  - `memories` and `news`, with the bookkeeping taken out: class-and-level tags, scores, the acts of the gods, and the
    lines that say who plays whom;
  - `what_came_of_your_decisions`: the last answer's outcomes, in the second person;
  - `private_journal` and `timeout_s`. No levels, scores, ids or numbers but years, ages and counts of towns.
- **`results`** entries are `{"ok", "told"}`: what came of each decision, told to the one who made it.
- **The answer** is the same `orders` message; name realms, people and places rather than number them (`{"do": "war",
  "on": "the Sylvan Court of Aelloth"}`, `{"do": "court", "whom": "Eilriel I"}`). An act's outcome is told back in the
  second person ("You court Eilriel, who does not return your feeling.").

- **`dialogue_tree`** (in `turn`, when the seat's preset carries one): a dictionary of situations, each holding a list
  of `{"tone", "line"}` entries — how this person tends to speak in each kind of moment. A program should fold the tree
  into voice guidance at the start of play (the first turn that carries one), not paste it as JSON in the dispatch or
  the journal. `claude_agent.py` converts it to prose in the system prompt: "When audience with ruler: your voice is
  oracular, measured — for example: 'Is that so. Then we shall proceed as planned.'" A seat without a tree is unchanged.

`claude_agent.py` plays an immersive seat in the person's own terms: its system prompt says nothing of games or
turns, each turn is the dispatch, and it answers with the person's work, heart, will on matters of rule, war and peace
by name, journal, words, private journal, the deeds of its own hands, and the years to let pass.

## What the world does with orders

Orders are acts on the world, like god mode's, written into the world's record as `["order", act, args]`. Opening a
world replays its record and grows exactly the same world, so programs are not asked again about years already run,
and `ageforge verify` checks a played world as it checks any other. Who plays whom is part of the world (and of its
snapshot); the seats themselves (their programs, prompts and timings) are kept beside the record in `agents.json`.

A world nobody plays grows exactly as it did before seats existed.

## Seating agents

**In the game:** the **Agents** tab. `a` seats someone: name the seat, choose who sits there (a program, or you), pick
a program this folder ships with or type a command, choose who they play, how often they are asked and what happens
when they die, and write the starting prompt. Who they play can be:
- someone grown and alive, at random;
- a newcomer with a random people, realm, calling and origin;
- someone alive, chosen from the list;
- a newcomer designed with god mode's form (or one of its presets).

`o` gives the picked seat's person orders by hand (a player may overrule their agent), `e` edits the seat, `p` pauses
or resumes it, `x` removes it (its person goes back to their own nature), and `Enter` opens its person's page.

**From the command line:** `ageforge run --dir D --years N --agents seats.json`. The file is a list of seats, or an
object holding one under `"seats"`; a seat already at the table (by name) is not seated twice:

```json
{"seats": [
  {"name": "Queen's hand", "command": "python3 /path/to/ageforge/tools/agents/claude_agent.py",
   "prompt": "You are a cautious elven queen. Stay out of wars you cannot win; feed the poor in hard years.",
   "character": "random", "every": 1, "timeout_s": 120, "on_death": "heir"},
  {"name": "Rival", "command": "python3 /path/to/ageforge/tools/agents/random_agent.py", "prompt": "bold",
   "character": "newcomer"},
  {"name": "Chosen", "command": "python3 my_agent.py", "character": 1234},
  {"name": "Designed", "command": "python3 my_agent.py",
   "character": {"name": "Ysolde", "people": 1, "female": true, "age": 120, "realm": 3, "cls": "Wizard", "level": 6,
                 "origin": "temple", "ambition": "knowledge", "hero": true}}
]}
```

`character` is `"random"` (someone grown and alive), `"newcomer"` (a random newcomer), a person's id, or the design
of a newcomer (the arguments of god mode's `create_character`). A design may fix the newcomer's classes, so their
levels are not spread by chance over the second and third classes everyone gains at the thirtieth and thirty-sixth:
`"level": 100, "classes": [["Wizard", 64], ["Archmage", 36]]` (the levels must add up to `level`). Random picks fall the same way for the same world and
file. `prompt` may be `"@file"` to read the prompt from a file (relative to the world's folder).

## The programs in this folder

| Program | Plays |
|---|---|
| `claude_agent.py` | asks Claude each turn. The starting prompt is given to Claude as the player's wishes for the life it plays. Needs `pip install anthropic`, and `ant auth login` or `ANTHROPIC_API_KEY`. Settings: `AGEFORGE_CLAUDE_MODEL` (default `claude-opus-5-5`), `AGEFORGE_CLAUDE_EFFORT` (`low` to `max`, default `medium`), `AGEFORGE_CLAUDE_TURNS` (earlier turns kept in view, default 6). A turn the model declines goes to Anthropic's recommended fallback model; a turn that cannot be answered gives no orders |
| `random_agent.py` | plays at random within the rules, the guild's advice most of the time: for trying the table out. `bold` in its prompt makes it go to war when it can, `meek` never. The shortest complete program: copy it to start your own |
| `voice.py` | the voice of the world's people (below, "The voice"): reads what seats say, and says the replies of the people they talk with. Backends: `--backend sdk` (the default when `pip install anthropic` is done, with `ant auth login` or `ANTHROPIC_API_KEY`), `--backend claude-code` (the Claude Code CLI on this machine, `claude -p`, for a subscription without an API key; it adds the CLI's own context to each call), `--backend echo` (offline: reads by rule and says the world's own lines). Settings: `AGEFORGE_VOICE_MODEL` (default `claude-opus-5-5`), `AGEFORGE_VOICE_READ_MODEL`, `AGEFORGE_VOICE_EFFORT` (default `medium`), `AGEFORGE_VOICE_READ_EFFORT` (default `low`), `AGEFORGE_VOICE_TIMEOUT` (seconds, default 90) |
| `file_relay.py DIR` | hands each turn to whoever lives the life through files in `DIR`: `word-K.txt` (the dispatch) out, `decision-K.json` (the game's answer, or an immersive seat's decision in the person's own terms, translated as `claude_agent.py` does) in. `file_relay.py await DIR K` waits for word K, or for `END.txt` (the end of the life, or of the table). For a long-running agent that is not a program the game can start |

## The voice

A world may have a **voice**: one program, set beside the seats (`voice.json` in the world's folder; the Agents tab, key
`v`), that the game asks to do two things around every talk, and nothing else. It never decides what happens: the world
decides what is said (the facts, the sums, a request and its terms, what is asked back, how long the other will talk),
and the voice only reads and speaks.

1. **Read** the words a played person says to someone, before the talk is done. The reading goes into the talk order
   (`reading`) and is written into the world's record with it, so a replay reads the same words the same way without
   the voice. The world merges it with what its own rules hear: every name in it is looked up in the world's own index
   (a name the world does not hold is kept as unknown), acts are filtered to the known ones, and every field is bounded.
2. **Say** the other's reply, after it is decided, from the plan the world made of it. The world checks what the voice
   said before it is used: every sum in the reply kept, and no other; no name of the world that the reply does not hold
   (found by the world's own index); the question asked back still asked; a speakable length; no word of a later age,
   and no parody of an old one. A voicing that passes is told to the seat and written into the record as
   `["voice", {...}]` after the order; a replay passes over it, for the world is the same with it or without it. A
   voicing that fails, or a voice that is off, slow or silent, leaves the world's own words to be said.

JSON lines on its input and output, as a seat's; its error stream goes to `agents/voice.log`. One request at a time.

| The game sends | The voice answers |
|---|---|
| `{"type": "hello", "protocol": 1, "role": "voice"}` | `{"type": "ready", "backend": "...", "model": "..."}`, within 30 seconds |
| `{"type": "read", "id": 7, "context": {...}, "words": "..."}` | `{"type": "reading", "id": 7, "reading": {...}}` |
| `{"type": "voice", "id": 8, "plan": {...}}` | `{"type": "voiced", "id": 8, "speech": "...", "gesture": "..."}` |
| `{"type": "bye"}` | nothing: it ends |

Anything it cannot do it answers `{"type": "error", "id": N, "error": "why"}`. An answer to another id is set aside.

**The read context:** `said_by` (`name`: the one whose words they are), `said_to` (`name`, `trade`, `station`: the one
who hears them), `place` (the town where they are said), `last_line` (what the one who hears them said last in this
sitting), `open_question` (a question of theirs that waits for an
answer), `thread` (`topic`, `focus`, `request`: what the talk is of), `candidates` (the names in play, for "he" or "it"),
and `acts` (the acts a reading may name).

**The reading** (every field may be left out):

| Field | Holds |
|---|---|
| `gist` | one plain sentence: what the words do or ask |
| `acts` | of greet, farewell, thanks, apology, insult, threat, praise, flirt, condolence, promise, offer, whoami, howfare, name, origin, boast |
| `question` | whether the words ask something |
| `yes` | `"yes"`, `"no"` or `"none"`: a plain answer to the open question |
| `names` | the names in the words, as written |
| `refers_to` | the one of `candidates` that "he", "it" or "there" means |
| `given_name`, `from` | the name they give as their own; where they say they come from |
| `new_here` | they say they are a stranger here, or newly come |
| `claims` | `{about, says}`: what they assert of a thing named; `says` is dead, alive, war, peace, ruler or slain (a deed of theirs) |
| `tone`, `lean` | -1, 0 or 1: rude to courteous; against to for the matter asked |
| `continues` | the words only ask the other to go on |
| `stance` | how the words stand to the other's last line: accepts, disputes, doubts, mocks, echoes, evades or none |
| `appeals` | what an argument leans on: kin, faith, coin, honour, safety, home, realm, ruler, grievance, duty |
| `irony` | the words mean the opposite of what they say |

Words in parentheses or between asterisks are the speaker's own claims, never events: "(hands over the gold)" hands
nothing over. An echo of the other's own words as a question goes on with what the talk is of.

**The plan:** `speaker` (name, sex, age, trade, traits, home, realm, station, and `as_the_world_reads_them`: every
condition the world's grammar reads on them, such as mood, station, faith and how they stand to the listener),
`listener` (name, sex, `known_as`, `opinion`, `local`, `met_before`), `memories` (what the speaker remembers of the
listener, the weightiest first), `place` (town, realm, season), `sitting` (`exchange`, `patience`, `over`, `thread`,
`open_question`), `heard` (`words`, `gist`, `acts`, `named`, `question`), `beats` (the reply in order: each `{role,
kind, text}`, where role is `narr` (a gesture), `player` (their words), `speaker` (a line of the reply, with the
grammar's own words as a draft) or `note` (the world's own word, never spoken)), `draft` (the reply's lines in the
world's own words), `keep` (`numbers` to say as written, `names`, and the `question` asked back) and `names_allowed`.

The beats' kinds say what each line does: `react.*` (what was said, taken), `repair.*` and `news.*` (a correction, or
news), `answer.*`, `topic.*` and `reveal.*` (the matter), `need.*` and `terms` (a request and its terms), `ask.*` (a
question asked back), `farewell` and `end` (the talk closing). A voice says them in that order, in one breath, in the
speaker's own way: what answers the listener first, then the one matter, then the question or the request last.

