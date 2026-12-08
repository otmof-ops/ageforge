#!/usr/bin/env python3
"""sum.py DIR [DIR2]: the lives of realms over a judging folder's worlds, from the one-line JSON that
`cargo run --release -p ageforge_core --example realm_lives -- --seed S --nudge N` prints for each (one file a world).
With a second folder, each number is shown for both, base then candidate."""
import json, glob, sys, statistics as st

PEOPLE = ["Humans", "Elves", "Dwarves", "Orcs"]
FRAY = ("fray", "independence", "let go")   # a duchy goes its own way: overstretch, a won or yielded demand, a release

def load(d):
    return [json.loads(open(f).read()) for f in sorted(glob.glob(d + "/*.json"))]

def measure(ws):
    m = {}
    years = [sum(w["realm_years"][p] for w in ws) for p in range(4)]
    # a fray is a realm losing duchies in a year: several going at once (a horde breaking) are one
    for p in range(4):
        fr = sum(len({(b[2], b[3]) for b in w["breakaways"] if b[0] == "fray" and b[1] == p}) for w in ws)
        al = sum(len({(b[2], b[3]) for b in w["breakaways"] if b[0] in FRAY and b[1] == p}) for w in ws)
        m[f"frays per realm-century, {PEOPLE[p]} (overstretch)"] = 100 * fr / max(years[p], 1)
        m[f"secessions per realm-century, {PEOPLE[p]} (overstretch, independence, let go)"] = 100 * al / max(years[p], 1)
    causes = {}
    for w in ws:
        for b in w["breakaways"]: causes[b[0]] = causes.get(b[0], 0) + 1
    for c in sorted(causes): m[f"breakaways by cause: {c} (per world)"] = causes[c] / len(ws)
    # the same realm fraying again and again (overstretch frays)
    per, gaps = {}, []
    for wi, w in enumerate(ws):
        by = {}
        for b in w["breakaways"]:
            if b[0] == "fray": by.setdefault(b[2], set()).add(b[3])
        for k, ys in by.items():
            per[(wi, k)] = len(ys)
            ys = sorted(ys)
            gaps += [b - a for a, b in zip(ys, ys[1:])]
    n = list(per.values())
    m["realms that frayed (per world)"] = len(n) / len(ws)
    m["of them, frayed once (%)"] = 100 * sum(1 for x in n if x == 1) / max(len(n), 1)
    m["of them, frayed 10 times or more (%)"] = 100 * sum(1 for x in n if x >= 10) / max(len(n), 1)
    m["most frays of one realm"] = max(n) if n else 0
    m["median gap between frays of one realm (years)"] = st.median(gaps) if gaps else float("nan")
    m["gaps within a year (%)"] = 100 * sum(1 for g in gaps if g <= 1) / max(len(gaps), 1)
    # breakaways' lives: (cause, people, parent, year, life, standing); life -1 when the place was taken again
    for label, sel in (("all breakaways", lambda b: True), ("frays and secessions", lambda b: b[0] in FRAY)):
        ended = [b[4] for w in ws for b in w["breakaways"] if sel(b) and b[4] >= 0 and not b[5]]
        old = [b for w in ws for b in w["breakaways"] if sel(b) and b[4] >= 0 and w["year"] - b[3] >= 25]
        m[f"{label}: median life of those that ended (years)"] = st.median(ended) if ended else float("nan")
        m[f"{label}: gone within 10 years, of those that ended (%)"] = 100 * sum(1 for x in ended if x <= 10) / max(len(ended), 1)
        m[f"{label}: lasting 25 years, of those 25 years old (%)"] = 100 * sum(1 for b in old if b[4] >= 25) / max(len(old), 1)
    # how realms ended: (people, how, life, was a breakaway)
    ends = [e for w in ws for e in w["ends"]]
    for how in ("reunion", "conquest", "partition", "union", "dying out", "unknown"):
        m[f"realms ending by {how} (%)"] = 100 * sum(1 for e in ends if e[1] == how) / max(len(ends), 1)
    m["realms ended (per world)"] = len(ends) / len(ws)
    m["realms founded (per world)"] = sum(w["realms"] for w in ws) / len(ws)
    # the warbands swallowing their own
    sw = sum(w["warband"] for w in ws); own = sum(w["warband_own"] for w in ws)
    yrs = [y for w in ws for y in w["warband_own_years"]]
    m["beaten into a warband (per world)"] = sw / len(ws)
    m["of them, the taker's own breakaway (%)"] = 100 * own / max(sw, 1)
    m["years from breaking away to being swallowed (median)"] = st.median(yrs) if yrs else float("nan")
    # the orcs' power
    m["orc share of the world's towns, mean over the years (median world, %)"] = 100 * st.median(w["orc_share_mean"] for w in ws)
    m["orc share, highest in a year (median world, %)"] = 100 * st.median(w["orc_share_max"] for w in ws)
    m["orc share, highest in any world (%)"] = 100 * max(w["orc_share_max"] for w in ws)
    for j, line in enumerate((20, 30, 40, 50)):
        m[f"years orcs held over {line}% of the towns (mean a world)"] = st.mean(w["orc_over"][j] for w in ws)
    for j, line in enumerate((10, 15, 20)):
        m[f"years one orc realm held over {line}% of the towns (mean a world)"] = st.mean(w["horde_years"][j] for w in ws)
    m["largest orc realm, towns at its peak (median world)"] = st.median(w["largest_orc"] for w in ws)
    m["largest orc realm, share of the towns at its peak (median world, %)"] = 100 * st.median(w["largest_orc_share"] for w in ws)
    m["largest orc realm, share at its peak (highest world, %)"] = 100 * max(w["largest_orc_share"] for w in ws)
    m["largest orc realm, its life (median world, years)"] = st.median(w["largest_orc_life"] for w in ws)
    m["largest orc realm, years at half its peak or more (median world)"] = st.median(w["largest_orc_half_years"] for w in ws)
    m["population (median world)"] = st.median(w["population"] for w in ws)
    return m

sets = [load(d) for d in sys.argv[1:]]
ms = [measure(ws) for ws in sets]
keys = list(ms[0])
for k in keys:
    vals = "  ".join(f"{m.get(k, float('nan')):10.2f}" for m in ms)
    print(f"{k:86} {vals}")
