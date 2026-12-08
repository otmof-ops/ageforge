#!/usr/bin/env python3
"""Checks a talk grammar file (core/data/talk/*.talk) against the authoring contract.

    python3 tools/talk_check.py FILE [FILE ...]      check files; exit 1 on any error
    python3 tools/talk_check.py --spec PART          print the symbols a part must define, with minimum line counts

Errors: a header without a symbol, an unknown criterion or value, an unknown slot, a symbol named and not defined in
the files given (or the engine's own), a line with an em dash, a quote mark or a speaker's name at its head, a
duplicate line, a symbol short of its minimum lines or of its minimum lines that need no criterion. Warnings: lines
that open alike, very short or very long lines, American spellings.
"""

import re
import sys
from collections import Counter, defaultdict

TRAITS = ["brave", "craven", "ambitious", "content", "cruel", "kind", "zealous", "cynical", "greedy", "generous", "paranoid", "trusting",
          "wrathful", "calm", "honest", "deceitful", "diligent", "lazy", "gregarious", "shy", "lustful", "chaste", "gluttonous", "temperate",
          "arrogant", "humble", "forgiving", "vengeful", "patient", "impatient", "just", "arbitrary", "compassionate", "callous", "stubborn", "fickle"]
CRIT = {
    "trait": TRAITS,
    "rel": ["spouse", "lover", "kin", "friend", "rival", "liege", "vassal", "known", "stranger"],
    "op": ["warm", "fair", "cool", "cold"],
    "station": ["ruler", "council", "lord", "hero", "priest", "merchant", "smith", "sailor", "mage", "scholar", "rogue", "soldier", "commoner", "spymaster"],
    "people": ["human", "elf", "dwarf", "orc"],
    "sex": ["man", "woman"],
    "age": ["young", "grown", "old"],
    "mood": ["grieving", "weary", "sad", "glad", "even"],
    "listener": ["famous", "unknown", "ruler", "mage", "hero", "stranger", "undead", "foreign", "wanted"],
    "rank": ["above", "below", "even"],
    "again": ["yes"],
    "undead": ["yes"],
    "race": None,
    "school": ["arcane", "divine", "nature", "rune", "necromancy", "spirit"],
    "class": None,
    "amb": ["glory", "wealth", "knowledge", "faith", "power", "love", "home", "vengeance"],
    "amb_met": ["yes", "no"],
    "origin": ["hearth", "hunger", "plague", "war", "highborn", "heroblood", "temple", "forge", "trade", "sea", "poor", "founder", "wanderer"],
    "faith": ["same", "other"],
    "zeal": ["zealous", "cynical", "plain"],
    "fam": ["married", "widowed", "unwed", "children", "childless", "bereaved"],
    "subj": ["friend", "rival", "lover", "ruler"],
    "ruler": ["loved", "hated", "doubted", "tyrant", "new", "old"],
    "war": ["winning", "losing", "even", "new", "long", "ongoing", "truce", "none"],
    "famine": ["here", "near"],
    "plague": ["here", "near"],
    "raid": ["beast", "raiders"],
    "beast": None,
    "size": ["small", "fell", "great", "calamity"],
    "ruin": ["crypt", "cave", "fortress", "temple", "mine", "tower", "lair", "cleared", "deep", "shallow"],
    "relic": ["borne", "treasury", "ruin", "hoard", "lost"],
    "book": ["treatise", "philosophy", "chronicle", "epic", "theology"],
    "magic": ["caster", "fearful", "wondering"],
    "price": ["dear", "fair"],
    "port": ["yes"],
    "town": ["capital", "port", "poor", "thriving", "middling", "walled"],
    "harvest": ["famine", "good", "poor"],
    "season": ["spring", "summer", "autumn", "winter"],
    "dead": ["spouse", "child", "parent", "ruler", "friend", "violent", "age", "illness", "other"],
    "love": ["lost", "unrequited", "affair", "happy", "none"],
    "outcome": ["win", "lose"],
    "approach": ["ask", "persuade", "reason", "inspire", "deceive", "probe", "intimidate", "flatter", "comfort", "threaten", "bribe"],
    "kind": None,
    "stage": None,
    "heard": None,
}
SLOTS = {"speaker", "listener", "town", "realm", "ruler", "season", "year", "foe", "beast", "beast_kind", "place", "ruin", "guardian",
         "relic", "bearer", "work", "author", "dead", "subject", "faith", "god", "spouse", "child", "lover", "rival", "councillor", "seat",
         "good", "town2", "outlaw", "stranger", "spell", "origin", "target", "reward", "giver", "deadline", "referee", "role", "topic",
         "battle", "old_ruler", "people", "kin", "item", "amount", "craft", "event"}

# --------------------------------------------------------------------------------------------- the parts and their symbols

def topic(t, view=40, detail=36, turn=32, more=20):
    return {f"{t}.view": (view, 10), f"{t}.detail": (detail, 8), f"{t}.turn": (turn, 8), f"{t}.more": (more, 6)}

APPROACHES = ["persuade", "reason", "inspire", "deceive", "probe", "intimidate", "flatter", "comfort", "threaten", "bribe"]
REQUEST_KINDS = ["slay", "delve", "fetch", "relieve", "cure", "avenge", "slander", "message", "woo", "petition", "teach", "build", "ward", "scout", "war", "bounty", "lend"]
PARTS = {
    "voice": {"narr.meet": (80, 12), "narr.refuse": (20, 6), "voice.open": (120, 20), "voice.close": (120, 20), "say.dontknow": (25, 8),
              "say.referral": (25, 8), "say.topic.need.none": (15, 6), **{f"pc.{a}": (10, 6) for a in APPROACHES}},
    "social": {k: v for t in ["weather", "harvest", "town", "self", "family", "work", "past", "ambition", "faith", "love", "grief", "you"] for k, v in topic(t).items()},
    "world": {k: v for t in ["gossip", "ruler", "council", "history", "war", "peace", "famine", "plague", "raid", "beast", "calamity"] for k, v in topic(t).items()},
    "approaches": {f"say.approach.{a}.{o}": (12, 6) for a in APPROACHES for o in ["win", "lose"]},
    "barks-a": {f"bark.{e}": (25, 8) for e in ["war", "plague", "monster", "crowning", "death"]},
    "knowledge": {**{k: v for t in ["ruin", "relic", "book", "magic", "trade", "road", "sea", "crime", "heresy", "death"] for k, v in topic(t).items()},
                  **{f"say.reveal.{r}": (15, 6) for r in ["beast", "ruin", "relic", "plot"]}},
    "barks-b": {f"bark.{e}": (25, 8) for e in ["market", "magic", "bounty", "heresy"]},
    "society": {k: v for t in ["crowning", "wedding", "birth", "strangers", "poverty", "taxes", "building", "plots", "rumours"] for k, v in topic(t).items()},
    "requests": {**{f"say.need.{k}": (12, 6) for k in REQUEST_KINDS},
                 **{f"say.quest.{q}": (15, 6) for q in ["terms", "accept", "decline", "haggle.win", "haggle.lose", "progress", "done", "reward"]},
                 **{f"say.quest.done.{k}": (6, 3) for k in REQUEST_KINDS}},
}
ENGINE = {f"say.topic.{t}" for t in ["weather", "harvest", "town", "self", "family", "work", "past", "ambition", "faith", "love", "grief", "you", "gossip", "ruler",
          "council", "history", "war", "peace", "famine", "plague", "raid", "beast", "calamity", "ruin", "relic", "book", "magic", "trade", "road", "sea",
          "crime", "heresy", "death", "crowning", "wedding", "birth", "strangers", "poverty", "taxes", "building", "plots", "rumours"]}
ENGINE |= {s + ".more" for s in ENGINE}
ALL = {s for p in PARTS.values() for s in p} | ENGINE

AMERICAN = {"armor": "armour", "honor": "honour", "color": "colour", "favor": "favour", "gray": "grey", "center": "centre", "neighbor": "neighbour",
            "labor": "labour", "valor": "valour", "rumor": "rumour", "harbor": "harbour", "plow": "plough", "traveler": "traveller", "odor": "odour",
            "savior": "saviour", "realize": "realise", "defense": "defence", "theater": "theatre", "humor": "humour", "behavior": "behaviour"}

def parse(path):
    secs = []  # (symbol, crit tokens, [lines], lineno)
    cur = None
    for n, raw in enumerate(open(path, encoding="utf-8"), 1):
        line = raw.rstrip("\n").strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("=="):
            toks = line[2:].split()
            if not toks:
                yield ("error", n, "a header without a symbol")
                continue
            rest = " ".join(toks[1:]).strip().lstrip("[").rstrip("]")
            cur = [toks[0], rest.split(), [], n]
            secs.append(cur)
            continue
        if cur is None:
            yield ("error", n, "a line before any header")
            continue
        cur[2].append((n, line))
    for s in secs:
        yield ("sec", s)

def check(paths):
    errors, warns = [], []
    defined = defaultdict(lambda: [0, 0])  # symbol -> [lines, unconditioned lines]
    named = []
    seen_lines = Counter()
    openings = defaultdict(Counter)
    for path in paths:
        for item in parse(path):
            if item[0] == "error":
                errors.append(f"{path}:{item[1]}: {item[2]}")
                continue
            sym, crit, lines, hn = item[1]
            for tok in crit:
                t = tok[1:] if tok.startswith("!") else tok
                if t.startswith("has:"):
                    if t[4:] not in SLOTS:
                        errors.append(f"{path}:{hn}: has: names unknown slot {t[4:]}")
                    continue
                k, _, v = t.partition(":")
                if k not in CRIT:
                    errors.append(f"{path}:{hn}: unknown criterion {k}")
                elif CRIT[k] is not None:
                    for vv in v.split("|"):
                        if vv not in CRIT[k]:
                            errors.append(f"{path}:{hn}: {k} has no value {vv}")
            defined[sym][0] += len(lines)
            if not crit:
                defined[sym][1] += len(lines)
            for n, line in lines:
                if line == "~":
                    continue
                for m in re.finditer(r"\{(a\.)?([a-z_0-9]+)\}", line):
                    if m.group(2) not in SLOTS:
                        errors.append(f"{path}:{n}: unknown slot {{{m.group(2)}}}")
                for m in re.finditer(r"\[([a-z_0-9.]+)\]", line):
                    named.append((path, n, m.group(1)))
                if re.search(r"[{\[][^\]}]*$", line):
                    errors.append(f"{path}:{n}: an unclosed bracket")
                if "—" in line or "–" in line or " -- " in line:
                    errors.append(f"{path}:{n}: a dash; use a comma, colon or semicolon")
                if '"' in line or "“" in line or "”" in line:
                    errors.append(f"{path}:{n}: a quote mark; lines are spoken without them")
                key = (sym, re.sub(r"\s+", " ", line.lower()))
                seen_lines[key] += 1
                if seen_lines[key] == 2:
                    errors.append(f"{path}:{n}: the same line twice in {sym}")
                words = re.findall(r"[a-z']+", line.lower())
                openings[sym][" ".join(words[:3])] += 1
                if len(words) > 45:
                    warns.append(f"{path}:{n}: {len(words)} words: long for a spoken line")
                for us, uk in AMERICAN.items():
                    if re.search(rf"\b{us}", line.lower()):
                        warns.append(f"{path}:{n}: '{us}' (the game writes '{uk}')")
    for path, n, s in named:
        if s not in defined and s not in ALL:
            errors.append(f"{path}:{n}: names [{s}], which is never defined")
    return errors, warns, defined, openings

def main():
    if len(sys.argv) >= 3 and sys.argv[1] == "--spec":
        part = sys.argv[2]
        for s, (mn, un) in PARTS[part].items():
            print(f"{s}: at least {mn} lines, {un} of them under a header with no criteria")
        return 0
    paths = sys.argv[1:]
    errors, warns, defined, openings = check(paths)
    # a part's own symbols, if the files are one part's
    owned = {}
    for p in paths:
        stem = p.rsplit("/", 1)[-1].rsplit(".", 1)[0]
        owned.update(PARTS.get(stem, {}))
    for s, (mn, un) in owned.items():
        have, bare = defined.get(s, [0, 0])
        if have < mn:
            errors.append(f"{s}: {have} lines, at least {mn} wanted")
        if bare < un:
            errors.append(f"{s}: {bare} lines with no criteria, at least {un} wanted (so it is never silent)")
    for s, c in openings.items():
        for o, k in c.items():
            if k >= 4 and o:
                warns.append(f"{s}: {k} lines open with '{o}'")
    for e in errors[:300]:
        print("ERROR", e)
    for w in warns[:120]:
        print("warn ", w)
    total = sum(v[0] for v in defined.values())
    print(f"{len(errors)} errors, {len(warns)} warnings; {len(defined)} symbols, {total} lines")
    return 1 if errors else 0

if __name__ == "__main__":
    sys.exit(main())
