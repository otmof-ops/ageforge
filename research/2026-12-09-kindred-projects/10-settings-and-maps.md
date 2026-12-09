# World settings and player-made maps

This family is games and tools that let a player shape a generated world before it starts (a settings form, presets, a
shareable setup) or give it a hand-drawn land to start from (a palette image, a heightmap, a text grid). Ageforge shares
the problem at the core of all of them: a world grown from a seed has to be founded from a small, exact record, and
every setting or painted map becomes part of that record. The world-settings pull request
([#102](https://github.com/otmof-ops/ageforge/pull/102), rules 45) has 18 settings in five groups (`FIELDS` in
`core/src/settings.rs`), eight presets, and founding on a seven-colour PNG or a letter grid (`core/src/settings.rs`,
`game/src/landfile.rs`, README "A land of your own"). Most of what the family teaches bears on what comes after it.

## The projects

### The Bibites
Léo Caussan; in development since 2017 ([thebibites.com](https://thebibites.com/)); itch.io lists it as "In
development", at 0.6.3.1 (17 March 2026) ([itch.io](https://thebibites.itch.io/the-bibites)).

An artificial-life sandbox whose creatures have evolving neural networks and genes. Its environment is a large set of
simulation settings.

- **Settings animators.** 0.6.3 (27 February 2026) added editable spline curves, each multiplying the base value of any
  number of settings. Its example is fertility swinging around 10 by 5 on a ten-hour cycle ([0.6.3
  devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)). Before that,
  users added a `settingsChangers` list to `settings.bb8settings` by hand ([0.6.2
  devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).
- **Zones with a live estimate.** Since 0.5.0 (December 2022), each placed zone has its own pellet material, size and
  fertility. The panel estimates biomass and pellet count and warns when performance may suffer ([0.5.0
  devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)).
- **Scenarios as the preset.** Scenarios are "a simpler interface on top of the countless parameters", and a tuned
  environment can be saved as one to share ([0.5.0
  devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)). They have been
  shared on the Steam Workshop since 0.6.2 (25 June 2025) ([0.6.2
  devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)).

What its makers learnt: 0.5.0 could change only some parameters mid-run because of "a lot of baking behind the scene",
and seasons arrived years later as a general animator ([0.5.0
devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)). The 0.6.2 and
0.6.3 devlogs fix invalid scenarios and "most settings going negative crashing the game" ([0.6.3
devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)). Bounds came late
and in pieces.

Where it meets Ageforge: Ageforge already varies climate over time (warm and cold ages), so it does not need user
curves. What it lacks is the live estimate.

### Age of Wonders 4: Realm Traits and Templates
Triumph Studios and Paradox Interactive; released 2 May 2023; still getting DLC, most recently The Silver Seas (3
November 2026) ([Wikipedia](https://en.wikipedia.org/wiki/Age_of_Wonders_4)).

A fantasy 4X game in which a world is built from named traits placed in fixed slots, rather than set with sliders.

- **Slots.** There are five categories: Geography, Clime, Inhabitant, Presence and Misc. Each takes one trait, except
  Misc, which took four at launch. Examples: Lava Divide gives two lands joined only underground, and Pretender Kings
  gives three kings "with substantial kingdoms in the midst of a succession war" ([Dev Diary
  4](https://paradoxinteractive.com/games/age-of-wonders-4/news/age-of-wonders-4-dev-diary-4)).
- **Traits as bundles.** A third-party guide describes the details, because the official wiki would not load
  ([Gamepressure](https://www.gamepressure.com/age-of-wonders-4/realm-features/z310b79)):
  - Clime traits are terrain-weight tables with some classes zeroed. Frozen Realm has no temperate, desert or tropical
    provinces.
  - Rule traits carry plain numbers. High Maintenance gives +100% unit upkeep and halves recruitment cost.
  - Traits declare exclusions. Arctic Blizzards cannot appear with Desert Realm.
- **Realm kinds.** Story realms; Challenge realms, "where an interesting set of traits is gathered together"; and Custom
  realms. Pantheon XP unlocks new realms ([Dev Diary
  4](https://paradoxinteractive.com/games/age-of-wonders-4/news/age-of-wonders-4-dev-diary-4)).
- **Templates.** From the Ogre open beta (17 March 2025), every setting on three setup tabs is stored in a template, and
  Misc slots rose to 8 ([Steam](https://steamcommunity.com/app/1669000/discussions/2/501694090336840515)).
- **Unknown Realms** (18 June 2024). Traits start hidden and are revealed in play
  ([Paradox](https://paradoxinteractive.com/games/age-of-wonders-4/news/eldritch-realms-now-available)). According to a
  relay of the patch notes, single slots set to Unknown get a random trait picked "based on the chosen Complexity"
  ([mp1st](https://mp1st.com/news/age-of-wonders-4-update-1-094-582-cast-out-for-mystic-patch-and-eldritch-realms-dlc)).

What its makers learnt:
- A May 2023 bug report said a saved realm kept only its traits, and no developer replied
  ([Steam](https://steamcommunity.com/app/1669000/discussions/1/3828666283445325463)). The fix appeared about 22 months
  later, in the Ogre open beta notes.
- Players could not tell what Complexity did
  ([Steam](https://steamcommunity.com/app/1669000/discussions/0/4758703365057098330)).
- Island maps on small sizes still needed work in October 2024
  ([Steam](https://steamcommunity.com/app/1669000/discussions/2/4692280570914418719)).
- Difficulty also has its own controls. The Griffon Update replaced Handicaps with Tactical AI profiles, set separately
  for Rulers, Free Cities and Marauders
  ([Paradox](https://www.paradoxinteractive.com/games/age-of-wonders-4/news/archon-prophecy-and-griffon-update-out-now)).

Where it meets Ageforge: Ageforge has the numeric layer and presets, but no layer of named traits, no exclusions and no
hidden draw.

### Factorio
Wube Software; early access 2016, 1.0 in 2020, 2.0 and Space Age in 2024; maintained.

- **Resources.** Each has frequency, size and richness on a word scale: none = 0, very low = 1/2, low = 1/√2, normal =
  1, high = √2, very high = 2. Values outside 0 or 1/6 to 6 are "not guaranteed to work as expected"
  ([MapGenSize](https://lua-api.factorio.com/latest/concepts/MapGenSize.html)).
- **Presets** are small sets of overrides on Default. Rich resources sets richness to 200%; Death world raises enemy
  frequency and size to 200% ([Map generator](https://wiki.factorio.com/Map_generator)).
- **The map exchange string** is laid out as a version (short[4]), then the generation settings, then optional runtime
  settings, then a CRC32 over everything before it. Since 0.16 that payload is zlib-compressed, Base64-encoded and
  wrapped in `>>>` and `<<<` ([format](https://wiki.factorio.com/Map_exchange_string_format)). Pasting one gives "a
  complete copy of the map when generated", and the load screen can produce the string for any save ([Map
  generator](https://wiki.factorio.com/Map_generator)). Generation settings are kept apart from runtime settings
  ([MapGenSettings](https://lua-api.factorio.com/latest/concepts/MapGenSettings.html)).

What its makers learnt: the leading version string is "used to determine encoding format", and decoders try zlib first
and fall back to the older rules ([format](https://wiki.factorio.com/Map_exchange_string_format)). Space Age made
resources configurable per planet, and its presets change only the home planet, Nauvis ([Map
generator](https://wiki.factorio.com/Map_generator)).

Where it meets Ageforge: Ageforge already records only the settings that differ from the defaults, which is how
Factorio's presets work. It has no shareable code.

### Freeciv (server settings and scenarios)
Freeciv project; 1996 to present; active, open source.

- **When a setting may change.** Every setting has a class (`sset_class`), and `setting_is_free_to_change()` decides
  when it may change. Map-generation settings are fixed once the map exists; flexible rules can change at any time
  ([settings.c](https://raw.githubusercontent.com/freeciv/freeciv/main/server/settings.c)).
- **Refusals with reasons.** Validators refuse with a reason, for example "You cannot require a map generator when a map
  is loaded." `/show changed` lists only settings that differ from the compiled default
  ([settings.c](https://raw.githubusercontent.com/freeciv/freeciv/main/server/settings.c)).
- **Bounds.** Landmass runs 15 to 85, default 30, and each setting carries help text on what low and high values do
  ([map.h](https://raw.githubusercontent.com/freeciv/freeciv/main/common/map.h)).
- **Scenarios** are savegames with flags. `startpos_nations` uses the map's start positions. `save_random` decides
  whether the random state is saved. `ruleset_caps` lists what a compatible ruleset needs. `handmade` exists because the
  editor may drop properties it does not support
  ([README.scenarios](https://raw.githubusercontent.com/freeciv/freeciv/main/doc/README.scenarios)).

What its makers learnt: the classes "determine what can be changed when", and a third timing case
(`SSET_RULES_SCENARIO`) was needed for preset maps
([settings.c](https://raw.githubusercontent.com/freeciv/freeciv/main/server/settings.c)).

Where it meets Ageforge: Ageforge's land share (15 to 60, default 33) is close to Freeciv's landmass. Its `whole_life`
flag and the settings it sets aside for a given land are the same idea as Freeciv's classes.

### OpenTTD (settings window and heightmaps)
OpenTTD contributors; 2004 to present; 16.0 release candidates as of 8 December 2026
([news](https://www.openttd.org/news/)).

- **Flags on each setting.** Settings carry flags such as `NewgameOnly` ("cannot be changed in a game"), and clicking
  one that cannot be edited shows its help instead
  ([settings_internal.h](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/settings_internal.h)).
- **The settings window.** A restriction dropdown includes "changed against default" and "changed against new game". A
  text filter unfolds the tree, the selected setting shows its default, and Reset all restores the defaults
  ([settings_gui.cpp](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/settings_gui.cpp)).
- **Heightmap import.** Greyscale uses integer weights. The image is fitted to the map with integer maths, centred with
  padding and sampled by nearest neighbour
  ([heightmap.cpp](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/heightmap.cpp)). Edges must be sea at
  least one tile deep, and "the heightmap border can be seen as 2 pixels wide" because pixels are tile corners
  ([wiki](https://wiki.openttd.org/en/Manual/Heightmap)).
- **FixSlopes** lowers any tile 2 or more levels above its lowest processed neighbour, and lowered inner tiles may
  become rock by a random draw, so the repair uses randomness
  ([heightmap.cpp](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/heightmap.cpp)).

What its makers learnt: the 16-band height table was marked "defunct" once more height levels arrived
([wiki](https://wiki.openttd.org/en/Manual/Heightmap)). A `static_assert` keeps the dropdown and its enum the same
length ([settings_gui.cpp](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/settings_gui.cpp)).

Where it meets Ageforge: Ageforge's two-cell rim is deeper than OpenTTD's one tile. Ageforge takes a land only at its
own size.

### Cataclysm: Dark Days Ahead (world options and mapgen)
CleverRaven and contributors; 2013 to present; active.

- **One slider.** A JSON-defined Difficulty slider with six levels, from "Cakewalk?" to "Punish me more!", sets five
  options at once
  ([world_option_sliders.json](https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/data/core/world_option_sliders.json)).
  The options underneath are "purposefully and permanently hidden"
  ([options.cpp](https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/src/options.cpp)).
- **Bad values.** An out-of-range value is reset to the default, and an option missing from an older world is filled
  from today's global defaults
  ([options.cpp](https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/src/options.cpp)).
- **Hand-made map chunks** are rows of characters. Every character must be defined, directly or through a reusable
  palette. Only space and period may be left undefined, and only when a fill terrain or a predecessor mapgen supplies
  the background ([MAPGEN.md](https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/MAPGEN.md)).

Where it meets Ageforge: CDDA's reset and forward fill are safe only because it promises no replay. Ageforge refuses
instead, and its letter grid already rejects an unknown letter, naming the row and column.

### Azgaar's Fantasy Map Generator
Max Haniyeu and contributors; 2017 to present; 1.161.0 (3 December 2026)
([changelog](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Changelog.md)).

A browser map generator for cultures, states, burgs and religions. In 2026 it added an economy, a chronicle, and an
animated Battle Simulator (1.159.0) that replaced the battle simulation present since 1.4 (2020)
([changelog](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Changelog.md)).

- **Randomise unless locked.** Options are drawn afresh for each map unless locked. Maps made before a setting existed
  open with its old implicit value ([Advanced
  options](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Advanced-options)).
- **Seeds are not enough.** The seed URL also needs the options, the canvas size and the same generator version, so an
  exact map is shared as a `.map` file ([URL
  parameters](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/URL-parameters)).
- **Heightmap templates** run one step per line, for example `Range n:1 h:40-50 x:15-85 y:20-80` ([template
  editor](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Heightmap-template-editor.md)).
- **The image converter** quantises the image to a set maximum number of colours (100 by default), and the author
  assigns a height to each. "All unassigned colors will default to ocean." ([Heightmap
  customisation](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Heightmap-customization)).
- **Leaving the heightmap editor** requires at least 200 land cells. Closed depressions are filled, or become lakes when
  they are deep. Erase, Keep (retains most data) and Risk modes reconcile edited terrain with a populated map
  ([Heightmap customisation](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Heightmap-customization)).
- **CSV upload** is strict and previewed. An empty flag or tag cell clears the value ([Data
  import](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Data-import.md)).

What its makers learnt: Risk mode was reworked in 1.155.0. From 1.156.0, loading draws the map from its data. 1.157.0
added fit, zoom and move before an image is converted
([changelog](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Changelog.md)).

Where it meets Ageforge: Ageforge pins a land by a checksum of its cells and keeps `terrain.png`, which is Azgaar's
"share the file" advice. Ageforge's import has no assignment step and no minimum beyond "some land".

### RimWorld
Ludeon Studios; early access 2013, 1.0 in 2018; maintained.

- **Create World.** The same seed keeps landforms, but roads and towns may vary. Rainfall and temperature are three
  words each. Faction counts are set per type, capped at 11 in total, and the screen states what setting one to zero
  removes ([World generation](https://rimworldwiki.com/wiki/World_generation)).
- **Difficulty.** There are six presets plus Custom. Difficulty and storyteller can change mid-game; Commitment mode
  cannot ([Difficulty](https://rimworldwiki.com/wiki/Difficulty)).
- **Scenarios.** The wiki lists scenario parts as Mandatory and Voluntary. The Permanent game and map conditions, and
  the repeating Create incident part, act for the whole game ([Scenario
  system](https://rimworldwiki.com/wiki/Scenario_system)).

Where it meets Ageforge: the seats per people (0 to 16) parallel RimWorld's faction counts. Ageforge refuses a setup
that gives every people zero seats.

### Don't Starve Together
Klei Entertainment; early access from 2014 (public June 2015), full release 21 April 2016; maintained.

- **Two tabs.** World Generation and World Settings, with a copy of each for the caves shard. Options use word scales of
  five, six or eight steps
  ([customisation](https://dontstarve.wiki.gg/wiki/World_Customization_Don%27t_Starve_Together)).
- **Playstyles.** "Each mode has different settings that can later be changed in World Customization."
  ([DST](https://dontstarve.wiki.gg/wiki/Don%27t_Starve_Together)).
- **Retired options.** Disease was removed, and Varg frequency was replaced by Hunt Surprises
  ([customisation](https://dontstarve.wiki.gg/wiki/World_Customization_Don%27t_Starve_Together)).

Where it meets Ageforge: Ageforge uses three-word settings for rainfall, mountains, island chains, weather and
homelands.

### Unciv (map parameters and map files)
yairm210 and contributors; 2017 to present; active.

- **Map parameters.** `resetAdvancedSettings()` resets only the advanced block. A `createdWithVersion` field stamps each
  map. Old booleans survive as legacy getters
  ([MapParameters.kt](https://raw.githubusercontent.com/yairm210/Unciv/master/core/src/com/unciv/logic/map/MapParameters.kt)).
- **Map files.** A map is zipped JSON, and continents are recomputed on every save
  ([MapSaver.kt](https://raw.githubusercontent.com/yairm210/Unciv/master/core/src/com/unciv/logic/files/MapSaver.kt)).
- **Starting locations** are a list of (position, nation, usage) entries. Usage defaults to Player "for maps saved prior
  to this feature", and locations whose nation is not in the ruleset are dropped and reported
  ([TileMap.kt](https://raw.githubusercontent.com/yairm210/Unciv/master/core/src/com/unciv/logic/map/TileMap.kt)).

Where it meets Ageforge: this is a direct model for a seats layer keyed to Ageforge's four peoples.

### Battle for Wesnoth (map format)
Wesnoth project; 2003 to present; active.

- **The grid.** Maps are comma-separated terrain codes in the form base^overlay. A start position is a side number
  followed by a space.
- **Named starts.** Named starting positions exist since 1.13.12. One forum post calls them broken, the wiki author
  disputes that, and the 1.19.12 editor shows only one name per hex.
- **Header keys.** The `usage` and `border_size` header keys were deprecated in 1.13.12 and are now ignored
  ([TerrainCodeWML](https://wiki.wesnoth.org/TerrainCodeWML)).

Where it meets Ageforge: one letter per cell leaves no room for a prefix, so seats would need their own layer.

### REXPaint
Josh Ge (Grid Sage Games); free ASCII art editor; manual read December 2026.

- **The .xp format** is gzip-compressed. From R9 the version is stored as a negative number, so files from before R9,
  which begin with a positive layer count, can be detected and upgraded.
- **Palettes** are text files kept outside the images. GIMP `.gpl` palettes are converted on startup.
- **Exports** include CSV (X, Y, glyph, foreground, background) and a C:DDA export
  ([manual](https://www.gridsagegames.com/rexpaint/manual.txt)).

Where it meets Ageforge: REXPaint is the usual outside editor for terminal maps. Its CSV background colours could go
through Ageforge's nearest-colour rule.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Minecraft Java | Data-driven world presets; game rules editable in play | 1.21.11 renamed rules to match menu labels and inverted some booleans; importing custom settings bypasses presets | [Game rule](https://minecraft.wiki/w/Game_rule), [World preset](https://minecraft.wiki/w/World_preset), [definition](https://minecraft.wiki/w/World_preset_definition) |
| Oxygen Not Included | Five named steps per setting | Every word shows its number (Fasting = 500 kcal) | [Game Settings](https://oxygennotincluded.wiki.gg/wiki/Game_Settings) |
| WorldBox | God game by Maxim Karpenko and MakoMako Limited; 0.51.4 on mobile, 0.51.2 on Steam | World laws added, renamed and removed through 2025, with fixes for laws that did nothing; 0.14.0 named generator templates; 0.21.0 records active mods in world metadata | [changelog](https://www.superworldbox.com/changelog), [FAQ](https://www.superworldbox.com/faq) |
| Provincial (Hearts of Iron IV) | Python map toolset | Writes a debug image locating "x-crossings" (4 provinces meeting), too-small provinces and unfilled areas, most of which the game flags at startup | [README](https://github.com/ThomasSlade/Provincial) |
| Dwarf Fortress world_gen | `[WORLD_GEN]` token blocks | Painted parameter maps live as text inside the settings file | [gist](https://gist.github.com/zkat/e9c685d58610725b0dcd49ade451741e), [Parameter Painter](https://dffd.bay12games.com/file.php?id=323) |
| PerfectWorld2 (Civ IV) | Map script with its own start placement | Scores each start by the usable land around it and sweetens weak ones; warns that without its placement "on larger maps you might find things to be grossly unfair" | [CivFanatics](https://forums.civfanatics.com/threads/map-script-perfectworld2-py.310891/) |
| Tiled | General tile map editor | CSV or Base64 layers (gzip, zlib, or zstd where built in); typed properties; heavy for a seven-terrain grid | [TMX reference](https://doc.mapeditor.org/en/stable/reference/tmx-map-format/) |
| WorldPainter | Minecraft map painter by pepsoft.org | Importing an existing world marks chunks with built blocks read-only and merges around them | [FAQ](https://www.worldpainter.net/trac/wiki/FAQ) |
| ETOPO 2022, Natural Earth | Global relief grids; public-domain base maps | Sources for an Earth preset; Natural Earth needs no permission | [ETOPO](https://www.ncei.noaa.gov/products/etopo-global-relief-model), [terms](https://www.naturalearthdata.com/about/terms-of-use/) |

## What holds across the family

- **When a setting acts is data on the setting.** Freeciv attaches a class to each, OpenTTD a `NewgameOnly` flag, DST a
  tab, and RimWorld locks only Commitment mode.
- **Presets are overrides on the defaults.** Factorio's presets are named deltas from Default, RimWorld's Custom
  difficulty starts from Strive to survive, and ONI's custom settings start from the mode's values. AoW4's traits and
  CDDA's slider levels are named bundles of settings. Minecraft treats a preset as a starting point, not as the world's
  identity.
- **Words carry numbers.** Factorio pairs each word with a number on a geometric scale, and ONI shows a number beside
  each word; CDDA uses named levels. DST uses five to eight word steps without numbers.
- **A seed is not a share code.** Azgaar and RimWorld say so outright. Factorio ships a string and Azgaar a file, and
  Freeciv makes saving the random state an explicit choice.
- **Formats carry versions and retire keys.** Factorio's version string, REXPaint's negative version, OpenTTD's defunct
  table, Wesnoth's ignored headers, Minecraft's renames, DST's removed options, Unciv's legacy getters and Azgaar's
  implicit old values all show it.
- **Bounds and validation.** Freeciv refuses with reasons and CDDA resets bad values. Bounds came late in the Bibites,
  which crashed on negative settings, and WorldBox shipped laws that did nothing.
- **Imports force a sea edge and repair what they can.** OpenTTD forces a sea rim and lowers steep tiles. Azgaar turns
  unassigned colours to ocean and fills or floods depressions. Wesnoth stores its border in the file.
- **Start positions are data, not left to the generator.** Unciv keeps a separate list of starting locations and Freeciv
  has `startpos_nations`; Wesnoth puts them inline in the terrain grid as a side prefix.
- **Starts can be scored.** PerfectWorld2 places starts itself, scores each by the usable land around it and sweetens
  weak ones ([CivFanatics](https://forums.civfanatics.com/threads/map-script-perfectworld2-py.310891/)).

## Where Ageforge stands

Already ahead (checked in the world-settings pull request, rules 45):

- **Refuses, never resets.** `WorldSettings::set` refuses an out-of-range value with the allowed range, and `from_meta`
  refuses an unknown key (`core/src/settings.rs`). CDDA resets bad values and fills missing ones from today's defaults.
- **Only differences are recorded, and presets are stored as values.** "A preset that is changed later cannot change a
  world already founded under it" (`settings.rs`, `preset`).
- **Timing is per setting.** Each `Field` has `whole_life`, and the lifetime part (`Limits`) lives in the snapshot. On a
  given land the five land-shaping settings are set aside and the run names them, which is Freeciv's third timing case
  already built.
- **An unedited export founds the same world.** `make_world` draws the seed's own land and then sets it aside, so later
  draws do not move. A test runs both worlds to year 25 (`core/tests/settings.rs`). The one exception is told: a land
  grown under `landmasses` or `island_chains`, which also move the seed's draws, founds a sibling world on the same
  land, and `map export` says so. Azgaar cannot promise this.
- **A land is pinned by its cells.** `cells_hash` gives the same mark for the PNG and the letter grid of one land, and
  the world keeps `terrain.png`.
- **The land share is cut by a quantile of elevation** (`core/src/geography.rs`), so the share asked for is the share
  cut, before the rim of sea and the channels between landmasses take theirs (about 32% of the map at 33%). Azgaar fixes
  sea level at an absolute height of 20.
- **The import report already covers** the four commonest off-palette colours with pixel counts and the terrain each
  became, land drowned by the rim, landmass counts, a missing continent, the places where land meets other land only at
  a corner and is a landmass apart (counted, with the first named), and a word on soft brushes past one off-palette
  pixel in fifty (`game/src/landfile.rs` `report`).
- **Export is an indexed PNG** in the seven colours. The import palette is a constant of its own, tied to the display
  colours by a test.
- **Byte-for-byte replay with a verify command, a calibration report and nudges** have no counterpart in the projects
  compared (Azgaar, RimWorld, AoW4, CDDA, Unciv); Freeciv only lets a scenario save its random state
  ([README.scenarios](https://raw.githubusercontent.com/freeciv/freeciv/main/doc/README.scenarios)).

What the family does that Ageforge lacks:

- **No shareable setup code.**
- **Words without numbers.** The words show no numbers. `limits()` maps weather "mild" to 50% eruptions and 70% swing,
  but the field shows only the word.
- **No table for renamed or retired keys.**
- **No cross-setting checks and no estimate.** `check()` tests each field alone, and there is no estimate of start size
  or run time.
- **No seats layer, debug picture or minimum land** beyond "some land".
- **Limited image input.** It has no elevation import (greys are read as the nearest colour) and no fit for images of
  other sizes.
- **No named-trait layer,** no exclusions, and no "random unless locked" draw.

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| A world setup code: version, size, seed, rules version, non-default settings and land checksum, then a CRC, compressed and Base64-encoded with the version and CRC inside the payload as [Factorio](https://wiki.factorio.com/Map_exchange_string_format) does; offered for any world | Factorio, Azgaar, The Bibites | `game/src/session.rs`, CLI, new-world form | 4 | M | A code cannot carry a drawn land: it must name the checksum and refuse without the file. Say plainly when current rules found another world |
| Numbers beside words; optionally Factorio's √2 scale for percentage settings | Factorio, DST, ONI | `settings.rs` `Kind::Words`, form | 4 | S | Changing a scale changes outcomes: rules bump |
| Key aliases and retirements tied to the rules version | Minecraft, DST, Unciv, CDDA | `settings.rs` `from_meta` | 4 | S | A missing key must pin the founding value, never today's default; add a golden test per past version (the pull request pins the rules-45 record with the first) |
| Cross-setting validation with reasons, and a start and run-time estimate from the measured cost (617 years at 640 x 360 in about four minutes) | Freeciv, The Bibites, RimWorld | `settings.rs` `check`, form | 4 | M | Validators must not trial-generate; label the estimate |
| Round-trip test: settings file and preset saved, loaded and founded, compared by hash | AoW4 (report and fix about 22 months apart) | `game/tests`, session | 4 | S | Low. Mostly in place: the command-line tests found worlds from a preset, a file and flags and compare their records, and a literal record of all eighteen settings is pinned |
| Measured pressure per preset: found K seeds with nudged copies, run a fixed span, report the calibration shifts | AoW4 (a preview writer says traits set difficulty, with no numbers) | `game/src/books.rs` calibration, batch tool | 4 | M | Compute cost; regenerate per rules version |
| Starting-seats layer: a sidecar list or second PNG, refused on sea | Unciv, Freeciv, Wesnoth | founding, `landfile.rs` | 4 | M | Must enter the checksum; decide how it interacts with `seats` |
| Debug PNG marking problem cells, and a minimum land count (Azgaar requires 200 cells) | Provincial, Azgaar | `landfile.rs` `report` | 3 | S | Thresholds are judgement calls |
| Default beside each value, a "changed only" filter, reset per group | OpenTTD, Freeciv, Unciv | new-world form | 3 | S | Keep "differs" against the plain world (`differing` already does) |
| Named traits over `WorldSettings`, with exclusions, slots first and numbers under "advanced" | AoW4 | `settings.rs`, form | 3 | M | Record resolved numbers, never trait names |
| Images of other sizes: integer fit, centring, sea padding, nearest neighbour | OpenTTD | `landfile.rs` | 3 | S | Integer maths only; checksum the decoded grid |
| Greyscale read as elevation, fed into the existing quantile classification | OpenTTD, ETOPO, Natural Earth | `geography.rs` `finish` | 3 | M | Moisture still comes from noise; ETOPO's licence is unstated |
| Start in a succession war: three kings with substantial kingdoms | AoW4 Pretender Kings | `core/src/state.rs` capitals, war | 2 | M | Opt-in only; a lever on the one-house-wins weak spot |
| Random unless locked, or hidden and revealed in the books | Azgaar, AoW4 | `settings.rs`, books | 2 | M | A separate stream, as with `mind_rng`; record the drawn values; explain any "complexity" setting |
| Letter-grid header with a format version and an optional legend | CDDA, Wesnoth | `landfile.rs` `read_text` | 2 | S | Both formats must give the same checksum |
| Template recipes (Hill, Range, Strait, Mask) | Azgaar, WorldBox | `geography.rs` `shape` | 2 | L | A new generation path; keep it opt-in |

## Not confirmed

- **Planetary Life** is not covered in this family; see [02-artificial-life.md](02-artificial-life.md).
- **Not reached** (sites blocked or returning errors): Dwarf Fortress advanced world generation and its world painter,
  Crusader Kings III, Stellaris, Civilization VI and VII, Total War: Pharaoh, Kenshi, Songs of Syx, Cities: Skylines I
  and II, Paradox map file specifics, and the official Age of Wonders 4 wiki.
- **Unconfirmed details:**
  - AoW4: the Griffon Update cutting the Unknown Realm default to 4 Misc slots; Deathcasting's exact effect; what
    Complexity does; the final (non-beta) Ogre notes; any numeric trait difficulty.
  - Factorio: which runtime settings can change after a map starts.
  - Don't Starve Together: which settings lock at generation.
  - Others: the date of CDDA's slider; whether WorldBox laws can be toggled in play; ONI's seed format; Azgaar's `.map`
    structure; WorldPainter's heightmap import; ETOPO's licence; LDtk's IntGrid layer; Wesnoth's proposed format update;
    the RimWorld Odyssey date.
- **Nothing was dropped as wrong.** Several claims were corrected before use (dates, attributions and misquotes for the
  Bibites, DST, WorldBox, OpenTTD, REXPaint, Wesnoth, Provincial, PerfectWorld2, AoW4, Factorio, Azgaar, RimWorld, Tiled
  and WorldPainter).

## Sources

- [The Bibites site](https://thebibites.com/)
- [The Bibites on itch.io](https://thebibites.itch.io/the-bibites)
- [Bibites 0.6.3 devlog](https://thebibites.itch.io/the-bibites/devlog/1423941/the-bibites-063-corpses-and-seasons)
- [Bibites 0.6.2
  devlog](https://thebibites.itch.io/the-bibites/devlog/973592/the-bibites-062-steam-workshop-and-toward-the-future)
- [Bibites 0.5.0 devlog](https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress)
- [Age of Wonders 4, Wikipedia](https://en.wikipedia.org/wiki/Age_of_Wonders_4)
- [AoW4 Dev Diary 4](https://paradoxinteractive.com/games/age-of-wonders-4/news/age-of-wonders-4-dev-diary-4)
- [AoW4 realm traits guide, Gamepressure](https://www.gamepressure.com/age-of-wonders-4/realm-features/z310b79)
- [AoW4 Ogre open beta notes](https://steamcommunity.com/app/1669000/discussions/2/501694090336840515)
- [AoW4 saved realm bug report](https://steamcommunity.com/app/1669000/discussions/1/3828666283445325463)
- [AoW4 Complexity thread](https://steamcommunity.com/app/1669000/discussions/0/4758703365057098330)
- [AoW4 Tiger open beta notes](https://steamcommunity.com/app/1669000/discussions/2/4692280570914418719)
- [AoW4 Eldritch Realms](https://paradoxinteractive.com/games/age-of-wonders-4/news/eldritch-realms-now-available)
- [AoW4 update 1.094.582 relay,
  mp1st](https://mp1st.com/news/age-of-wonders-4-update-1-094-582-cast-out-for-mystic-patch-and-eldritch-realms-dlc)
- [AoW4 Archon Prophecy and Griffon
  Update](https://www.paradoxinteractive.com/games/age-of-wonders-4/news/archon-prophecy-and-griffon-update-out-now)
- [Factorio map generator](https://wiki.factorio.com/Map_generator)
- [Factorio map exchange string format](https://wiki.factorio.com/Map_exchange_string_format)
- [Factorio MapGenSize](https://lua-api.factorio.com/latest/concepts/MapGenSize.html)
- [Factorio MapGenSettings](https://lua-api.factorio.com/latest/concepts/MapGenSettings.html)
- [Freeciv settings.c](https://raw.githubusercontent.com/freeciv/freeciv/main/server/settings.c)
- [Freeciv map.h](https://raw.githubusercontent.com/freeciv/freeciv/main/common/map.h)
- [Freeciv README.scenarios](https://raw.githubusercontent.com/freeciv/freeciv/main/doc/README.scenarios)
- [OpenTTD settings_internal.h](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/settings_internal.h)
- [OpenTTD settings_gui.cpp](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/settings_gui.cpp)
- [OpenTTD heightmap.cpp](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/heightmap.cpp)
- [OpenTTD heightmap manual](https://wiki.openttd.org/en/Manual/Heightmap)
- [OpenTTD news](https://www.openttd.org/news/)
- [CDDA world option
  sliders](https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/data/core/world_option_sliders.json)
- [CDDA options.cpp](https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/src/options.cpp)
- [CDDA MAPGEN.md](https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/MAPGEN.md)
- [Azgaar advanced options](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Advanced-options)
- [Azgaar URL parameters](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/URL-parameters)
- [Azgaar heightmap customisation](https://github.com/Azgaar/Fantasy-Map-Generator/wiki/Heightmap-customization)
- [Azgaar heightmap template
  editor](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Heightmap-template-editor.md)
- [Azgaar data import](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Data-import.md)
- [Azgaar changelog](https://raw.githubusercontent.com/Azgaar/Fantasy-Map-Generator/master/docs/wiki/Changelog.md)
- [RimWorld world generation](https://rimworldwiki.com/wiki/World_generation)
- [RimWorld difficulty](https://rimworldwiki.com/wiki/Difficulty)
- [RimWorld scenario system](https://rimworldwiki.com/wiki/Scenario_system)
- [DST world customisation](https://dontstarve.wiki.gg/wiki/World_Customization_Don%27t_Starve_Together)
- [Don't Starve Together wiki page](https://dontstarve.wiki.gg/wiki/Don%27t_Starve_Together)
- [Unciv
  MapParameters.kt](https://raw.githubusercontent.com/yairm210/Unciv/master/core/src/com/unciv/logic/map/MapParameters.kt)
- [Unciv
  MapSaver.kt](https://raw.githubusercontent.com/yairm210/Unciv/master/core/src/com/unciv/logic/files/MapSaver.kt)
- [Unciv TileMap.kt](https://raw.githubusercontent.com/yairm210/Unciv/master/core/src/com/unciv/logic/map/TileMap.kt)
- [Wesnoth TerrainCodeWML](https://wiki.wesnoth.org/TerrainCodeWML)
- [REXPaint manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- [Minecraft game rules](https://minecraft.wiki/w/Game_rule)
- [Minecraft world preset](https://minecraft.wiki/w/World_preset)
- [Minecraft world preset definition](https://minecraft.wiki/w/World_preset_definition)
- [ONI game settings](https://oxygennotincluded.wiki.gg/wiki/Game_Settings)
- [WorldBox changelog](https://www.superworldbox.com/changelog)
- [WorldBox FAQ](https://www.superworldbox.com/faq)
- [Provincial README](https://github.com/ThomasSlade/Provincial)
- [Dwarf Fortress world_gen gist](https://gist.github.com/zkat/e9c685d58610725b0dcd49ade451741e)
- [DF Parameter Painter](https://dffd.bay12games.com/file.php?id=323)
- [PerfectWorld2 thread](https://forums.civfanatics.com/threads/map-script-perfectworld2-py.310891/)
- [Tiled TMX reference](https://doc.mapeditor.org/en/stable/reference/tmx-map-format/)
- [WorldPainter FAQ](https://www.worldpainter.net/trac/wiki/FAQ)
- [ETOPO 2022](https://www.ncei.noaa.gov/products/etopo-global-relief-model)
- [Natural Earth terms of use](https://www.naturalearthdata.com/about/terms-of-use/)
