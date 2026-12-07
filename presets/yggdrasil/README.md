# Yggdrasil: presets from the world of Overlord

Characters from the Overlord light novel series, translated into ageforge's class and race system. These are
player-like beings from an online game called YGGDRASIL who arrive in a world much like this one: they are vastly
stronger than its natives, they bring magic the world never had, and they reshape nations by their presence.

Each file is a seat file (see `tools/agents/PROTOCOL.md`): a designed character and an in-world brief for an
immersive agent. The builds translate YGGDRASIL's class system into ageforge's own classes, callings and racial
lines as faithfully as the two systems allow. Where YGGDRASIL has classes ageforge does not (Eclipse, Overlord,
Cursed Knight, etc.), the levels go to the nearest ageforge equivalent by role and power.

## The roster

| Who | Level | Race | Role | Build summary |
|---|---|---|---|---|
| **Ainz Ooal Gown** | 100 | Lich-Emperor | necromancer-king, guild master | Lich-born 10, Archlich 10, Lich-Emperor 5, Necromancer 15, Soulbinder 10, Wizard 15, Enchanter 10, Lorekeeper 5, Chronomancer 10, Diviner 10 |
| **Albedo** | 100 | Succubus | guardian overseer, armoured tank | Succubus 10, Knight 15, Sentinel 15, Templar 10, Commander 15, Enchanter 15, Spellsword 10, Kingbreaker 5, Warrior 5 |
| **Shalltear Bloodfallen** | 100 | Elder Vampire | lancer, holy-knight vampire | Vampire 10, Vampire Lord 10, Elder Vampire 5, Knight 15, Lancer 10, Priest 15, Templar 10, Spellsword 10, Warrior 15 |
| **Demiurge** | 100 | Arch-Fiend | strategist, commander, hellfire | Demon 10, Greater Demon 10, Arch-Fiend 5, Wizard 15, Enchanter 15, Commander 15, Illusionist 10, Kingbreaker 5, Diviner 10, Rogue 5 |
| **Cocytus** | 100 | Hive-kin | weapon master, honourable warrior | Hive-kin 10, Warrior 15, Sentinel 15, Duelist 15, Thousand-Hands 5, Knight 15, Commander 15, Monk 10 |
| **Sebas Tian** | 100 | Dragon-blooded | unarmed fighter, dragonoid butler | Dragon-blooded 10, Monk 15, Warrior 15, Thousand-Hands 5, Duelist 15, Knight 15, Sentinel 15, Templar 10 |
| **Aura Bella Fiora** | 100 | Dark Elf | beast tamer, ranger | Dark Elf 10, Ranger 15, Beastmaster 15, Warden 10, Druid 15, Commander 10, Rogue 15, Assassin 10 |
| **Mare Bello Fiore** | 100 | Dark Elf | druid, nature caster | Dark Elf 10, Druid 15, Archdruid 15, Geomancer 15, Elementalist 15, Worldsinger 5, Stormcaller 10, Priest 15 |
| **Pandora's Actor** | 100 | Doppelganger | shapeshifter, treasury guardian | Doppelganger 10, Wizard 15, Illusionist 10, Enchanter 15, Warrior 15, Artificer 10, Bard 10, Lorekeeper 5, Rogue 10 |
| **Narberal Gamma** | 63 | Doppelganger (1) | lightning caster, battle maid | Doppelganger 1, Wizard 15, Elementalist 15, Spellsword 10, Warrior 7, Stormcaller 10, Enchanter 5 |
| **Solution Epsilon** | 57 | Ooze-kin | assassin, slime in human form | Ooze-kin 10, Rogue 15, Assassin 15, Enchanter 10, Illusionist 7 |
| **Entoma Vasilissa Zeta** | 51 | Hive-kin | insectoid, summoner | Hive-kin 10, Ranger 10, Beastmaster 10, Assassin 10, Rogue 11 |
| **Lupusregina Beta** | 59 | Werebeast | werewolf healer | Werebeast 10, Priest 15, Warrior 10, Ranger 14, Monk 10 |
| **Yuri Alpha** | 51 | Restless dead | dullahan, gauntlet fighter | Barrow-Wight 10, Monk 15, Warrior 11, Knight 15 |
| **CZ2128 Delta** | 46 | Living Engine | automaton, ranged fighter | Living Engine 10, Ranger 15, Artificer 11, Sentinel 10 |

## Translation notes

**Races.** YGGDRASIL's heteromorphic races map to ageforge's racial lines:
- Ainz's Skeleton Mage / Elder Lich / Overlord chain becomes Lich-born / Archlich / Lich-Emperor.
- Shalltear's Vampire / True Vampire chain becomes Vampire / Vampire Lord / Elder Vampire.
- Demiurge's Imp / Arch Devil chain becomes Demon / Greater Demon / Arch-Fiend.
- Albedo's Imp (succubus type) becomes Succubus.
- Cocytus's Vermin Lord becomes Hive-kin.
- Sebas's Dragonoid becomes Dragon-blooded.
- Aura and Mare's Dark Elf is Dark Elf.
- Pandora's Actor and Narberal's Doppelganger is Doppelganger.
- Solution's Slime becomes Ooze-kin.
- Entoma's Arachnoid/Insectoid becomes Hive-kin.
- Lupusregina's Werewolf becomes Werebeast.
- Yuri's Dullahan becomes Barrow-Wight (the restless dead).
- CZ2128 Delta's Automaton becomes Living Engine.

**Classes.** YGGDRASIL's job classes that have no direct ageforge equivalent:
- Eclipse, Overlord (Ainz's rare undead classes) are absorbed into the Lich-Emperor line and higher Necromancer/Soulbinder levels.
- Cursed Knight (Shalltear) is split across Knight and Spellsword.
- Valkyrie/Lance (Shalltear) becomes Lancer and Templar.
- Prince of Darkness, Chaos (Demiurge) become Commander and Kingbreaker.
- Shield Lord, Black Guard, Unholy Knight (Albedo) become Knight, Sentinel and Templar.
- War Wizard, Armored Mage (Narberal) become Wizard, Elementalist and Spellsword.
- Expert, Craftsman, Lord of a Castle (Pandora's Actor) become Artificer, Lorekeeper and Bard.

**Levels.** The floor guardians are all level 100, matching YGGDRASIL canon. The Pleiades battle maids are set at
their canon levels (46-63), making them far above the world's natives but well below the guardians.

**Attributes.** Ageforge's six attributes (diplomacy, martial, stewardship, intrigue, learning, lore) are set to
reflect each character's strengths as shown in the novels: Demiurge has the highest intrigue, Cocytus the highest
martial, Ainz and Mare the highest learning.

## How to use

Set `realm` in a character's `character` to a realm of your world, then seat it:

    ageforge run --years 0 --dir <world> --agents presets/yggdrasil/ainz-ooal-gown.json

or load the file from the Agents tab.

To simulate the full Nazarick arrival, seat Ainz with all the guardians and maids at once in a world that has run
for a few centuries. They will reshape it.

For a subtler game, seat one or two of them: Sebas alone as a wandering protector, Demiurge as a schemer who builds
an empire from nothing, or Pandora's Actor as a shapeshifter who infiltrates a court.
