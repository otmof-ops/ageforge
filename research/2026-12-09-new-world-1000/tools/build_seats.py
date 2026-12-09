#!/usr/bin/env python3
"""Seat files for the New World 1000-year run, one per wave, seated at their lore year (each wave is seated when the
world reaches its year, so its realm is chosen among those standing then).

    build_seats.py WAVE REALM   writes seats-WAVE.json with that wave's seats, set down in realm REALM"""
import json, os, sys

REPO = "worlds/new-world-1000/frozen"  # the presets as they stood when the run began (rules 44)
HERE = os.path.dirname(os.path.abspath(__file__))
SCEN = json.load(open(f"{REPO}/presets/scenarios/overlord-new-world.json"))["seats"]
by_name = {s["name"]: s for s in SCEN}
def preset(path):
    return json.load(open(f"{REPO}/presets/{path}"))["seats"][0]
WAVES = {
    "dragons": [by_name["the Platinum Dragon Lord"]],
    "gods": [by_name["Surshana, the God of Death"], by_name["Alah Alaf, the God of Light"]] + [preset(f"six-great-gods/{p}.json") for p in ["god-of-earth", "god-of-fire", "god-of-water", "nekonyan"]],
    "kings": [by_name["the Conqueror"], by_name["the Witch"]] + [preset(f"eight-greed-kings/{p}.json") for p in ["king-hougan", "the-beast-lord", "the-merchant", "the-necrolord", "the-priest-king", "the-shadow", "the-tyrant"]],
    "heroes": [by_name["Rigrit Bers Caurau"]],
    "fluder": [by_name["Fluder Paradyne"]],
    "nazarick": [by_name[n] for n in ["Ainz Ooal Gown", "Albedo", "Shalltear Bloodfallen", "Demiurge"]],
}
wave, realm = sys.argv[1], int(sys.argv[2])
out = []
for s in WAVES[wave]:
    s = json.loads(json.dumps(s))
    s.pop("arrive_year", None)
    s["command"] = f"python3 {HERE}/seat_cc.py"
    if isinstance(s.get("character"), dict):
        s["character"]["realm"] = realm
    out.append(s)
json.dump({"seats": out}, open(f"{HERE}/seats-{wave}.json", "w"), indent=1, ensure_ascii=False)
print(wave, "->", [s["name"] for s in out], "in realm", realm)
