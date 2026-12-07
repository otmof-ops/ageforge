#!/usr/bin/env python3
"""Generates core/src/callings_table.rs: the callings beyond the world's first twenty classes (job classes of three
ranks, and the racial lines of beings from beyond the world), from the table below.

Each calling: name, rank (basic, advanced, rare, racial), level cap, phys and magic weights, school (-1 for none, else
an index of SCHOOLS), hp weight, three branches (name, effect key of FX_KEYS, four perks), capstone, and what it asks
of whoever takes it up. Run it after editing the table; the output is committed.

    python3 tools/gen_callings.py > core/src/callings_table.rs
"""

FX = ["phys", "magic", "hp", "war", "guard", "vs_monster", "delve", "equip", "tier", "lead", "intrigue"]
SCHOOLS = {"arcane": 0, "divine": 1, "nature": 2, "rune": 3, "necromancy": 4, "spirit": 5, "-": -1}

# (name, rank, cap, phys, magic, school, hp, [(branch, key, [4 perks])...3], capstone, needs)
# needs: a list of conditions, each one of
#   "class:A|B" (levels in any of these), "level:N", "tier:N", "talent:N", "attr:lrn:N", "skill:Smithing:N",
#   "deed:dragon:N", "trait:kind|zealous", "people:0|2" (Humans 0, Elves 1, Dwarves 2, Orcs 3), "race" (only beings
#   from beyond the world, by their racial line), "renown:N"
CALLINGS = [
    # ---- basic job callings (up to 15 levels)
    ("Sentinel", "basic", 15, 1.2, 0.0, "-", 1.5, [("Bulwark", "guard", ["Planted Feet", "Shield Wall", "Unmoved", "The Last Door"]),
        ("Watchful", "hp", ["Long Watch", "Second Wind", "Iron Lungs", "Sleepless"]), ("Gatekeeper", "war", ["Hold the Line", "Rally Point", "Living Rampart", "None Shall Pass"])], "Unbreakable", []),
    ("Duelist", "basic", 15, 1.4, 0.0, "-", 1.0, [("Riposte", "phys", ["Feint", "Counter", "Bind and Strike", "Perfect Parry"]),
        ("Footwork", "hp", ["Light Step", "Sidestep", "Untouchable", "Dancing Blade"]), ("Honour", "lead", ["Salute", "Challenge", "Champion's Due", "Duel of Kings"])], "Matchless Blade", []),
    ("Berserker", "basic", 15, 1.6, 0.0, "-", 1.2, [("Fury", "phys", ["Red Mist", "Bloodrush", "Frenzy", "Unending Rage"]),
        ("Scarred", "hp", ["Thick Hide", "Pain Eater", "Bleed On", "Deathless Rage"]), ("Warcry", "war", ["Bellow", "Terrify", "Howling Host", "Storm of Axes"])], "Rage Incarnate", ["people:0|3"]),
    ("Lancer", "basic", 15, 1.3, 0.0, "-", 1.2, [("Charge", "war", ["Couched Lance", "Thunder of Hooves", "Breaking Charge", "Unstoppable"]),
        ("Horseman", "phys", ["Saddle-born", "Wheel and Strike", "Mounted Archery", "Centaur's Grace"]), ("Banner", "lead", ["Pennant", "Squadron", "Wing Commander", "Host of Horse"])], "Lance of the Realm", []),
    ("Elementalist", "basic", 15, 0.4, 1.4, "arcane", 0.8, [("Fire and Frost", "magic", ["Twin Flames", "Cold Heart", "Searing Ice", "Balance of Extremes"]),
        ("Storm Hand", "magic", ["Static", "Arcing", "Chain Lightning", "Eye of the Storm"]), ("Earth and Air", "guard", ["Stone Skin", "Wind Wall", "Living Earth", "Sky and Stone"])], "Master of Elements", ["class:Wizard|Druid|Shaman"]),
    ("Enchanter", "basic", 15, 0.3, 1.3, "arcane", 0.8, [("Beguiler", "intrigue", ["Sweet Voice", "Hidden Suggestion", "Pliant Will", "Puppeteer"]),
        ("Glamour", "magic", ["False Face", "Charming Air", "Dazzle", "Grand Illusion"]), ("Ward-weaver", "guard", ["Little Wards", "Mind Ward", "Layered Wards", "Fortress of Mind"])], "Heart's Master", []),
    ("Oracle", "basic", 15, 0.4, 1.3, "divine", 0.9, [("Foresight", "magic", ["Omen", "Portent", "Prophecy", "Seer of Ages"]),
        ("Counsel", "lead", ["Wise Word", "Kingmaker", "Voice of the Gods", "Throne's Conscience"]), ("Blessed", "hp", ["Charmed Life", "Fate's Favour", "Turned Blade", "Spared by Heaven"])], "Mouth of the Gods", ["class:Priest|Shaman"]),
    ("Geomancer", "basic", 15, 0.6, 1.2, "nature", 1.1, [("Stone", "guard", ["Stone Skin", "Earth Wall", "Mountain's Heart", "Unshaken Earth"]),
        ("Ley", "magic", ["Ley Sense", "Ley Tap", "Ley Storm", "Heart of the Land"]), ("Delver", "delve", ["Tunnel Sense", "Cave Lore", "Deep Roads", "Underking"])], "Lord of the Deep Earth", ["class:Druid|Runesmith|Shaman"]),
    ("Hexer", "basic", 15, 0.3, 1.3, "necromancy", 0.8, [("Curses", "magic", ["Evil Eye", "Bad Luck", "Withering Curse", "Ruinous Hex"]),
        ("Whispers", "intrigue", ["Rumour", "Poisoned Word", "Fear in the Night", "Unseen Hand"]), ("Grudge", "vs_monster", ["Mark the Foe", "Hunter's Curse", "Doomed Prey", "Inescapable"])], "Weaver of Misfortune", []),
    ("Medium", "basic", 15, 0.3, 1.3, "spirit", 0.9, [("Voices", "magic", ["Listening", "Ghost Speech", "Chorus of the Dead", "Voice of Ages"]),
        ("Guides", "hp", ["Spirit Guide", "Warning Touch", "Guardian Shade", "Host of Guardians"]), ("Binding", "vs_monster", ["Lay to Rest", "Banish", "Bind the Restless", "Gate of Souls"])], "Bridge of Worlds", ["class:Shaman|Priest|Necromancer"]),
    ("Monk", "basic", 15, 1.3, 0.3, "-", 1.1, [("Open Hand", "phys", ["Palm Strike", "Flurry", "Pressure Points", "Quivering Palm"]),
        ("Stillness", "hp", ["Breath", "Iron Body", "Diamond Soul", "Timeless Body"]), ("Swift", "guard", ["Fleet Foot", "Deflect", "Wind Step", "Empty Space"])], "Perfect Self", []),
    ("Bard", "basic", 15, 0.6, 0.9, "spirit", 0.9, [("Song", "lead", ["Rousing Song", "Ballad", "Anthem", "Song of the Ages"]),
        ("Lore", "magic", ["Old Tales", "Lore of Names", "Secret History", "Keeper of Songs"]), ("Charm", "intrigue", ["Silver Tongue", "Crowd's Darling", "Court Favourite", "Heart of the Hall"])], "Voice Remembered", []),
    ("Beastmaster", "basic", 15, 1.1, 0.4, "nature", 1.1, [("Pack", "vs_monster", ["Hound", "Wolf-pack", "Great Beasts", "Lord of Beasts"]),
        ("Tamer", "lead", ["Gentle Hand", "Break the Wild", "Mount of Legend", "Dragon-tamer"]), ("Wild", "phys", ["Animal Sense", "Claw and Fang", "Feral", "One with the Pack"])], "Master of the Wild", ["class:Ranger|Druid"]),
    ("Assassin", "basic", 15, 1.3, 0.2, "-", 0.9, [("Knife", "intrigue", ["Quiet Blade", "Vital Strike", "Death Blow", "One Cut"]),
        ("Poison", "phys", ["Tainted Edge", "Venom-maker", "Slow Death", "Perfect Poison"]), ("Shadow", "delve", ["Unseen", "Night Walk", "Ghost", "Nobody"])], "Black Feather", ["class:Rogue"]),
    ("Alchemist", "basic", 15, 0.3, 1.0, "nature", 0.9, [("Elixirs", "hp", ["Tonic", "Draught", "Panacea", "Elixir of Life"]),
        ("Fire-water", "war", ["Firepot", "Alchemist's Fire", "Bottled Storm", "Sea of Flame"]), ("Transmutation", "equip", ["Refine", "Purify Metal", "Base to Noble", "Philosopher's Hand"])], "Great Work", ["skill:Alchemy:20"]),
    ("Artificer", "basic", 15, 0.6, 0.9, "rune", 1.0, [("Wondrous", "equip", ["Tinker", "Clockwork", "Wondrous Device", "Masterwork Engine"]),
        ("Infusion", "magic", ["Charge", "Infuse", "Deep Infusion", "Living Device"]), ("Golemwright", "guard", ["Servitor", "Iron Guard", "Brass Colossus", "Engine of War"])], "Maker of Wonders", ["skill:Smithing:20"]),
    ("Scribe", "basic", 15, 0.2, 1.0, "arcane", 0.8, [("Scrolls", "magic", ["Fair Hand", "Scrollwright", "Bound Words", "Living Script"]),
        ("Archive", "tier", ["Catalogue", "Library", "Great Library", "All-Knowing"]), ("Seals", "guard", ["Wax Seal", "Warded Letter", "Sealed Vault", "Unopenable"])], "Keeper of Words", ["attr:lrn:12"]),
    ("Commander", "basic", 15, 1.1, 0.0, "-", 1.1, [("Tactics", "war", ["Drill", "Flanking", "Double Envelopment", "Perfect Battle"]),
        ("Logistics", "lead", ["Supply", "Forced March", "Living off the Land", "Endless Host"]), ("Inspire", "phys", ["Steady", "Hold Fast", "Valour", "Heroic Host"])], "Victor of a Hundred Fields", ["attr:mar:12"]),
    # ---- advanced job callings (up to 10 levels)
    ("Templar", "advanced", 10, 1.3, 0.8, "divine", 1.3, [("Oath", "phys", ["Sworn", "Smite", "Holy Strike", "Judgement"]),
        ("Aegis", "guard", ["Blessed Shield", "Aura of Faith", "Sanctified", "Shield of Heaven"]), ("Crusade", "war", ["Pilgrim", "Crusader", "Holy Host", "War of Heaven"])], "Sword of the Faith", ["class:Knight|Priest", "trait:zealous|just|kind", "level:30"]),
    ("Inquisitor", "advanced", 10, 0.9, 0.9, "divine", 1.0, [("Hunt", "intrigue", ["Suspicion", "Interrogate", "Truth-sense", "None Hide"]),
        ("Purge", "vs_monster", ["Witch-finder", "Unmasker", "Breaker of Covens", "Scourge"]), ("Zeal", "magic", ["Burning Faith", "Holy Fire", "Pyre", "Purifying Flame"])], "Hammer of Heresy", ["class:Priest|Templar", "trait:zealous", "level:30"]),
    ("Stormcaller", "advanced", 10, 0.5, 1.5, "spirit", 0.9, [("Lightning", "magic", ["Spark", "Thunderclap", "Chain Storm", "Wrath of Skies"]),
        ("Winds", "war", ["Gust", "Gale", "Hurricane", "World-wind"]), ("Sky", "hp", ["Cloud Walk", "Storm Body", "Eye of Calm", "Sky Sovereign"])], "Voice of the Storm", ["class:Shaman|Elementalist|Druid", "tier:4"]),
    ("Pyromancer", "advanced", 10, 0.4, 1.6, "arcane", 0.8, [("Flame", "magic", ["Kindle", "Inferno", "Firestorm", "Heart of the Sun"]),
        ("Ash", "war", ["Burning Ground", "Smoke", "Ash and Cinder", "Land of Ash"]), ("Phoenix", "hp", ["Warm Blood", "Rise from Ash", "Burning Life", "Undying Flame"])], "Living Flame", ["class:Wizard|Elementalist", "tier:4"]),
    ("Chronomancer", "advanced", 10, 0.3, 1.5, "arcane", 0.8, [("Haste", "phys", ["Quicken", "Hasten", "Racing Hours", "Outside Time"]),
        ("Delay", "guard", ["Slow", "Stall", "Frozen Moment", "Stopped Clock"]), ("Foresight", "tier", ["Glimpse", "Read the Hour", "Many Futures", "Master of Hours"])], "Keeper of Hours", ["class:Wizard", "tier:6", "attr:lrn:16"]),
    ("Diviner", "advanced", 10, 0.2, 1.4, "arcane", 0.8, [("Sight", "intrigue", ["Far Glance", "Scrying", "True Sight", "All-Seeing"]),
        ("Lore", "tier", ["Read Signs", "Deep Lore", "Hidden Truths", "Truth of the World"]), ("Warning", "hp", ["Danger Sense", "Uncanny", "Never Surprised", "Fated to Live"])], "Eye That Sees All", ["class:Wizard|Oracle", "tier:4"]),
    ("Illusionist", "advanced", 10, 0.2, 1.4, "arcane", 0.8, [("Phantasm", "magic", ["Figment", "Phantom", "Waking Dream", "World of Lies"]),
        ("Veil", "intrigue", ["Disguise", "Unseen", "Thousand Faces", "No One"]), ("Mirror", "guard", ["Double", "Mirror Image", "Hall of Mirrors", "Endless Selves"])], "Lord of Seeming", ["class:Wizard|Enchanter", "tier:3"]),
    ("Soulbinder", "advanced", 10, 0.3, 1.5, "necromancy", 0.9, [("Souls", "magic", ["Soul Sight", "Soul Snare", "Soul Furnace", "Soul Sovereign"]),
        ("Bindings", "lead", ["Bound Servant", "Soul-bound Host", "Chained Legion", "Lord of the Bound"]), ("Phylactery", "hp", ["Anchor", "Soul Ward", "Second Vessel", "Undying"])], "Master of Souls", ["class:Necromancer|Medium", "tier:5"]),
    ("Gravewarden", "advanced", 10, 1.3, 0.8, "necromancy", 1.3, [("Grave Blade", "phys", ["Cold Steel", "Life-reaver", "Grave Strike", "Death's Edge"]),
        ("Barrow Guard", "guard", ["Bone Shield", "Barrow Armour", "Tomb Wall", "Gate of the Dead"]), ("Dread", "war", ["Chill Presence", "Terror", "Army of Dread", "Lord of Fear"])], "Warden of the Dead", ["class:Knight|Necromancer|Warrior", "tier:3", "level:30"]),
    ("Warden", "advanced", 10, 1.1, 0.8, "nature", 1.2, [("Grove", "guard", ["Thorn Hedge", "Grove Ward", "Living Wall", "Forest Keep"]),
        ("Hunter", "vs_monster", ["Tracker", "Beast-bane", "Slayer of the Wild", "Bane of Monsters"]), ("Roots", "hp", ["Deep Roots", "Bark Skin", "Oakheart", "Ancient Wood"])], "Keeper of the Wild", ["class:Ranger|Druid", "level:25"]),
    ("Spellsword", "advanced", 10, 1.3, 1.1, "arcane", 1.1, [("Blade-song", "phys", ["Charged Edge", "Spell Strike", "Blade Storm", "Arcane Edge"]),
        ("Arcane Armour", "guard", ["Mage Armour", "Spell Shield", "Warded Steel", "Mage Knight"]), ("Battle-cast", "magic", ["Quick Cast", "Strike and Spell", "War-mage", "Unbroken Casting"])], "Blade and Word", ["class:Warrior|Knight|Duelist", "class:Wizard|Elementalist"]),
    ("Runecarver", "advanced", 10, 0.9, 1.1, "rune", 1.1, [("Deep Runes", "equip", ["Cut Deep", "Bound Rune", "Rune-chain", "Rune of Ages"]),
        ("Ward Runes", "guard", ["Ward-mark", "Rune Wall", "Rune Fortress", "Unbreakable Rune"]), ("War Runes", "war", ["Battle-mark", "Rune Banner", "Rune Host", "Rune of Victory"])], "Master of the Old Runes", ["class:Runesmith", "skill:Smithing:40"]),
    ("Plaguelord", "advanced", 10, 0.6, 1.3, "necromancy", 1.0, [("Contagion", "magic", ["Fever Touch", "Spreading Rot", "Black Breath", "Great Dying"]),
        ("Carrier", "hp", ["Immune", "Plague Body", "Living Sickness", "Pestilence Made Flesh"]), ("Blight", "war", ["Tainted Wells", "Blighted Fields", "Rot of Armies", "Death of Nations"])], "Bringer of Plagues", ["class:Necromancer|Hexer", "trait:cruel", "tier:4"]),
    # ---- rare callings (up to 5 levels)
    ("Starcaller", "rare", 5, 0.4, 1.8, "arcane", 0.8, [("Stars", "magic", ["Starlight", "Falling Star", "Rain of Stars", "Sky's End"]),
        ("Orbit", "tier", ["Star Map", "Heavenly Order", "Music of Spheres", "Keeper of Heavens"]), ("Void", "guard", ["Starless", "Void Ward", "Cold Between", "The Great Dark"])], "Herald of the Sky", ["tier:8", "attr:lrn:20", "talent:8"]),
    ("Dawnbringer", "rare", 5, 1.0, 1.6, "divine", 1.4, [("Dawn", "magic", ["First Light", "Sunrise", "Noon", "Unending Day"]),
        ("Mercy", "hp", ["Gentle Hand", "Healer's Grace", "Life-giver", "Undeath's End"]), ("Hope", "lead", ["Kindled Heart", "Hope of Nations", "Light of the World", "Saviour"])], "Bearer of Dawn", ["tier:7", "trait:kind|compassionate|just", "renown:800"]),
    ("Worldsinger", "rare", 5, 0.5, 1.7, "nature", 1.2, [("Song of Earth", "magic", ["Hum", "Chorus of Stone", "Song of Mountains", "Song of the World"]),
        ("Growth", "hp", ["Green Blood", "Bloom", "Forest Heart", "World-tree"]), ("Seasons", "tier", ["Turning Year", "Seasons' Keeper", "Weather-lord", "Mother of Seasons"])], "Voice of the World", ["tier:7", "class:Druid|Archdruid|Geomancer"]),
    ("Thousand-Hands", "rare", 5, 1.7, 0.4, "-", 1.3, [("Many Blows", "phys", ["Double Strike", "Hundred Cuts", "Blur of Steel", "Thousand Blows"]),
        ("Mastery", "equip", ["Any Weapon", "Weapon-sage", "Arms of Legend", "Every Blade Mine"]), ("Calm", "guard", ["Still Mind", "Perfect Guard", "Unbroken", "Untouchable"])], "Hands of a Thousand Masters", ["level:80", "class:Duelist|Warrior|Monk"]),
    ("Kingbreaker", "rare", 5, 1.4, 0.4, "-", 1.2, [("Usurper", "intrigue", ["Whisper Campaign", "Turned Guard", "Palace Coup", "Crown in Hand"]),
        ("Conqueror", "war", ["Iron Host", "Conquest", "Empire's Blade", "Worldbreaker"]), ("Tyrant", "lead", ["Fear", "Iron Rule", "Terror", "Absolute"])], "Breaker of Crowns", ["trait:ambitious", "renown:1000", "deed:war:10"]),
    ("Lorekeeper", "rare", 5, 0.2, 1.5, "arcane", 0.9, [("Every Book", "tier", ["Reader", "Scholar", "Sage", "Living Library"]),
        ("First Words", "magic", ["True Names", "First Speech", "Words of Making", "Word of Unmaking"]), ("Memory", "intrigue", ["Never Forgets", "Memory Palace", "Mind of Ages", "Remembers All"])], "Keeper of All Lore", ["attr:lrn:22", "attr:lore:20", "tier:6"]),
    # ---- more lines of beings from beyond the world
    ("Lich-born", "racial", 10, 0.5, 1.7, "necromancy", 1.0, [("Phylactery", "hp", ["Soul Vessel", "Hidden Heart", "Return from Ash", "Undying Mind"]),
        ("Necromantic Mastery", "magic", ["Cold Intellect", "Grave Lore", "Death's Scholar", "Master of Unlife"]), ("Aura of Dread", "war", ["Chill", "Fearful Presence", "Despair", "Lord of Terror"])], "Deathless Mind", ["race"]),
    ("Archlich", "racial", 10, 0.5, 1.9, "necromancy", 1.1, [("Grave Dominion", "lead", ["Command the Dead", "Legion", "Undead Host", "Empire of Bones"]),
        ("Negative Font", "magic", ["Well of Death", "Black Font", "Unmaking Touch", "Heart of Unlife"]), ("Eternal", "tier", ["Ageless", "Timeless", "Beyond Mortality", "World's Last Witness"])], "Undying Sovereign", ["race", "class:Lich-born"]),
    ("Lich-Emperor", "racial", 5, 0.5, 2.0, "necromancy", 1.2, [("Crown of Bone", "lead", ["Bone Throne", "Death's Court", "Kingdom of the Dead", "Emperor of Graves"]),
        ("Endless Night", "magic", ["Night Eternal", "Black Sun", "End of Days", "Silence of Worlds"]), ("Ashen Body", "hp", ["Ash Form", "Unbreakable Bone", "Undying Frame", "No End"])], "The Bone Crown", ["race", "class:Archlich", "level:80"]),
    ("Vampire", "racial", 10, 1.3, 0.9, "necromancy", 1.2, [("Blood", "hp", ["Thirst", "Blood Heal", "Crimson Feast", "Blood Without End"]),
        ("Predator", "phys", ["Fangs", "Night Speed", "Unholy Strength", "Apex Hunter"]), ("Mist", "intrigue", ["Mist Form", "Bat Swarm", "Shadow Step", "Lord of Night"])], "Blood Eternal", ["race"]),
    ("Vampire Lord", "racial", 10, 1.4, 1.1, "necromancy", 1.3, [("Thralls", "lead", ["First Thrall", "Blood Bond", "Night Court", "Blood Dominion"]),
        ("Crimson Arts", "magic", ["Blood Lance", "Crimson Storm", "Blood Rain", "Sea of Blood"]), ("Undying", "hp", ["Regrowth", "Rise at Dusk", "Unkillable", "Eternal Night"])], "Lord of the Night Court", ["race", "class:Vampire"]),
    ("Elder Vampire", "racial", 5, 1.5, 1.2, "necromancy", 1.4, [("Ancient Blood", "phys", ["Old Strength", "Ancient Speed", "Immortal Might", "Eldest Blood"]),
        ("Sovereign", "lead", ["Blood Throne", "Night Empire", "Crimson Crown", "Mother of Night"]), ("Sunless", "guard", ["Shroud", "Sunward", "Day-walker", "Night Unending"])], "The Eldest Blood", ["race", "class:Vampire Lord", "level:80"]),
    ("Demon", "racial", 10, 1.2, 1.2, "arcane", 1.2, [("Hellfire", "magic", ["Brimstone", "Hellflame", "Black Fire", "Fire Below"]),
        ("Infernal Might", "phys", ["Horns", "Claws", "Pit-strength", "Fury Below"]), ("Contracts", "intrigue", ["Bargain", "Soul Price", "Binding Pact", "Lord of Bargains"])], "Fallen Below", ["race"]),
    ("Greater Demon", "racial", 10, 1.3, 1.4, "arcane", 1.3, [("Legions", "lead", ["Imps", "Hellhounds", "Infernal Legion", "Host of the Pit"]),
        ("Corruption", "intrigue", ["Whisper of Sin", "Tempt", "Corrupt", "Fall of Saints"]), ("Infernal Body", "hp", ["Hide of Brass", "Burning Blood", "Unholy Vigour", "Body of the Pit"])], "Lord of a Circle", ["race", "class:Demon"]),
    ("Arch-Fiend", "racial", 5, 1.4, 1.6, "arcane", 1.4, [("Throne Below", "lead", ["Fiend-court", "Infernal Throne", "Duke of Hell", "Sovereign Below"]),
        ("Ruin", "magic", ["Ruin", "Hellstorm", "Burning World", "Abyss Opened"]), ("Wings of Night", "guard", ["Dark Wings", "Shroud of Smoke", "Pit-ward", "Untouchable Evil"])], "Prince of the Pit", ["race", "class:Greater Demon", "level:80"]),
    ("Succubus", "racial", 10, 0.9, 1.3, "arcane", 1.0, [("Allure", "intrigue", ["Glance", "Desire", "Heart's Chain", "Ruin of Kings"]),
        ("Dreams", "magic", ["Dream Walk", "Sweet Dream", "Dream Prison", "Lady of Dreams"]), ("Wings", "hp", ["Night Flight", "Soft Landing", "Untouchable", "Dark Grace"])], "Queen of Desire", ["race"]),
    ("Dark Elf", "racial", 10, 1.0, 1.1, "nature", 1.0, [("Dusk-sight", "intrigue", ["Dark Vision", "Unseen", "Silent Step", "Shadow of the Wood"]),
        ("Deepwood", "magic", ["Deepwood Lore", "Night Bloom", "Black Root", "Heart of the Deep Forest"]), ("Huntress", "vs_monster", ["Snare", "Beast-sense", "Night Hunt", "Lord of the Hunt"])], "Child of the Deep Wood", ["race"]),
    ("Ghoul", "racial", 10, 1.3, 0.4, "necromancy", 1.2, [("Hunger", "phys", ["Gnaw", "Paralysing Claw", "Feeding Frenzy", "Endless Hunger"]),
        ("Pack", "war", ["Pack", "Grave Pack", "Charnel Horde", "Host of the Hungry"]), ("Carrion", "hp", ["Carrion Feast", "Rot-proof", "Bone Mend", "Unkillable"])], "Lord of the Hungry", ["race"]),
    ("Wraith", "racial", 10, 0.6, 1.4, "spirit", 0.9, [("Incorporeal", "guard", ["Mist Body", "Through Walls", "Untouchable", "Shade"]),
        ("Life-drain", "magic", ["Chill Touch", "Drain", "Soul Theft", "Hollowing"]), ("Haunting", "intrigue", ["Whispers", "Haunt", "Possession", "Lord of Ghosts"])], "Shade Eternal", ["race"]),
    ("Doppelganger", "racial", 10, 1.0, 1.0, "arcane", 1.1, [("Thousand Faces", "intrigue", ["Mimic", "Borrowed Face", "Stolen Life", "Anyone"]),
        ("Mirror Skill", "phys", ["Copied Art", "Mirrored Blade", "Every Skill", "Perfect Copy"]), ("Mind-read", "magic", ["Surface Thought", "Read Memory", "Wear the Mind", "Become"])], "The Faceless", ["race"]),
    ("Werebeast", "racial", 10, 1.5, 0.3, "nature", 1.4, [("Change", "phys", ["Half-form", "Beast Form", "Hybrid", "Primal Form"]),
        ("Moon", "hp", ["Moon-blessed", "Silver's Bane", "Regrowth", "Moon-eternal"]), ("Pack", "war", ["Pack-call", "Blood-pack", "Moon Host", "Lord of the Pack"])], "Moon-King", ["race"]),
    ("Gargoyle", "racial", 10, 1.3, 0.6, "rune", 1.6, [("Stone", "guard", ["Stone Skin", "Statue-still", "Living Rock", "Mountain Heart"]),
        ("Watcher", "intrigue", ["Watchful", "Unsleeping", "Thousand-year Watch", "Eye of Stone"]), ("Dive", "phys", ["Stone Wings", "Dive", "Falling Stone", "Avalanche"])], "Eternal Watcher", ["race"]),
    ("Arachne", "racial", 10, 1.2, 0.9, "nature", 1.2, [("Silk", "guard", ["Web", "Silk Armour", "Web Fortress", "Silk Kingdom"]),
        ("Venom", "phys", ["Bite", "Paralysing Venom", "Killing Venom", "Queen's Venom"]), ("Weaver", "equip", ["Silk-weaver", "Fine Cloth", "Spell-silk", "Loom of Fate"])], "Queen of Webs", ["race"]),
    # ---- the racial lines of beings from beyond the world (taken only by them)
    ("Barrow-Wight", "racial", 10, 0.9, 1.0, "necromancy", 1.1, [("Cold Flesh", "hp", ["Chill", "Grave-cold", "Deathless", "Undying"]),
        ("Barrow", "guard", ["Tomb Sense", "Barrow Ward", "Grave Keep", "Halls of the Dead"]), ("Hunger", "phys", ["Life-taste", "Drain", "Feast", "Endless Hunger"])], "Grave-risen", ["race"]),
    ("Grave Lord", "racial", 10, 0.8, 1.4, "necromancy", 1.1, [("Dominion", "lead", ["Lesser Dead", "Grave Host", "Legion", "Sovereign of Graves"]),
        ("Death-sight", "magic", ["Soul Sight", "Death's Eye", "Unlife", "Black Will"]), ("Bone Armour", "guard", ["Ossuary Skin", "Bone Mail", "Charnel Fortress", "Throne of Bones"])], "Lord Among the Dead", ["race", "class:Barrow-Wight"]),
    ("Hollow King", "racial", 5, 0.8, 1.8, "necromancy", 1.2, [("Crown of Ash", "tier", ["Ashen Crown", "Hollow Throne", "Empty Heaven", "King of Nothing"]),
        ("Endless", "hp", ["No Breath", "No Heart", "No End", "Beyond Death"]), ("Fear", "war", ["Aura of Dread", "Despair", "Ruin of Hope", "End of Nations"])], "The Hollow Crown", ["race", "class:Grave Lord", "level:80"]),
    ("Nightborn", "racial", 10, 1.2, 0.9, "necromancy", 1.1, [("Blood", "hp", ["Blood-thirst", "Blood Heal", "Red Feast", "Blood Eternal"]),
        ("Night", "intrigue", ["Mist Form", "Night Eyes", "Shadow Step", "Lord of Night"]), ("Thrall", "lead", ["Thrall", "Blood Bond", "Night Court", "Blood Dominion"])], "Blood Eternal", ["race"]),
    ("Fiend-born", "racial", 10, 1.1, 1.2, "arcane", 1.2, [("Hellfire", "magic", ["Brimstone", "Hellflame", "Black Fire", "Fire Below"]),
        ("Pact", "intrigue", ["Bargain", "Soul Price", "Binding Pact", "Lord of Bargains"]), ("Horn and Wing", "phys", ["Horns", "Wings", "Infernal Might", "Pit-strength"])], "Prince Below", ["race"]),
    ("Angel-born", "racial", 10, 1.1, 1.3, "divine", 1.2, [("Halo", "magic", ["Light", "Radiance", "Choir", "Heaven's Fire"]),
        ("Wings", "hp", ["Feathered", "Soaring", "Heaven's Shield", "Seraph"]), ("Judgement", "phys", ["Blade of Light", "Smite", "Judgement", "Wrath of Heaven"])], "Throne of Light", ["race"]),
    ("Ooze-kin", "racial", 10, 1.0, 0.8, "-", 1.6, [("Shapeless", "hp", ["Soft", "Split", "Reform", "Endless Body"]),
        ("Devour", "phys", ["Engulf", "Dissolve", "Absorb", "Devour All"]), ("Mimic", "intrigue", ["Copy Shape", "Borrowed Face", "Perfect Mimic", "Anyone"])], "The Living Deep", ["race"]),
    ("Hive-kin", "racial", 10, 1.3, 0.5, "-", 1.3, [("Chitin", "guard", ["Shell", "Carapace", "Adamant Shell", "Living Fortress"]),
        ("Swarm", "war", ["Brood", "Swarm", "Hive Host", "Endless Swarm"]), ("Sting", "phys", ["Mandible", "Venom Sting", "Killing Sting", "Queen's Sting"])], "Hive Sovereign", ["race"]),
    ("Elemental-born", "racial", 10, 1.0, 1.3, "arcane", 1.2, [("Element", "magic", ["Mote", "Flare", "Surge", "Primal"]),
        ("Body of Element", "hp", ["Elemental Body", "Unbound Form", "Endless Element", "Living Element"]), ("Storm", "war", ["Gust", "Blaze", "Tempest", "Cataclysm"])], "Primal Lord", ["race"]),
    ("Dragon-blooded", "racial", 10, 1.4, 1.1, "-", 1.4, [("Scales", "guard", ["Scaled", "Iron Scales", "Dragonhide", "Wyrm Armour"]),
        ("Breath", "magic", ["Smoke", "Breath", "Firestorm", "Breath of Ages"]), ("Hoard", "equip", ["Gold-sense", "Hoarder", "Treasure Lord", "Wyrm's Hoard"])], "Wyrm Sovereign", ["race"]),
    ("Fae-born", "racial", 10, 0.6, 1.4, "nature", 0.9, [("Glamour", "intrigue", ["Fae Charm", "Glamour", "Fae Court", "Queen of Dreams"]),
        ("Wild", "magic", ["Wild Magic", "Fae Fire", "Spring and Winter", "Endless Summer"]), ("Trickster", "hp", ["Slippery", "Here and Gone", "Never Caught", "Unbound"])], "Fae Monarch", ["race"]),
    ("Living Engine", "racial", 10, 1.4, 0.5, "rune", 1.6, [("Frame", "guard", ["Iron Frame", "Steel Frame", "Adamant Frame", "World-engine"]),
        ("Engine", "phys", ["Piston", "Steam", "Rune-core", "Titan Core"]), ("Tireless", "hp", ["No Sleep", "No Food", "No Pain", "No End"])], "Titan Engine", ["race"]),
]

RACES = [
    # (line, its callings in order of evolution, what it is immune to, what harms it more, life (years), in words)
    ("the liches", ["Lich-born", "Archlich", "Lich-Emperor"], ["mind", "death", "disease", "poison", "frost", "necrotic"], ["radiant", "fire"], 0, "mages who cast off their flesh and live on in bone and will"),
    ("the vampires", ["Vampire", "Vampire Lord", "Elder Vampire"], ["death", "disease", "poison", "mind"], ["radiant", "fire"], 0, "blood-drinkers who do not age, do not die of years, and burn in the light"),
    ("the demons", ["Demon", "Greater Demon", "Arch-Fiend"], ["fire", "poison", "disease"], ["radiant"], 0, "beings of the pit, who bargain for souls"),
    ("the succubi", ["Succubus"], ["mind", "poison"], ["radiant"], 0, "demons of desire and dreams"),
    ("the dark elves", ["Dark Elf"], ["sleep"], ["radiant"], 1000, "elves of the deep woods and the dark, keen-eyed and quiet"),
    ("the hungry dead", ["Ghoul"], ["mind", "death", "disease", "poison"], ["radiant", "fire"], 0, "corpse-eaters whose touch freezes the living"),
    ("the wraiths", ["Wraith"], ["mind", "death", "disease", "poison", "force", "stone"], ["radiant"], 0, "ghosts of hate, without bodies, who drink life"),
    ("the doppelgangers", ["Doppelganger"], ["mind"], ["radiant"], 600, "shapeless mimics who can become anyone"),
    ("the werebeasts", ["Werebeast"], ["disease"], ["silver", "fire"], 300, "folk who become beasts under the moon"),
    ("the gargoyles", ["Gargoyle"], ["poison", "disease", "stone"], ["thunder"], 0, "living stone that watches and does not sleep"),
    ("the arachne", ["Arachne"], ["poison"], ["fire"], 400, "spider-folk who weave silk and venom"),
    ("the restless dead", ["Barrow-Wight", "Grave Lord", "Hollow King"], ["mind", "death", "disease", "poison"], ["radiant"], 0, "dead that will not rest: no breath, no age, no fear"),
    ("the night-blooded", ["Nightborn"], ["disease", "poison"], ["radiant", "fire"], 0, "blood-drinkers who do not age and shun the day"),
    ("the fiend-born", ["Fiend-born"], ["fire", "poison"], ["radiant"], 2000, "beings of the fire below"),
    ("the angel-born", ["Angel-born"], ["death", "disease"], ["shadow", "necrotic"], 2000, "beings of light from above"),
    ("the ooze-kin", ["Ooze-kin"], ["mind", "poison", "disease"], ["fire", "frost"], 1500, "living slimes that take any shape"),
    ("the hive-kin", ["Hive-kin"], ["poison"], ["fire"], 300, "insect-folk of shell and sting"),
    ("the elemental-born", ["Elemental-born"], ["poison", "disease", "death"], ["force"], 3000, "living storms, fires and stones"),
    ("the dragon-blooded", ["Dragon-blooded"], ["fire", "mind"], ["frost"], 1500, "dragon-kin of scale and breath"),
    ("the fae-born", ["Fae-born"], ["disease"], ["iron"], 1000, "the folk of the wild and of dreams"),
    ("the living engines", ["Living Engine"], ["mind", "poison", "disease", "death"], ["thunder", "acid"], 0, "made things that woke"),
]


def rust_str(s):
    return '"' + s.replace('"', '\\"') + '"'


def main():
    out = ["// @generated by tools/gen_callings.py: edit the table there, not this file.", "",
           "use crate::tables::Class;", "",
           "/// The callings beyond the world's first twenty classes, appended to `CLASSES` (`tables::CLASSES`) in this order.",
           "#[allow(clippy::large_const_arrays)]",
           f"pub const MORE_CLASSES: [Class; {len(CALLINGS)}] = ["]
    for (name, rank, cap, phys, magic, school, hp, branches, capstone, needs) in CALLINGS:
        assert len(branches) == 3 and all(len(b[2]) == 4 for b in branches), name
        br = ", ".join("({}, {}, [{}])".format(rust_str(b[0]), FX.index(b[1]), ", ".join(rust_str(p) for p in b[2])) for b in branches)
        out.append("    Class {{ name: {}, phys: {}, magic: {}, school: {}, hp: {}, prestige: false, branches: [{}], capstone: {}, fx: &[] }},".format(
            rust_str(name), float(phys), float(magic), SCHOOLS[school], float(hp), br, rust_str(capstone)))
    out.append("];")
    out.append("")
    out.append("/// Each calling's rank, the most levels it holds, and what it asks of whoever takes it up (see `callings`).")
    out.append(f"pub const CALLING_INFO: [(&str, &str, u32, &[&str]); {len(CALLINGS)}] = [")
    for (name, rank, cap, *_rest) in CALLINGS:
        needs = _rest[-1]
        out.append("    ({}, {}, {}, &[{}]),".format(rust_str(name), rust_str(rank), cap, ", ".join(rust_str(n) for n in needs)))
    out.append("];")
    out.append("")
    out.append("/// The racial lines of beings from beyond the world: (line, its callings in order, immune to, harmed more by, lifespan or 0 for")
    out.append("/// ageless, in words).")
    out.append(f"pub const RACES: [(&str, &[&str], &[&str], &[&str], f64, &str); {len(RACES)}] = [")
    for (line, chain, imm, weak, life, words) in RACES:
        out.append("    ({}, &[{}], &[{}], &[{}], {}, {}),".format(rust_str(line), ", ".join(rust_str(c) for c in chain), ", ".join(rust_str(x) for x in imm),
                                                         ", ".join(rust_str(x) for x in weak), float(life), rust_str(words)))
    out.append("];")
    print("\n".join(out))


if __name__ == "__main__":
    main()
