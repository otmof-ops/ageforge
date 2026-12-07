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
| **the Wanderers**, lone outsiders who come between the waves | Corvane Lisle | lich, a plague-doctor who gave up his flesh to keep studying the sickness (Lich-born, Archlich, Necromancer, Soulbinder, Plaguelord, Lorekeeper, Scribe) |
| | Dame Ilse Varrow | vampire knight who keeps her oath and never feeds on the unwilling (Vampire, Vampire Lord, Knight, Templar, Sentinel, Spellsword) |
| | Bel Tamsk | demon who keeps a gaming house and trades in contracts (Demon, Greater Demon, Arch-Fiend, Wizard, Enchanter, Kingbreaker, Bard, Diviner) |
| | Sereth Vael | dark-elf caravan-mistress and seller of secrets (Dark Elf, Rogue, Ranger, Assassin, Diviner, Shadowblade) |
| | Neve Ashgrove | succubus who took holy orders (Succubus, Priest, Oracle, Enchanter, Medium) |
| | The Grey Widow | wraith bound to a drowned town (Wraith, Necromancer, Hexer, Medium, Illusionist) |
| | Nobody Tell | doppelganger with its eye on a crown (Doppelganger, Rogue, Bard, Illusionist, Assassin) |
| | Vesk of the Weavers | arachne silk-merchant (Arachne, Ranger, Artificer, Alchemist, Warden, Beastmaster) |

**Racial lines** (`core/src/callings_table.rs`, generated from `tools/gen_callings.py`). Each has its callings in order
of evolution, what it is immune to and what harms it more:
- the liches (Lich-born, Archlich, Lich-Emperor);
- the vampires (Vampire, Vampire Lord, Elder Vampire);
- the demons (Demon, Greater Demon, Arch-Fiend), and the succubi;
- the dark elves;
- the restless dead (Barrow-Wight, Grave Lord, Hollow King), the hungry dead (ghouls) and the wraiths;
- the night-blooded, the doppelgangers, the werebeasts, the gargoyles and the arachne;
- the fiend-born, the angel-born, the ooze-kin, the hive-kin, the elemental-born, the dragon-blooded, the fae-born and
  the living engines.

A character is made one of them with `"race"` in its design, and only they can take their line's callings.

**To play one now:** set `realm` in its `character` to a realm of your world, and seat it:

    ageforge run --years 0 --dir <world> --agents presets/outsiders/oriel-sable.json

or open the Agents tab and load the file. The `command` runs the Claude agent; any program that speaks the protocol
will do (`tools/agents/file_relay.py` for an agent that lives through files).

When the outsider waves exist (part 4), each preset is set down in its wave's year, alone or with its companions and
stronghold.
