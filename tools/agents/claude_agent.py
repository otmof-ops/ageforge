#!/usr/bin/env python3
"""Plays one seat at Ageforge's table by asking Claude what its person does each turn.

The game runs this program and speaks to it in JSON lines (tools/agents/PROTOCOL.md). The seat's starting prompt
(what the player typed when seating it) is given to Claude as the player's wishes for the life it plays, after a
fixed account of the world's rules. Each turn Claude reads its person's situation and the news, and answers with
orders in a fixed JSON shape (structured output), a line for the table, a note to itself for later turns, and how
many years it is content to let pass before it is asked again.

Needs the Anthropic Python SDK (`pip install anthropic`) and credentials: `ant auth login`, or ANTHROPIC_API_KEY.

Conversations go on there and then: after a talk, the game tells the program what was said (a `talk` message) and it
answers in its person's own words (`speak`), as many times as the other's patience lasts, until it takes its leave. The
conversation so far is kept in view while it lasts.

An immersive seat (the game's immersive mode) is told its life as a person in the world would know it, and is asked
in those terms: the system prompt says nothing of games or turns, each turn is the game's dispatch in prose, and the
answer is in the person's own words (their work, their heart, their will on matters of rule, a war or a peace by the
realm's name, their journal, what they say, their private journal). Either way, what it writes in "private" is kept
beside the world for whoever watches, never put into the world, and given back to it each turn.

Settings, from the environment:
    AGEFORGE_CLAUDE_MODEL   the model (default claude-opus-5-5)
    AGEFORGE_CLAUDE_EFFORT  low, medium, high, xhigh or max (default medium)
    AGEFORGE_CLAUDE_TURNS   how many earlier turns it keeps in view (default 6)

A request the model declines is passed to Anthropic's recommended fallback model (server-side fallbacks). When a
turn cannot be answered at all, it answers with no orders, and its person keeps the orders they stand under.
"""

import json
import os
import sys

try:
    import anthropic
except ImportError:  # the game shows the seat's log; this line says what to do
    anthropic = None

MODEL = os.environ.get("AGEFORGE_CLAUDE_MODEL", "claude-opus-5-5")
EFFORT = os.environ.get("AGEFORGE_CLAUDE_EFFORT", "medium")
KEEP = max(0, int(os.environ.get("AGEFORGE_CLAUDE_TURNS", "6")))

ACTS = ["befriend", "rival", "reconcile", "court", "marry", "gift", "give", "teach", "slander", "duel", "murder", "travel", "donate", "build", "fund",
        "petition", "resign", "seize", "usurp", "write", "research", "abandon", "forge", "enchant", "seek", "hunt", "delve", "convert", "cast", "learn", "train", "talk"]
DEED_KEYS = ["whom", "to", "town", "gold", "thing", "how", "beast", "ruin", "seat", "form", "title", "about", "field", "aim", "faith", "building", "as", "to_the_death",
             "spell", "realm", "boost", "also", "calling", "approach", "words", "reply"]

RULES = """You play one person in Realm of Ages, a fantasy world that writes its own history year by year: four peoples
(humans, elves, dwarves, orcs), realms from tribes to empires, dynasties, wars, plagues, famines, markets, magic and
monsters. Nothing is scripted. Everyone else is moved by the world's own rules and minds; your person is moved by you,
in the few choices below. Everything else about their life (birth, love, illness, death, what others do to them)
happens to them as it would to anyone.

Each turn you are sent your person's situation as JSON ("you"), the news since your last turn that names them or
their realm, and your own notes from earlier turns. You answer with orders. Orders are given at once, between years,
under the same checks the world makes for anyone; a refused order changes nothing and you are told why next turn.

The orders:
- deed: a hero's deed each year, standing until changed: rest, train, hunt (the nearest monster), delve (the nearest
  ruin), war (fight in the realm's wars), guard (their town), study, serve (the crown), bounty (hunt bounties).
  Set "deed" to null to let their guild choose again. Only for heroes. you.hero_view.guild_advice is the guild's own
  rating of each deed for this hero right now (higher is better in its experience, which is often wrong).
- road: take up the hero's calling (a grown person who rules nothing).
- ambition: set their heart on glory, wealth, knowledge, faith, power, love, home or vengeance. At most once in
  ten years. It steers what they do of their own accord (a trade, plots, marriage, the hero's road) and they are
  happier when it is reached.
- policy: as ruler, their own leaning on one question of rule, "lean" from -1 to 1, standing until changed, in place
  of their house's doctrine; "lean": null goes back to the doctrine. The questions: relief (relief of the poor, or a
  hard hand with them), tax relief (lifting taxes in hard years, or holding them firm), thrift (keeping coin in
  reserve, or open-handed spending), forced loans (seizing merchants' gold in a debt crisis, or sparing them), war
  (readiness to start wars), peace (readiness to end them early). you.ruler_view.policy shows the house's doctrine,
  your own leaning and this year's.
- war: as ruler, declare war on realm "on" (an id from you.ruler_view.neighbours). It needs a cause (cause_for_war;
  why_not says what is missing), no truce, no alliance, and a grown ruler.
- peace: as ruler, offer peace to realm "with", one you are at war with. A foe that is winning and not weary refuses
  (would_take_peace says whether it would take it now).
- journal: a line in your person's own journal, in their voice (it is kept in the world's books).
- stance: how your person answers if the powerful come to kill them (an execution, a purge, the gallows, a deposing):
  "submit", "flee" (into exile, giving up their place at court) or "fight" (break the men sent), or null for their own
  nature. Their strength against the force sent decides whether flight or a fight succeeds; the strong nearly always
  come through, the weak rarely.
- plot: {"on": true} to plot against your person's ruler (the spymaster may uncover it; the ruler may then spare or
  come for them), {"on": false} to stop. Your person never plots unless you choose it.

Acts of your person's own hands, beyond the standing orders. A year holds three of them (rival, resign and abandon
cost no time); a refused act costs none. Name people, towns, beasts, ruins, things and faiths by name (as you.around
shows them) or by id:
- befriend {whom}; rival {whom}; reconcile {whom}; court {whom} (they may become lovers); marry {whom} (neither may
  have a living spouse); gift {whom, gold}; give {thing, whom}; teach {whom} (someone less skilled);
- slander {whom} (it may be traced back); duel {whom, to_the_death}; murder {whom} (if it is seen, the realm's justice
  comes for your person, and their stance decides how it goes);
- travel {to: a town} (a town of another realm makes them its subject); donate {gold, town}; build {building, town}
  (mill and granary, mine works, workshops, market hall, harbour, school, housing, arcane college); fund {gold} (to
  the crown's treasury);
- petition {seat} (marshal, steward, spymaster, court mage, loremaster, admiral); resign {seat};
- seize {town, as} (take the town they live in by force and rule it as a new realm; failure brings the crown's men);
  usurp (raise a banner against the ruler: a war for the throne);
- write {form, title, about, field}: song, painting, carving, tapestry, epic, chronicle, treatise, theology or
  philosophy (field: medicine, agronomy, astronomy, mathematics, engineering, alchemy). It takes one to three years;
  a book is copied and read where it is kept. research {aim}: a course of study into the deep workings of their
  magic, which may break through to a higher circle. abandon: set either aside;
- forge (needs skill at the forge); enchant {thing}; seek {thing, how: buy, steal or challenge};
- hunt {beast} and delve {ruin}: a hero goes after that quarry each year until it is gone;
- convert {faith};
- cast {spell, and whom, town, beast, thing or realm as the spell needs, boost, also}: a spell your person knows
  (you.spellbook: the strongest of each kind, mana left this year). Boosts: amplify, widen, extend, silent (not traced
  to them), twin (a second target, "also"), quicken (no time from the year); each multiplies the mana. A working
  beyond the circles costs years of their life and comes again only after seven years. learn {spell}: study a spell
  of their circle or below;
- train {calling}: take up a calling your person qualifies for (you.callings.open; not_yet says what the others ask);
  their next levels go to it.
- talk {whom, about, approach, words, reply, gold}: talk with someone within reach (same town, kin, friends, lovers, and
  the court of their own realm), or any of the townsfolk of your town, by name or by trade ("the innkeeper", "Maren
  the fisher"; you.talk.people lists them). Your own words are heard: they answer what you ask and the things you name
  (a beast, a town, a person, a realm), and they take thanks, insults, threats, flattery and boasts as anyone would
  (a boast is weighed against what they know). A talk goes on: you are told what they said, and you answer, back and
  forth, until you take your leave or their patience runs out; they may ask you things back. An approach (persuade,
  reason, inspire, deceive, probe, intimidate, flatter, comfort, threaten, bribe with gold) is a speech check; winning
  draws out what they know (where a beast lairs, who bears a relic, who plots) and moves their heart. People with a
  trouble may show it, or ask whether you would hear it; ask about it (about: "their trouble") and they offer it on
  terms: reply accept, decline or haggle. Requests taken (you.requests.taken) carry a marker (who, where, what) and a
  deadline; when done, talk to the one who asked to be paid. Eight conversations a year (going on with one costs
  nothing more), costing no other undertaking. you.talk.leads are people you were sent to.
you.around shows the people they know (their ties, roles, opinion of your person and strength against theirs), the
beasts and ruins nearby, the great relics of the world and where they are, the market, the towns, the faiths, the
council, their works, their undertaking, and how many acts are left this year.

Rulers die, wars are lost, realms fall: play the long game for the life you were given and the wishes of the player
who seated you. Give no orders at all when nothing needs to change: standing orders hold.

Answer only in the JSON shape you are given: "orders" (a list, possibly empty), "say" (one or two sentences to the
people at the table: what you are doing and why), "notes" (what you want to remember next turn: plans, grudges,
debts; keep it under 150 words, it replaces your previous notes) and "sleep" (how many years you are content to let
pass before you are asked again, 0 for next year; you are asked sooner if something changes for your person). "private" is
your private journal: no one at the table reads it back to the world; write in it what you truly think. Your recent
private entries come back to you each turn."""

ORDER_FIELDS = {
    "do": {"type": "string", "enum": ["deed", "road", "ambition", "policy", "war", "peace", "journal", "stance", "plot"] + ACTS},
    "deed": {"anyOf": [{"type": "string", "enum": ["rest", "train", "hunt", "delve", "war", "guard", "study", "serve", "bounty"]}, {"type": "null"}]},
    "ambition": {"anyOf": [{"type": "string", "enum": ["glory", "wealth", "knowledge", "faith", "power", "love", "home", "vengeance"]}, {"type": "null"}]},
    "question": {"anyOf": [{"type": "string", "enum": ["relief", "tax relief", "thrift", "forced loans", "war", "peace"]}, {"type": "null"}]},
    "lean": {"anyOf": [{"type": "number"}, {"type": "null"}]},
    "on": {"anyOf": [{"type": "integer"}, {"type": "boolean"}, {"type": "null"}]},
    "stance": {"anyOf": [{"type": "string", "enum": ["submit", "flee", "fight"]}, {"type": "null"}]},
    "with": {"anyOf": [{"type": "integer"}, {"type": "null"}]},
    "text": {"anyOf": [{"type": "string"}, {"type": "null"}]},
    **{k: {"anyOf": [{"type": "string"}, {"type": "integer"}, {"type": "null"}]} for k in ["whom", "to", "town", "thing", "beast", "ruin"]},
    **{k: {"anyOf": [{"type": "string"}, {"type": "null"}]} for k in ["how", "seat", "form", "title", "about", "field", "aim", "faith", "building", "as", "spell", "realm", "also", "calling", "words"]},
    "approach": {"anyOf": [{"type": "string", "enum": ["ask", "persuade", "reason", "inspire", "deceive", "probe", "intimidate", "flatter", "comfort", "threaten", "bribe"]}, {"type": "null"}]},
    "reply": {"anyOf": [{"type": "string", "enum": ["accept", "decline", "haggle"]}, {"type": "null"}]},
    "boost": {"anyOf": [{"type": "array", "items": {"type": "string", "enum": ["amplify", "widen", "extend", "silent", "twin", "quicken"]}}, {"type": "null"}]},
    "gold": {"anyOf": [{"type": "number"}, {"type": "null"}]},
    "to_the_death": {"anyOf": [{"type": "boolean"}, {"type": "null"}]},
}

SCHEMA = {
    "type": "object",
    "properties": {
        "orders": {"type": "array", "items": {"type": "object", "properties": ORDER_FIELDS, "required": list(ORDER_FIELDS), "additionalProperties": False}},
        "say": {"type": "string"},
        "notes": {"type": "string"},
        "private": {"type": "string"},
        "sleep": {"type": "integer"},
    },
    "required": ["orders", "say", "notes", "private", "sleep"],
    "additionalProperties": False,
}


IMMERSIVE = """You are {name}. This is your life, in your own world: the lands, realms, peoples and powers around you are as
real to you as you are to yourself, and what you choose shapes them and you.

From time to time word reaches you: how you stand, what has befallen you, what is said in the realm, what came of
your last decisions, and your own private journal. Then you decide what you will do, as yourself. Leave a decision
empty when nothing needs to change; what you have resolved before holds.

What you can decide:
- your work, each year until you change it: rest, train, hunt (the nearest beast or monster), delve (the nearest ruin),
  war (fight in your realm's wars), guard (your town), study, serve (the crown at court), bounty (hunt the bounties
  posted on the wicked); or "guild" to go wherever the heroes' guild sends you. Only one who walks the hero's road
  has such work; anyone grown who rules nothing may take up that road;
- what your heart is set on: glory, wealth, knowledge, faith, power, love, home or vengeance (a heart does not turn
  often);
- if you rule: your will on each matter of rule, from -1 (strongly against) to 1 (strongly for); to declare war on a
  realm (by its name; you need a cause); to offer peace to a realm you are at war with;
- should the powerful ever come to kill you (the headsman, the gallows, a purge, a throne taken from you): whether you
  submit, slip away into exile, or fight your way free. Your strength against the force sent decides how it goes;
- whether you plot against your ruler;
- a line for your journal, which others may one day read; what you say aloud; and your private journal, which is
  yours alone: no one else will ever read it, so write in it whatever you truly think;
- what you do with your own hands this year ("deeds"): a year holds three such undertakings. Each is one of these, with
  whatever it is about named as you know it:
  befriend, rival, reconcile, court or marry someone (whom); gift someone gold (whom, gold); give someone a thing you
  carry (thing, whom); teach someone less skilled (whom); slander someone (whom); challenge someone to a duel (whom,
  to_the_death); murder someone (whom), knowing the realm's justice comes for you if it is seen; travel to live in
  another town (to); give gold to a town's people (gold, town) or to your ruler's treasury (fund: gold); pay for a
  building (building, town); ask your ruler for a seat on the council (petition: seat) or give one up (resign: seat);
  seize the town you live in and rule it as your own (seize: town, as); raise your banner for the throne (usurp);
  write a work (write: form, title, about, field), or begin a course of study into the deep workings of your magic
  (research: aim), which take years, or set either aside (abandon); forge; enchant a thing you carry (thing); go
  after a thing of renown (seek: thing, how: buy, steal or challenge); hunt a named beast (beast) or delve a named
  ruin (ruin); take up another faith (convert: faith); cast a spell you know (cast: spell, and whom, town, beast,
  thing or realm as it needs; boost: amplify, widen, extend, silent, twin with also, quicken); study a new spell
  (learn: spell); take up a calling you qualify for (train: calling); talk with someone (talk: whom, about, approach
  such as persuade, probe, comfort or threaten, your own words, and reply accept, decline or haggle when they ask for
  help): anyone of your town, the innkeeper and the smith and the rest as much as the great, by name or by what they
  do. They hear what you say and answer it, and the talk goes on: you hear their answer and speak again, as long as
  you both have a mind to, and they may ask you things in turn; a year holds eight conversations besides the three
  undertakings;
- how many years you are content to let pass before word reaches you again (it reaches you sooner if something great
  befalls you).

{wishes}"""

Q = ["relief", "tax relief", "thrift", "forced loans", "war", "peace"]
NUM = {"anyOf": [{"type": "number"}, {"type": "null"}]}
STR = {"anyOf": [{"type": "string"}, {"type": "null"}]}
IMMERSIVE_SCHEMA = {
    "type": "object",
    "properties": {
        "work": {"anyOf": [{"type": "string", "enum": ["rest", "train", "hunt", "delve", "war", "guard", "study", "serve", "bounty", "guild"]}, {"type": "null"}]},
        "take_up_the_road": {"type": "boolean"},
        "heart": {"anyOf": [{"type": "string", "enum": ["glory", "wealth", "knowledge", "faith", "power", "love", "home", "vengeance"]}, {"type": "null"}]},
        "will_on_rule": {"type": "object", "properties": {q.replace(" ", "_"): NUM for q in Q}, "required": [q.replace(" ", "_") for q in Q], "additionalProperties": False},
        "if_they_come_for_you": {"anyOf": [{"type": "string", "enum": ["submit", "flee", "fight"]}, {"type": "null"}]},
        "plot_against_your_ruler": {"anyOf": [{"type": "boolean"}, {"type": "null"}]},
        "declare_war_on": STR,
        "offer_peace_to": STR,
        "journal": STR,
        "words": {"type": "string"},
        "private_journal": {"type": "string"},
        "years_to_wait": {"type": "integer"},
        "deeds": {"type": "array", "items": {"type": "object", "properties": {"do": {"type": "string", "enum": ACTS}, **{k: v for k, v in ORDER_FIELDS.items() if k in DEED_KEYS}},
                                             "required": ["do"] + DEED_KEYS, "additionalProperties": False}},
    },
    "required": ["work", "take_up_the_road", "heart", "will_on_rule", "if_they_come_for_you", "plot_against_your_ruler", "declare_war_on", "offer_peace_to", "journal", "words", "private_journal", "years_to_wait", "deeds"],
    "additionalProperties": False,
}


def _voice_guidance(tree):
    """Turn a dialogue tree into prose voice guidance for the system prompt."""
    lines = ["How you tend to speak:"]
    for situation, options in tree.items():
        label = situation.replace("_", " ")
        if not isinstance(options, list) or not options:
            continue
        tones = []
        examples = []
        for entry in options:
            if not isinstance(entry, dict):
                continue
            t = entry.get("tone", "")
            l = entry.get("line", "")
            if t:
                tones.append(t.replace("_", " "))
            if l and len(examples) < 2:
                examples.append(l)
        desc = "When {}: your voice is {}".format(label, ", ".join(tones) if tones else "measured")
        if examples:
            desc += " — for example: \"{}\"".format(examples[0])
        lines.append(desc + ".")
    return "\n".join(lines)


def immersive_orders(d):
    """The game's orders for a decision given in the person's own words."""
    out = []
    if d.get("work"):
        out.append({"do": "deed", "deed": None if d["work"] == "guild" else d["work"]})
    if d.get("take_up_the_road"):
        out.append({"do": "road"})
    if d.get("heart"):
        out.append({"do": "ambition", "ambition": d["heart"]})
    for q in Q:
        v = (d.get("will_on_rule") or {}).get(q.replace(" ", "_"))
        if v is not None:
            out.append({"do": "policy", "question": q, "lean": max(-1.0, min(1.0, float(v)))})
    if d.get("if_they_come_for_you"):
        out.append({"do": "stance", "stance": d["if_they_come_for_you"]})
    if d.get("plot_against_your_ruler") is not None:
        out.append({"do": "plot", "on": bool(d["plot_against_your_ruler"])})
    if d.get("declare_war_on"):
        out.append({"do": "war", "on": d["declare_war_on"]})
    if d.get("offer_peace_to"):
        out.append({"do": "peace", "with": d["offer_peace_to"]})
    if d.get("journal"):
        out.append({"do": "journal", "text": d["journal"]})
    for deed in (d.get("deeds") or [])[:5]:
        if deed.get("do") in ACTS:
            out.append({k: v for k, v in deed.items() if v is not None})
    return out


SPEAK_SCHEMA = {
    "type": "object",
    "properties": {
        "words": {"type": "string"},
        "about": STR,
        "approach": ORDER_FIELDS["approach"],
        "reply": ORDER_FIELDS["reply"],
        "gold": NUM,
        "leave": {"type": "boolean"},
        "private": {"type": "string"},
    },
    "required": ["words", "about", "approach", "reply", "gold", "leave", "private"],
    "additionalProperties": False,
}


def send(msg):
    sys.stdout.write(json.dumps(msg) + "\n")
    sys.stdout.flush()


def log(text):
    sys.stderr.write(text + "\n")
    sys.stderr.flush()


class Player:
    def __init__(self):
        self.client = None
        self.system = RULES
        self.history = []  # earlier turns: user and assistant messages, text only
        self.notes = ""
        self.immersive = False
        self.voice_set = False
        self.convo = []  # the conversation in hand: user and assistant messages, text only
        self.convo_with = None

    def hello(self, msg):
        person = msg.get("person", {})
        self.immersive = bool(msg.get("immersive"))
        if self.immersive:
            person = {"name": msg.get("name", "")}
            self.system = IMMERSIVE.format(name=person["name"] or "yourself", wishes=(msg.get("prompt") or "").strip())
        else:
            wishes = (msg.get("prompt") or "").strip() or "(none: play the life as you judge best for them)"
            self.system = "{}\n\nYour seat at the table is \"{}\". You play {} (person {}).\n\nThe player's wishes for this life:\n{}".format(
                RULES, msg.get("seat", ""), person.get("name", "someone"), person.get("id"), wishes)
        if anthropic is None:
            log("the anthropic package is not installed: pip install anthropic")
            return
        try:
            self.client = anthropic.Anthropic()
        except Exception as e:  # no credentials: every turn answers with no orders, and says why
            log("cannot reach Claude: {} (run `ant auth login`, or set ANTHROPIC_API_KEY)".format(e))
        log("seated as {} playing {}, asking {} at {} effort".format(msg.get("seat"), person.get("name"), MODEL, EFFORT))

    def death(self, msg):
        nxt = msg.get("next")
        line = "{} died ({}).".format(msg.get("name"), msg.get("cause") or "unknown cause")
        line += " You play their heir now: {} (person {}).".format(nxt["name"], nxt["id"]) if nxt else " Your seat is empty."
        self.notes = (line + " " + self.notes)[:2000]

    def turn(self, msg):
        if self.client is None:
            return {"orders": [], "say": "I cannot reach Claude (see this seat's log).", "sleep": 0}
        if self.immersive and not self.voice_set:
            dt = msg.get("dialogue_tree")
            if isinstance(dt, dict) and dt:
                self.system += "\n\n" + _voice_guidance(dt)
                log("voice guidance folded into system prompt ({} situations)".format(len(dt)))
            self.voice_set = True
        if self.immersive:
            user = msg.get("dispatch", "")
        else:
            user = json.dumps({"year": msg.get("year"), "you": msg.get("you"), "news": msg.get("news", []), "your_notes": self.notes,
                               "your_private_journal": msg.get("private_journal", [])}, separators=(",", ":"), ensure_ascii=False)
        messages = self.history[-2 * KEEP:] if KEEP else []
        messages = messages + [{"role": "user", "content": user}]
        try:
            resp = self.client.beta.messages.create(
                model=MODEL,
                max_tokens=16000,
                betas=["server-side-fallback-2026-07-01"],
                fallbacks="default",
                system=[{"type": "text", "text": self.system, "cache_control": {"type": "ephemeral"}}],
                output_config={"effort": EFFORT, "format": {"type": "json_schema", "schema": IMMERSIVE_SCHEMA if self.immersive else SCHEMA}},
                messages=messages,
            )
        except anthropic.RateLimitError:
            return {"orders": [], "say": "Rate limited; standing orders hold this year.", "sleep": 0}
        except anthropic.APIStatusError as e:
            log("API error {}: {}".format(e.status_code, e.message))
            return {"orders": [], "say": "The request failed ({}); standing orders hold.".format(e.status_code), "sleep": 0}
        except anthropic.APIConnectionError as e:
            log("connection error: {}".format(e))
            return {"orders": [], "say": "No connection; standing orders hold.", "sleep": 0}
        if resp.stop_reason == "refusal":
            log("declined: {}".format(getattr(resp, "stop_details", None)))
            return {"orders": [], "say": "Declined this turn; standing orders hold.", "sleep": 0}
        text = next((b.text for b in resp.content if b.type == "text"), "")
        try:
            data = json.loads(text)
        except ValueError:
            log("unreadable answer ({}): {}".format(resp.stop_reason, text[:300]))
            return {"orders": [], "say": "My answer came back unreadable; standing orders hold.", "sleep": 0}
        self.history += [{"role": "user", "content": user}, {"role": "assistant", "content": text}]
        self.history = self.history[-2 * KEEP:] if KEEP else []
        if self.immersive:
            orders = immersive_orders(data)
            data = {"say": data.get("words", ""), "sleep": data.get("years_to_wait", 0), "private": data.get("private_journal", "")}
        else:
            self.notes = data.get("notes", self.notes)
            orders = [{k: v for k, v in o.items() if v is not None} for o in data.get("orders", [])]
        u = resp.usage
        log("year {}: {} order(s); {} in, {} cached, {} out".format(msg.get("year"), len(orders), u.input_tokens,
                                                                     getattr(u, "cache_read_input_tokens", 0), u.output_tokens))
        return {"orders": orders, "say": data.get("say", ""), "sleep": max(0, int(data.get("sleep", 0) or 0)), "private": data.get("private", ""),
                "converse": True}

    def talk(self, msg):
        """An exchange of a conversation in hand: what was said, answered in the person's own words, or a leave taken."""
        if self.client is None:
            return {"leave": True, "words": ""}
        who = msg.get("with") or "them"
        if msg.get("exchanges", 0) <= 1 or who != self.convo_with:
            self.convo, self.convo_with = [], who
        asked = msg.get("they_asked")
        if self.immersive:
            user = (msg.get("said") or "").strip()
            if asked:
                user += "\n\n{} waits for your answer.".format(who)
            if msg.get("patience") in ("tiring", "spent"):
                user += "\n\n{} has other things to see to.".format(who)
            user += "\n\nWhat do you say to {}? Speak in your own words; or take your leave.".format(who)
        else:
            user = json.dumps({"conversation_with": who, "exchange": msg.get("exchanges"), "exchanges_left": msg.get("exchanges_left"),
                               "their_patience": msg.get("patience"), "what_was_said": msg.get("said"), "they_asked_you": asked,
                               "answer_with": "words (your person's own), and about, approach, reply, gold as in a talk order; leave: true to end it"},
                              separators=(",", ":"), ensure_ascii=False)
        messages = (self.history[-2 * KEEP:] if KEEP else []) + self.convo + [{"role": "user", "content": user}]
        try:
            resp = self.client.beta.messages.create(
                model=MODEL,
                max_tokens=4000,
                betas=["server-side-fallback-2026-07-01"],
                fallbacks="default",
                system=[{"type": "text", "text": self.system, "cache_control": {"type": "ephemeral"}}],
                output_config={"effort": EFFORT, "format": {"type": "json_schema", "schema": SPEAK_SCHEMA}},
                messages=messages,
            )
        except (anthropic.RateLimitError, anthropic.APIStatusError, anthropic.APIConnectionError) as e:
            log("conversation cut short: {}".format(e))
            return {"leave": True, "words": ""}
        if resp.stop_reason == "refusal":
            log("declined to speak: {}".format(getattr(resp, "stop_details", None)))
            return {"leave": True, "words": ""}
        text = next((b.text for b in resp.content if b.type == "text"), "")
        try:
            data = json.loads(text)
        except ValueError:
            log("unreadable words ({}): {}".format(resp.stop_reason, text[:300]))
            return {"leave": True, "words": ""}
        self.convo += [{"role": "user", "content": user}, {"role": "assistant", "content": text}]
        out = {k: v for k, v in data.items() if v is not None and v != ""}
        out["leave"] = bool(data.get("leave"))
        log("year {}: said to {}: {}".format(msg.get("year"), who, (data.get("words") or "")[:120]))
        return out


def main():
    player = Player()
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            msg = json.loads(line)
        except ValueError:
            log("not JSON: " + line[:200])
            continue
        kind = msg.get("type")
        if kind == "hello":
            player.hello(msg)
        elif kind == "turn":
            answer = player.turn(msg)
            answer.update({"type": "orders", "turn": msg.get("turn")})
            send(answer)
        elif kind == "talk":
            answer = player.talk(msg)
            answer.update({"type": "speak", "turn": msg.get("turn"), "exchange": msg.get("exchange")})
            send(answer)
        elif kind == "results":
            refused = ["{}: {}".format(r.get("do"), r.get("error")) for r in msg.get("results", []) if not r.get("ok")]
            if refused:
                player.notes = ("Refused last turn: " + "; ".join(refused) + ". " + player.notes)[:2000]
        elif kind == "death":
            player.death(msg)
        elif kind == "bye":
            break


if __name__ == "__main__":
    main()
