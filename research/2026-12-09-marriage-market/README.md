# The noble marriage market: research (2026-12-09)

Issue #75 part 2 found that most court marriages in a grown world were to spouses made up for the match: a person
made from nothing by `make_character`, given a house of their own, and wed the same year. This note measures that on
the worlds of rules 31, gathers what the record says about how medieval royal and noble houses found their matches,
and sets the targets the fix is judged by.

Each figure carries the source it was read in, opened in this session. Sources marked "search result" were seen only
as a summary in a search, not opened. What is history and what is design (a number chosen for the world) is said at
each step.

## 1. What the worlds did (rules 31, measured)

The 36 worlds the base is judged on (twelve seeds at 480 x 270 for 300 years, plain and nudged 1 and 2) were grown
again by a copy of the rules that only wrote a line for each court marriage, and drew nothing, so the worlds are the
same (people born, houses and chronicle entries agree). Medians of the plain / nudge 1 / nudge 2 worlds:

| A world, over 300 years | Plain | Nudge 1 | Nudge 2 |
|---|---|---|---|
| Court marriages (`dynasty.rs` `marriages`: the ruler, children, grandchildren, brothers and sisters) | 1,360.5 | 1,363 | 1,430.5 |
| Wed to a noble of the realm | 421.5 | 385.5 | 418 |
| Wed abroad ("**Alliance.**") | 22 | 22.5 | 24.5 |
| Spouses made up (`make_character` then `new_house`) | 939.5 | 933 | 994.5 |
| Houses at year 300 | 1,097 | 1,083 | 1,149 |
| Share of those houses founded by a made-up spouse | 85% | 86% | 87% |

- **Who looks where.** Each seeker looked abroad on a draw of 15%, and then in one realm drawn at random among those
  not hostile (relation above -30), and only at its court. About 206 seekers a world looked abroad; 184 to 195 found
  no one, and 97% of those failures were a court with no one free to wed. Everyone else looked only at the nobles of
  their own realm.
- **The world was not short of matches.** At each made-up spouse, a median of 28 nobles free to wed lived in realms at
  peace with the seeker's, and in 98-99% of cases there was at least one; a court abroad held one 96% of the time. The
  seeker's realm had a median of 8 towns.
- A snapshot reader that classed every house by its founder gave the same count: on seed 1, 1,038 houses were founded
  by a parentless person whose first spouse was of another house, and 1,038 spouses were made up.
- Of the 33,000 made-up spouses in the 36 worlds, 22% went to a widowed seeker and 44% to a woman seeking a husband.
- Free nobles have almost no renown: at year 300 the median, and in most worlds the 90th percentile, of the renown of
  unmarried human nobles of an age to wed is 0; the court's 90th percentile is 45 to 191.

## 2. How the medieval marriage market worked (history)

### Kings married abroad

- **England, 1066-1486.** Of the 21 queens of reigning English kings from William I to Henry VII, 17 were daughters
  of foreign rulers: Flanders, Scotland, Louvain, Boulogne, Aquitaine, Navarre (twice), Angoulême, Provence, Castile,
  the Capetian kings of France (twice), Hainault, Bohemia, the Valois kings of France (twice) and Anjou. The four English brides were Isabella of
  Gloucester (John's first wife), Elizabeth Woodville (1464), Anne Neville (1472) and Elizabeth of York (1486)
  ([Wikipedia, List of English royal consorts](https://en.wikipedia.org/wiki/List_of_English_royal_consorts); counted
  from the parents the list gives, leaving out the disputed consorts).
- **France, 987-1514.** Of 37 marriages of reigning French kings, about 24 were to daughters of rulers outside the
  kingdom (Italy, Burgundy, Provence, Frisia, Kiev, Holland, Savoy, Castile, Hainault, Denmark, Merania, Aragon,
  Brabant, Navarre, Hungary, the county of Burgundy, Luxembourg, Bavaria, England), and about 13 to daughters of the
  kingdom's great vassals and the royal line (Aquitaine, Montfort, Champagne, the duchy of Burgundy, Évreux, Auvergne,
  Bourbon, Anjou, Brittany, Valois) ([Wikipedia, List of French consorts](https://en.wikipedia.org/wiki/List_of_French_consorts);
  the line between a great vassal and a foreign prince is blurred by Navarre, Brittany and the two Burgundies, so the
  count is approximate).

### The rest of the royal family married at home more often

- Edward III's children made 12 marriages: 5 abroad (Isabella to Enguerrand VII de Coucy, Lionel to Violante
  Visconti, John of Gaunt and Edmund of Langley to the two daughters of Castile, Mary to John IV, Duke of Brittany) and
  7 in England, mostly to its great heiresses (Joan of Kent, Elizabeth de Burgh of Ulster, Blanche of Lancaster,
  Katherine Swynford, Joan Holland, the Earl of Pembroke, Eleanor de Bohun)
  ([Wikipedia, Edward III of England](https://en.wikipedia.org/wiki/Edward_III_of_England), family table). One
  family, so a rough share: about two in five abroad.

### Why royal houses married each other

- Royal intermarriage was "part of strategic diplomacy for national interest"; dynastic marriages could "start,
  reinforce, or guarantee peace", bind two dynasties against a third, and strengthen a claim to foreign territory by
  inheritance; "marriage was an important way to bind together royal families and their countries during peace and
  war". As monarchies grew more absolute, most "distanced themselves from kinship ties to local nobles by marrying
  abroad", and marrying a subject was seen as lowering the king to the level of those he ruled
  ([Wikipedia, Royal intermarriage](https://en.wikipedia.org/wiki/Royal_intermarriage)).
- **Kinship kept peace, measurably.** Benzell and Cooke, "A Network of Thrones: Kinship and Conflict in Europe,
  1495-1918" (*AEJ: Applied* 13(3), 2021), as summarised by the AEA
  ([Research Highlights](https://www.aeaweb.org/research/familial-ties-network-thrones)): when two rulers whose
  children had married became fully disconnected (a shared relative died), "the chance of war between those two
  countries in a given year increased by 9.5 percentage points", and "nearly half" of the fall in war after 1800 "can
  be explained by growing kinship networks".

### Faith and peace bounded the market

- "With religion so politically charged, inter-confessional royal marriages became very rare" (the same AEA summary,
  of the Reformation's wars). Some dynasties, the Romanovs and the Habsburgs among them, required a spouse to share
  their faith or convert; Russian dynasts married foreign princesses only after they took Orthodoxy (Royal
  intermarriage, above).
- A marriage across a war was a peace: dynastic marriages could "start, reinforce, or guarantee peace" (Royal
  intermarriage). A court at war with another does not marry into it until the peace.

### Within a realm, nobles married nobles, across the whole realm

- Goñi, "Assortative Matching at the Top of the Distribution: Evidence from the World's Most Exclusive Marriage
  Market" (*AEJ: Applied* 14(3), 2022, 445-87; read in the copy at
  [gwern.net](https://www.gwern.net/doc/sociology/2022-goni.pdf)), on the British peerage from Hollingsworth's
  genealogies: "in 1851-1875, 50 percent of peers' daughters married within this 0.03 percent group" (p. 452); the
  gentry (baronets and knights) "were considered commoners. Titleless commoners were the least desirable. Marrying a
  partner of a very different status was frowned upon." The London Season made one market of the whole kingdom: "before
  and after the interruption, spouses came from family seats separated by 160 miles. In contrast, in 1862 couples came
  from 60 miles closer" (p. 460), and the interruption raised peer-commoner marriage by 40 percent (abstract).
- Marcassa, Pouyet and Trégouët, "Marriage strategy among the European nobility" (*Explorations in Economic History*
  75, 2020; [RePEc record](https://ideas.repec.org/p/hal/journl/hal-03677660.html), search result): nobles of the
  1500s-1800s married within their own title, German marriages (with stricter dowry rules) more than English ones.

### Marrying beneath was rare at the top, and costly

- Edward IV's queen, Elizabeth Woodville, is the case the record remembers: the English crown "passed through
  marriages with commoners", including "Edward IV's commoner queen"; the morganatic marriage (the lower-born spouse
  and the children kept from rank and inheritance) was a custom of the German lands, "not recognized as a concept in
  French law" and never clearly in England
  ([Wikipedia, Morganatic marriage](https://en.wikipedia.org/wiki/Morganatic_marriage)).
- Among the 21 English queens above, one (Woodville, the "commoner queen" of the page above) married beneath the
  crown's usual rank; none was a townsman's daughter.

### Kinship barred matches, and courts bought dispensations

- The Fourth Lateran Council (1215) reduced the prohibited degrees "from seven back to four", keeping the method that
  "computed consanguinity only by counting back the number of generations to the common ancestor", so that fourth
  cousins could marry without dispensation. Dispensations had been granted with increasing frequency in the eleventh
  and twelfth centuries; after 1215 they "were much less needed", and papal dispensations for consanguinity in
  fourteenth-century England were relatively few
  ([Wikipedia, Consanguinity](https://en.wikipedia.org/wiki/Consanguinity)).
- Royal houses, few and long intermarried, married within the degrees all the same: "Of the eleven marriages Spanish
  monarchs contracted between 1450 and 1661, nine involved some consanguinity" (Royal intermarriage, above).

### Ages at marriage

- The age of consent was twelve for a girl and fourteen for a boy, and "in some noble or very wealthy houses,
  marriages were indeed contracted at a young age", while ordinary people married "in the middle twenties"
  ([EMEE, The Age of Marriage](https://lemdo.uvic.ca/emee/MarriageAge.html)).
- Lady Margaret Beaufort "was either 12 or 14 when she married Edmund Tudor"; Victoria and Albert were both 20 in
  1840, Edward VII and Alexandra 21 and 18 in 1863
  ([Campop, What age did people marry?](https://www.campop.geog.cam.ac.uk/blog/2024/07/11/what-age-did-people-marry/)).
- The English queens' own ages (births and marriages as the list of consorts gives them): from about 8 (Isabella of
  Valois, 1396) to about 33 (Joan of Navarre, 1403), eleven of the twenty-one under twenty. Set against their kings'
  births ([Wikipedia, List of English monarchs](https://en.wikipedia.org/wiki/List_of_English_monarchs)), the
  marriages of kings who were not widowers ran from the wife eleven years older (Henry II and Eleanor of Aquitaine) to
  the husband twenty-one years older (John and Isabelle of Angoulême, his first marriage annulled), eleven of
  fourteen with the husband nought to sixteen years older; widowers took far younger brides (Henry I and Adeliza,
  thirty-five years; Edward I and Margaret of France, forty).
- No peerage-wide medieval figure was found in this session (Hollingsworth's series begins in 1550). The world keeps
  its ages for a spouse made up (within five years of the seeker's age, a widower's bride about eight years younger)
  and seeks a noble match of an age with the seeker: a husband up to fifteen years older, a wife up to five.

## 3. What the world should do (design)

The world's realms are small (a median of 8 towns at the moment a spouse was made up; about 29 realms living at year
300), nearer a county or a principality than a kingdom, and a court is the ruler with their children, grandchildren,
brothers and sisters. The targets below are design, set from the record above before the change was judged:

- **Marriages between realms: 30-70% of court marriages.** The record puts kings at about two thirds (France) to four
  fifths (England) abroad, and a king's children at about two fifths (Edward III's). A court in the world is mostly
  children, grandchildren and siblings, so between the two; small realms, like the principalities that married among
  themselves, lean to the top.
- **Spouses made up for the match: at most 5% of court marriages,** each the child of two of the realm's settled
  townsfolk, met and named (`folk.rs`), so they come with kin. The record has one English queen called a commoner in
  four centuries, and no townsman's daughter; a townsfolk spouse is the world's last resort, and rarer
  still would be truer.
- **A match comes from the realm's own houses first,** then from the houses of realms the court can marry into: allied,
  bordering or of the same faith, then any realm of its people at peace with it. The match is weighed as the house's
  mind weighs it (renown, house prestige, liking, youth), and a match into another realm's royal family adds the worth
  of the alliance: more for a stronger realm, twice as much for a neighbour.
- **Faith and peace bound the market:** no court marries into a realm it is at war with, or one hostile to it (relation
  -30 or below, the old rule), and a court weds within its own people: a marriage between peoples is a matter of the
  heart (#77), not of the courts.
- **The demographic bands must hold:** who marries whom changes who has children.

## 4. What the world does now, and what the judging showed (rules 32)

`dynasty.rs` (`marriage_market`, `match_ring`, `find_match`, `lesser_match`, `marriages`). Each of a court free to wed
seeks a match on the old draw, ring by ring: the realm's own houses; the houses of the realms it can marry into (allied,
bordering or of its faith); then any other realm at peace with it and not hostile. Only the seeker's own people, and
only a match of an age with them (a husband up to fifteen years older, a wife up to five, scaled by each people's
fertile years). In each ring a match outside the fourth degree of kinship comes first, then the ring's kin of the third
and fourth degrees by dispensation, never first cousins; the house no longer bars a match, only blood does. A match
into another realm's royal family adds the worth of the alliance (more for a stronger realm, half for one afar).
Only when no ring has a match does the court wed a child of its realm's settled townsfolk: two of them, met and wed to
each other, are the spouse's parents.

Two things the record suggested were tried on the way and dropped, because they cost the world without buying realism:
a court that waits for a match of rank until its seeker is twenty-five (marriages fell by two fifths, births with them,
and as many spouses were made up in the end); and searching every ring outside the degrees before any dispensation
(more courts married abroad and took the matches that realms with none at home needed: 9.3% of human court spouses
made up, against 7.5% for the same trial searched ring by ring).

Measured on the usual 36 worlds (twelve seeds at 480 x 270 for 300 years, plain / nudge 1 / nudge 2; medians):

| A world, over 300 years | Rules 31 | Rules 32 |
|---|---|---|
| Court marriages | 1,360.5 / 1,363 / 1,430.5 | 1,317 / 1,326 / 1,332 |
| Made with a house of another realm | 22 / 22.5 / 24.5 | 704 / 678 / 775.5 |
| Of them into its royal family (alliances) | the same | 125.5 / 120.5 / 129.5 |
| Spouses made up | 939.5 / 933 / 994.5 | 185 / 210.5 / 213, each with two townsfolk parents |
| Seekers who found no one in a year | none (a spouse was always made up) | 54.5 / 49 / 53 |
| Marriages of kin by dispensation | (barred within a house, allowed for first cousins of two) | 497.5 / 437 / 436.5 |
| Human court marriages with another realm, % (target 30-70) | about 1.6 (all peoples) | 56.7 / 56.0 / 57.7, every world inside |
| Human court spouses made up, % (target 0-5) | about 69 (all peoples) | 8.9 / 9.8 / 9.1 (4.6 to 15.1) |
| Houses at year 300 | 1,097 / 1,083 / 1,149 | 401 / 405.5 / 416 |

**The made-up spouses missed their target, and why.** The human courts' share fell from about seven in ten to about
one in eleven, but not to one in twenty: at the last resort, most seekers have no noble of their people and of an age
to wed them in any realm at peace with theirs. The world's nobility is the courts and the few houses beside them; its
lesser nobility (knights and gentry, landed and merchant houses) is not there to marry into, and #74 steps 1 and 2
(hereditary lordships, a granted title founding a house) are what would put it there. The thin nobilities of the other
peoples show it most: about half of the elven and two fifths of the dwarven court spouses are townsfolk children, and an
eighth of the orcs'.

**The demography holds, and one band moved within itself.** Pooled over the twelve plain worlds as the test pools them:
children per married woman 5.02 to 6.69 (band 4.5-7); remarriages 23.1% to 22.9% (20-35); age at death past twenty
48.7 to 47.6 (44-52); infant deaths 26.7% to 27.2% (22-32); deaths before fifteen 48.0% to 49.5% (38-55). The rise
in children is the brides' age: the cohort's mothers now have their first child at about 22, against about 26 before.
Under rules 31 the mothers wed to a made-up husband (made within five years of their age) had their first child at 22
to 24 and six to seven children, and those wed to anyone else (the realm's nobles, sought at any age) at 26 to 30 and
four and a half to six (plain seeds 1 to 6, read from the snapshots); now every match is of an age with its seeker, as
royal brides were (eleven of the twenty-one English queens wed under twenty). More children each mean more
deaths in childbed in a life, and the mean age at death past twenty fell a year.
