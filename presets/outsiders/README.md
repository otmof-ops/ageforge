# Outsiders: presets to play

Beings from beyond the world, this game's own, for three waves of its history. Each file is a seat file (see
`tools/agents/PROTOCOL.md`): a designed character (`create_character` arguments: people, age, level, a build of
classes and callings within their ranks, a racial line where they have one, attributes, temperament) and an in-world
brief for an immersive agent.

| Wave | Who | What they are |
|---|---|---|
| **the Lamplighters**, founders who come in a plague year and become saints | Aurelin Vey | healer and leader (Priest, Oracle, Templar, Saint, Dawnbringer) |
| | Hesk Marrowind | dwarf builder of walls, wells and granaries (Runesmith, Geomancer, Artificer, Runecarver, Rune-Lord) |
| | Isolde Ninefold | elf stargazer (Wizard, Elementalist, Diviner, Archmage, Starcaller) |
| | Brannoch the Quiet | orc protector (Warrior, Monk, Sentinel, Knight, Thousand-Hands) |
| | Selka of the Grey Hours | keeper of records who writes the first scripture (Wizard, Chronomancer, Scribe, Lorekeeper, Illusionist) |
| **the Iron Concord**, conquerors who break the world's old powers and each other | Varr Ironcrown | dragon-blooded warlord (Warrior, Warlord, Commander, Berserker, Kingbreaker) |
| | Ysolde Cinderhand | fiend-born fire-sorceress (Wizard, Pyromancer, Elementalist, Archmage) |
| | Kael the Gilded | living engine, maker and minter of coin (Runesmith, Artificer, Runecarver, Rune-Lord) |
| **the Choir of the Sealed Archive**, a stronghold and its keeper, come to catalogue the world | Oriel Sable | fae-born keeper of the Archive (Wizard, Lorekeeper, Scribe, Diviner, Enchanter, Archmage) |
| | Tollan Brass | living engine, warden of the Archive's gate (Warrior, Sentinel, Knight, Commander) |
| | Mire | ooze-kin steward who wears any face (Rogue, Assassin, Illusionist, Enchanter, Shadowblade) |

**To play one now:** set `realm` in its `character` to a realm of your world, and seat it:

    ageforge run --years 0 --dir <world> --agents presets/outsiders/oriel-sable.json

or open the Agents tab and load the file. The `command` runs the Claude agent; any program that speaks the protocol
will do (`tools/agents/file_relay.py` for an agent that lives through files).

When the outsider waves exist (part 4), each preset is set down in its wave's year, alone or with its companions and
stronghold.
