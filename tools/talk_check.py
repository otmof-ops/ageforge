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
# the questions a speaker asks back (`say.ask.*`, `say.answer.*`)
ASKS = ["name", "purpose", "whence", "news", "ruler", "faith", "war", "beast", "family", "help", "advice", "deed", "stay"]
# the trades of ordinary townsfolk (`trade:` on every line a townsperson speaks)
TRADES = ["farmer", "shepherd", "drover", "fisher", "sailor", "dockhand", "innkeeper", "brewer", "baker", "butcher", "miller", "smith", "carpenter",
          "mason", "cooper", "tanner", "potter", "weaver", "chandler", "herbalist", "midwife", "acolyte", "pilgrim", "watchman", "veteran", "scribe",
          "schoolmaster", "beggar", "refugee", "peddler", "hunter", "woodcutter", "minstrel", "gravedigger", "stablehand", "ferryman", "miner", "servant"]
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
    "subj": ["friend", "rival", "lover", "ruler", "kin", "spouse", "child", "parent", "councillor", "hero", "outlaw", "stranger", "enemy"],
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
    "dead": ["spouse", "child", "parent", "ruler", "friend", "stranger", "famous", "violent", "age", "illness", "other"],
    "love": ["lost", "unrequited", "affair", "happy", "none"],
    "outcome": ["win", "lose"],
    "approach": ["ask", "persuade", "reason", "inspire", "deceive", "probe", "intimidate", "flatter", "comfort", "threaten", "bribe"],
    "kind": None,
    "stage": None,
    "heard": None,
    # a conversation held over several exchanges (a sitting), and what the one who came to talk said
    "turn": ["first", "next", "late"],
    "patience": ["eager", "willing", "tiring", "spent"],
    "tone": ["courteous", "plain", "rude"],
    "ask": ASKS,
    "answer": ["yes", "no", "warm", "cold", "named", "none"],
    "agree": ["yes", "no"],
    "welcome": ["yes", "no"],
    "claim": ["true", "false", "unknown"],
    "place": ["here", "ours", "foreign", "enemy", "near", "far", "capital", "port", "walled", "poor", "thriving", "famine", "plague", "raided", "born", "kin", "unknown"],
    "realm": ["foe", "truce", "ally", "foreign", "overlord", "vassal", "great", "small"],
    "trade": TRADES,
    "lsex": ["man", "woman"],
    "local": ["yes", "no"],
    "grudge": ["insult", "threat", "lie"],
    "deep": ["yes"],
    "closing": ["yes"],
}
SLOTS = {"speaker", "listener", "town", "realm", "ruler", "season", "year", "foe", "beast", "beast_kind", "place", "ruin", "guardian",
         "relic", "bearer", "work", "author", "dead", "subject", "faith", "god", "spouse", "child", "lover", "rival", "councillor", "seat",
         "good", "town2", "outlaw", "stranger", "spell", "origin", "target", "reward", "giver", "deadline", "referee", "role", "topic",
         "battle", "old_ruler", "people", "kin", "item", "amount", "craft", "event",
         "given", "from", "asked", "trade", "realm2", "ruler2", "deed", "known", "claimed"}

# --------------------------------------------------------------------------------------------- the parts and their symbols

def topic(t, view=40, detail=36, turn=32, more=20):
    return {f"{t}.view": (view, 10), f"{t}.detail": (detail, 8), f"{t}.turn": (turn, 8), f"{t}.more": (more, 6)}

APPROACHES = ["persuade", "reason", "inspire", "deceive", "probe", "intimidate", "flatter", "comfort", "threaten", "bribe"]
REQUEST_KINDS = ["slay", "delve", "fetch", "relieve", "cure", "avenge", "slander", "message", "woo", "petition", "teach", "build", "ward", "scout", "war", "bounty", "lend"]
NEW_KINDS = ["deliver", "reconcile", "collect", "heal", "protect", "learn", "seek", "news", "offering", "vouch", "mourn", "dowry"]
HEARD = ["thanks", "apology", "insult", "threat", "praise", "flirt", "condolence", "greeting", "name", "origin", "boast", "unknown", "offer", "rude",
         "courteous", "promise", "unclear"]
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
    "hearing": {**{f"say.heard.{h}": (25, 8) for h in HEARD}, "say.echo": (50, 12), "voice.again": (60, 15), "narr.continue": (60, 15)},
    "focus": {k: v for t in ["place", "realm"] for k, v in topic(t).items()},
    "sittings": {**{f"say.ask.{a}": (20, 6) for a in ASKS}, **{f"say.answer.{a}": (24, 6) for a in ASKS},
                 "say.sitting.tired": (25, 8), "say.sitting.end": (40, 10), "say.sitting.farewell": (60, 12), "narr.end": (20, 6)},
    "requests2": {**{f"say.need.{k}": (12, 6) for k in NEW_KINDS}, **{f"say.quest.done.{k}": (6, 3) for k in NEW_KINDS},
                  **{f"narr.trouble.{k}": (8, 4) for k in REQUEST_KINDS + NEW_KINDS}},
    "folk": {"say.heard.whoami": (100, 20)},
    "threads": {**{f"say.need.more.{k}": (10, 5) for k in REQUEST_KINDS + NEW_KINDS}, "say.need.pressed": (20, 8), "say.thread.done": (25, 10),
                "say.ask.again": (20, 8), "say.thread.back": (15, 6)},
    "repairs": {"say.repair.name": (15, 6), "say.repair.stranger": (12, 6), "say.repair.origin": (12, 6), "say.repair.alive": (12, 6),
                "say.repair.dead": (10, 5), "say.repair.war": (10, 5), "say.repair.ruler": (10, 5), "say.news.true": (15, 6),
                "say.news.known": (12, 6), "say.heard.multi": (90, 0)},
}
ENGINE = {f"say.topic.{t}" for t in ["weather", "harvest", "town", "self", "family", "work", "past", "ambition", "faith", "love", "grief", "you", "gossip", "ruler",
          "council", "history", "war", "peace", "famine", "plague", "raid", "beast", "calamity", "ruin", "relic", "book", "magic", "trade", "road", "sea",
          "crime", "heresy", "death", "crowning", "wedding", "birth", "strangers", "poverty", "taxes", "building", "plots", "rumours", "place", "realm"]}
ENGINE |= {s + ".more" for s in ENGINE}
ALL = {s for p in PARTS.values() for s in p} | ENGINE

AMERICAN = {"armor": "armour", "honor": "honour", "color": "colour", "favor": "favour", "gray": "grey", "center": "centre", "neighbor": "neighbour",
            "labor": "labour", "valor": "valour", "rumor": "rumour", "harbor": "harbour", "plow": "plough", "traveler": "traveller", "odor": "odour",
            "savior": "saviour", "realize": "realise", "defense": "defence", "theater": "theatre", "humor": "humour", "behavior": "behaviour"}

# --- seam lint patterns (classes 2 and 3) ------------------------------------
# Words that claim the speaker is a man. Lines that use any of these must be
# under a section with sex:man set. Patterns are case-insensitive.
SEAM_SELF_SEX_MAN = [
    r"\bi am a man\b",
    r"\ba man like (?:me|myself)\b",
    r"\bmy beard\b",
    r"\bwhen i was a (?:lad|boy)\b",
    r"\bi was a (?:lad|boy|man)\b",
    r"\bmanhood\b",
    r"\bfastest as a man\b",
    r"\bquieter man than i\b",
    r"\bas a man\b(?!\s+would)",   # "as a man would walk" is a simile, not a self-claim
    r"\bas a (?:boy|lad)\b(?!\s+would)",
]
SEAM_SELF_SEX_WOMAN = [
    r"\bi am a woman\b",
    r"\ba woman like (?:me|myself)\b",
    r"\bwhen i was a (?:lass|girl)\b",
    r"\bi was a (?:lass|girl|woman)\b",
    r"\bmy skirts\b",
    r"\bwomanhood\b",
    r"\bas a woman\b(?!\s+would)",
    r"\bas a (?:girl|lass)\b(?!\s+would)",
]
# Spouse claims. Must be under fam:married, fam:widowed, or has:spouse.
SEAM_SPOUSE = [
    r"\bmy (?:late )?wife\b",
    r"\bmy (?:late )?husband\b",
    r"\bmy spouse\b",
    r"\bmy own wedding\b",
    r"\bmy own marriage\b",
]
# Children claims. Must be under fam:children, fam:bereaved, or has:child.
SEAM_CHILDREN = [
    r"\bmy (?:eldest |youngest |first-?born |own )?son\b",
    r"\bmy sons\b",
    r"\bmy (?:eldest |youngest |first-?born |own )?daughter\b",
    r"\bmy daughters\b",
    r"\bmy child(?:ren)?\b",
    r"\bmy (?:own )?boy\b",
    r"\bmy boys\b",
    r"\bmy youngest\b",
    r"\bmy first-?born\b",
    r"\bmy firstborn\b",
    r"\bmy grand(?:child|children|son|sons|daughter|daughters)\b",
    r"\bmy little ones\b",
    r"\bmy (?:kids|bairns|babe|baby|girls|lads and lasses)\b",
]
# Listener-sex vocatives. Must be under lsex:man or lsex:woman.
SEAM_LSEX_M = [
    r"(?:^|[,.;:!?]\s*)(?:lad|sir)[,.;:!?]",
    r"\bmy lord\b",
    r"[,.;:!?]\s*young man[,.;:!?]",
    r"\ba man like you\b",
    r"\b(?:good|young|kind) sir\b",
    r"\bmy good man\b",
    r"\byou(?:'re| are) a (?:good |sharp |young |brave |fine |strong |clever )?(?:lad|man|fellow)\b",
]
SEAM_LSEX_W = [
    r"(?:^|[,.;:!?]\s*)(?:lass|madam)[,.;:!?]",
    r"\bmy lady\b",
    r"[,.;:!?]\s*young lady[,.;:!?]",
    r"[,.;:!?]\s*good woman[,.;:!?]",
    r"\ba woman like you\b",
    r"\b(?:good|young|kind) lady\b",
    r"\bmy good woman\b",
    r"\byou(?:'re| are) a (?:good |sharp |young |brave |fine |strong |clever )?(?:lass|woman|girl)\b",
]

# Words from after the world's time: a pre-modern people does not say them.
MODERN = [r"\bradio\b", r"\btele(?:phone|vision|graph)\b", r"\bphones?\b", r"\bokay\b", r"\bawesome\b", r"\bweekends?\b", r"\bteenagers?\b",
          r"\bpercent\b", r"\bdollars?\b", r"\bguys\b", r"\bgonna\b", r"\bwanna\b", r"\bkinda\b", r"\byeah\b", r"\byep\b", r"\bnope\b",
          r"\bpolice\b", r"\bcops?\b", r"\bguns?\b", r"\bpistols?\b", r"\brifles?\b", r"\bcannons?\b", r"\bmuseums?\b", r"\bnewspapers?\b",
          r"\bmachines?\b", r"\bfactor(?:y|ies)\b", r"\btrains?\b(?= (?:station|ride|track))", r"\belectric", r"\bminutes? hand\b",
          r"\bo'clock\b", r"\bclock-?work\b", r"\bsaturday\b|\bsunday\b|\bmonday\b|\btuesday\b|\bwednesday\b|\bthursday\b|\bfriday\b"]

def _crit_has(crit, key, values=None):
    for tok in crit:
        if tok.startswith("!"):
            continue
        if ":" in tok:
            k, _, v = tok.partition(":")
            if k == key:
                vs = v.split("|")
                if values is None:
                    return True
                if any(x in values for x in vs):
                    return True
    return False

def _check_seams(path, n, line, sym, crit, errors):
    # Narration (narr.*) does not speak in the first person about the speaker,
    # so it does not claim sex/spouse/children of the speaker.
    L = line.lower()
    if not sym.startswith("narr."):
        for pat in SEAM_SELF_SEX_MAN:
            if re.search(pat, L) and not _crit_has(crit, "sex", {"man"}):
                errors.append(f"{path}:{n}: speaker-gendered (man) without sex:man: '{re.search(pat, L).group()}'")
                break
        for pat in SEAM_SELF_SEX_WOMAN:
            if re.search(pat, L) and not _crit_has(crit, "sex", {"woman"}):
                errors.append(f"{path}:{n}: speaker-gendered (woman) without sex:woman: '{re.search(pat, L).group()}'")
                break
    married = _crit_has(crit, "fam", {"married", "widowed"}) or "has:spouse" in crit or _crit_has(crit, "subj", {"spouse"})
    for pat in SEAM_SPOUSE:
        if re.search(pat, L) and not married:
            errors.append(f"{path}:{n}: spouse claim without fam:married|widowed or has:spouse: '{re.search(pat, L).group()}'")
            break
    has_children = _crit_has(crit, "fam", {"children", "bereaved"}) or "has:child" in crit or _crit_has(crit, "subj", {"child"})
    for pat in SEAM_CHILDREN:
        if re.search(pat, L) and not has_children:
            errors.append(f"{path}:{n}: child claim without fam:children|bereaved or has:child: '{re.search(pat, L).group()}'")
            break
    for pat in SEAM_LSEX_M:
        if re.search(pat, L) and not _crit_has(crit, "lsex", {"man"}):
            errors.append(f"{path}:{n}: listener-gendered (man) without lsex:man: '{re.search(pat, L).group().strip()}'")
            break
    for pat in SEAM_LSEX_W:
        if re.search(pat, L) and not _crit_has(crit, "lsex", {"woman"}):
            errors.append(f"{path}:{n}: listener-gendered (woman) without lsex:woman: '{re.search(pat, L).group().strip()}'")
            break
    for pat in MODERN:
        m = re.search(pat, L)
        if m:
            errors.append(f"{path}:{n}: a word from after the world's time: '{m.group()}'")
            break
    # a {slot} / an {slot} must use {a.slot}
    if re.search(r"\b(?:a|an)\s+\{[a-z_0-9]+\}", line):
        errors.append(f"{path}:{n}: 'a ' or 'an ' before a slot; use {{a.slot}}")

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
            # a composed reaction answers two acts or more at once, so its sections name at least two of them
            if sym == "say.heard.multi" and sum(1 for tok in crit if tok.startswith("heard:")) < 2:
                errors.append(f"{path}:{hn}: say.heard.multi sections name at least two heard: acts")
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
                _check_seams(path, n, line, sym, crit, errors)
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
