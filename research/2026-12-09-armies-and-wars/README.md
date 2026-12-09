# Armies and wars: hosts, pay, supply, prisoners and peace (rules 43)

Issue #75 part 5 ("Armies run large") with issue #76 phase 6 ("Armies and wars get substance"). Twelve seeds at
480 x 270 for 300 years, plain and under nudges 1 and 2 (36 worlds), against main at `42b40fe` (rules 37). Both sides
are measured with the same reader, `core/examples/hosts.rs`, which opens a world's snapshot and prints one line of
JSON: every realm of 5,000 people or more with the host it can raise and what that host is made of, the crown's books
over its last ten years, the clashes by size, and the wars by how and how long they ran.

## What the record says

Every source below was opened in this session unless marked *snippet* (seen only in a search result); *WP* marks
Wikipedia. Each figure is quoted with its place. History and design are kept apart: the numbers the rules use that
the record does not give are listed under "Design" below and called design there.

### How large a host was against its realm's people

- **England's people.** Broadberry, Campbell and van Leeuwen, *English Medieval Population: Reconciling Time Series and
  Cross Sectional Evidence* (2011, [PDF](https://warwick.ac.uk/fac/soc/economics/seminars/seminars/conferences/venice3/programme/english_medieval_population.pdf)):
  "a peak medieval population of 4.81 million in 1348, and a slightly lower value of 4.69 million in 1315"; after the
  Black Death "2.50 million by 1377".
- **Falkirk, 1298.** Edward I's army "counted 2,000 armoured cavalry and about 12,000 infantry receiving wages", and
  "there would have been many more serving without pay" ([Battle of Falkirk](https://en.wikipedia.org/wiki/Battle_of_Falkirk),
  WP). Some 14,000 paid men of about 4.5 million people: 0.3%. The larger estimates (about 30,000, EBSCO, *snippet*)
  would be 0.65%.
- **Crécy, 1346.** Edward III "landed some 4,000 men-at-arms and 10,000 archers" (Britannica, *snippet*): 14,000 of
  4.8 million, 0.3%.
- **Harfleur, 1415.** Henry V came "with at least 2,300 men-at-arms and 9,000 bowmen"
  ([Siege of Harfleur](https://en.wikipedia.org/wiki/Siege_of_Harfleur), WP): 11,300 of about 2.5 million, 0.45%.
- **Bannockburn, 1314.** The Scots brought about 7,000 men, "no more than 500 mounted"
  ([Battle of Bannockburn](https://en.wikipedia.org/wiki/Battle_of_Bannockburn), WP, *snippet*), from a country one
  historian called "so poor and thinly populated" (*snippet*): a small realm's all-out effort, near 1%.
- These are the calibration bands' own bounds: a large kingdom's field host at 0.3 to 0.6% of its people, and about 1%
  as the ceiling of an all-out effort.

### What a host was made of

- **Paid men and unpaid.** At Falkirk the wage rolls count 2,000 horse and 12,000 foot, and many more served unpaid
  (above). Stuart Reid's reckoning adds "500 mercenary crossbowmen" to the knights, troopers and archers (same page).
- **Indentures.** Sir James Haryngton's indenture of 29 April 1415 set pay at "two shillings for the knight himself,
  12 pence for each man-at-arms, and six pence for every archer"; captains paid their men "out of the money he had
  received from the king"; "from the 1330s onwards" retinues "consisted of approximately equal numbers of men-at-arms
  and mounted archers" (The National Archives blog, *snippet*). "English kings were notoriously slow with their pay,
  especially in time of war", and "Plunder was a much greater attraction" ([Yeoman archer](https://en.wikipedia.org/wiki/Yeoman_archer), WP).
- **Crécy's host** in Faulkner's count: "500 knights and 1,900 other men-at-arms and perhaps 2,500 archers, while the
  shire levies amounted to 3,780 men" (*snippet*).
- **The levy's term.** A knight's main duty was "service in the field, when called upon, for forty days a year"
  ([Knight-service](https://en.wikipedia.org/wiki/Knight-service), WP); Britannica adds that knights "often were serving
  for longer than 40 days", and that "service due was rendered in scutage, a tax paid in lieu of service" (*snippet*).
- **The siege train.** Edward I besieged Stirling in April 1304 with twelve engines
  ([Siege of Stirling Castle (1304)](https://en.wikipedia.org/wiki/Siege_of_Stirling_Castle_(1304)), WP, *snippet*;
  a chronicler counts thirteen), and "ordered the churches in Scotland to strip their roofs of lead and send it to
  Stirling" (Historic Environment Scotland, *snippet*). The siege ran from April to late July.

### Supply, and the losses to hunger and sickness that outran battle

- **What a host could carry and take.** An army "can only carry a couple of weeks of supplies with it"; rules of thumb
  say it "can only actually pull in 5-15% of the available food in an area" while it keeps moving, and taking more
  "requires slowing down and also begins to depopulate the area"; "roughly a kilogram of food (mostly grain) for each
  person-day"; foragers took "stored grain, seed grain, animals, and tools", and peasants who lost their harvest
  "starved" (Bret Devereaux, [Logistics, How Did They Do It, Part II: Foraging](https://acoup.blog/2022/07/29/collections-logistics-how-did-they-do-it-part-ii-foraging/)).
- **Purveyance, not plunder alone.** Royal officials made "a compulsory sale of provisions"; "the 1322 and 1327
  Scottish campaigns provide stark reminders that any medieval expedition, regardless of the preparations, could
  disintegrate due to lack of provender" (Krug, *Feeding Mars*, *snippet*). The model of an army "living off the land"
  is "untenable; some system of supply was necessary, even for the Black Prince's 1355 chevauchée" (Madden,
  University of Minnesota thesis, *snippet*).
- **Harfleur against Agincourt.** At Harfleur Anne Curry's sick lists "identify 1,330 men who were invalided home";
  "contemporary sources suggest Henry lost up to 5,000 men at Harfleur, principally to disease" (Siege of Harfleur,
  above). At Agincourt the English dead were "at least 112" (infobox, *snippet*), 100 to 250 in another count.
  Sickness in one siege killed or sent home ten times and more what the great battle cost.
- **Horses.** John of Gaunt's 1373 chevauchée lost "over half of the 30,000 horses" it set out with
  ([Chevauchée](https://en.wikipedia.org/wiki/Chevauch%C3%A9e), WP).

### The season and the harvest

- "The European campaign season began with the Spring Equinox in late March"; green fodder came with the spring grass;
  armies aimed to reach enemy land "just after the winter wheat harvest, when granaries were full"; by late autumn the
  food left has "roughly halved", so the host must keep moving; armies that stayed out over winter went into "winter
  quarters" (Devereaux, above).

### Pay, arrears, desertion and mutiny

- **The Catalan Company.** Hired by Andronikos II in 1303; after the murder of Roger de Flor (30 April 1305) "the
  Catalans proceeded to ravage Thrace for two years". In 1310-11 Walter V of Brienne "did not pay the amount agreed upon
  for their services", and the Company turned on him at Halmyros, 15 March 1311
  ([Catalan Company](https://en.wikipedia.org/wiki/Catalan_Company), WP).
- **The free companies.** Brigands were "troops dismissed from the army of Edward III of England" after the peace of
  1360; they "made a living by pillaging the countryside of southern France until hostilities resumed", held towns to
  ransom, and in Italy Siena paid companies 37 times not to attack, "291,379 florins" between 1342 and 1399; the King
  of France had them escorted to Spain to be rid of them ([Free company](https://en.wikipedia.org/wiki/Free_company), WP).
- **Mutiny over pay.** The Spanish Army of Flanders mutinied at least 45 times between 1572 and 1607, over harsh
  conditions and unreliable pay (Kattenberg, citing Parker's "Mutiny and Discontent in the Spanish Army of Flanders",
  *snippet*). At Hoogstraten (1602-04) about 3,000 men, "some soldiers not having been paid in addition to provisioning
  being poor", seized and held the town for nearly three years ([Mutiny of Hoogstraten](https://en.wikipedia.org/wiki/Mutiny_of_Hoogstraten), WP).
  (Early modern, but the mechanism is the medieval one.)

### Prisoners and ransom

- **John II.** Taken at Poitiers in 1356; the Treaty of London (1358) set his ransom at "4 million écus", Brétigny
  (1360) at "3 million crowns", with his release "in exchange for 83 hostages"; his son Louis of Anjou escaped in 1363,
  and John went back into captivity for "good faith and honor" and "died in April 1364"; France was "incapable of paying
  the ransom on schedule" ([Ransom of John II of France](https://en.wikipedia.org/wiki/Ransom_of_John_II_of_France), WP).
- **Richard I.** A ransom of "150,000 marks" (Britannica, *snippet*), "up to three times the annual income for the
  English Crown" (MoneyWeek, *snippet*).
- **Bertrand du Guesclin**, taken at Auray (1364), "was captured and ransomed back to Charles V for 100,000 francs"
  (WP; Britannica gives 40,000, *snippet*), and taken again at Nájera (1367) and ransomed again by Charles V (*snippet*).
- **Charles of Orléans**, taken at Agincourt, was held in England about 25 years and released in 1440 after a ransom
  (*snippets*).
- Ransom was the accepted end of a captured knight: the aim was "to capture and ransom knights rather than kill them",
  and the crown "increasingly tried to regulate it" (Cambridge University Press excerpts, *snippet*).

### Wars: raiding, exhaustion, terms and broken truces

- **The chevauchée** was war "primarily by burning and pillaging enemy territory in order to reduce the productivity of
  a region", "a way of forcing an enemy to fight, or ... discrediting the enemy's government" (Chevauchée, WP).
- **1355.** An Anglo-Gascon force of 4,000 to 6,000 marched from Bordeaux to Narbonne and back (5 October to 2 December);
  "500 villages were destroyed"; Carcassonne "generated more tax than seven entire provinces combined"; the French
  "deliberately avoided battle"; English losses were "unknown, but few"
  ([Black Prince's chevauchée of 1355](https://en.wikipedia.org/wiki/Black_Prince%27s_chevauch%C3%A9e_of_1355), WP).
- **Exhaustion makes truces.** The Truce of Calais (28 September 1347) came when both kingdoms were "financially and
  militarily exhausted", brokered by two cardinals, and was renewed year by year until 1355
  ([Truce of Calais](https://en.wikipedia.org/wiki/Truce_of_Calais), WP). The 1389 truce was "agreed upon due to mutual
  exhaustion" (*snippet*).
- **Terms of peace.** Brétigny (1360) ceded Aquitaine and Calais "without owing homage", renounced the claim to the
  French throne, set the ransom, and took as hostages "two of John's sons, ... several nobles, four Parisians, and two
  citizens from each of nineteen principal towns" ([Treaty of Brétigny](https://en.wikipedia.org/wiki/Treaty_of_Br%C3%A9tigny), WP).
  A marriage sealed the truces of 1396 (twenty-eight years, with Richard II's marriage to Isabella of Valois,
  Dictionary of National Biography, *snippet*) and of Tours (1444: "a truce of two years – later extended" and the
  marriage of Margaret of Anjou to Henry VI, [Treaty of Tours](https://en.wikipedia.org/wiki/Treaty_of_Tours), WP).
- **A broken truce.** Fougères was taken in March 1449, during the truce of Tours (*snippets*); "The truce of Tours
  collapsed in 1449 and the French then proceeded to conquer Normandy with ease", and "the failure of the treaty of Tours
  and the renewal of hostilities brought down the English government of the day" (Treaty of Tours, WP). Peace sworn
  under the Church's protection bound by oath, and the Church "punishes transgressors with excommunication"
  ([Peace and Truce of God](https://en.wikipedia.org/wiki/Peace_and_Truce_of_God), WP).

## What the base worlds did (rules 37, `42b40fe`)

Read with `core/examples/hosts.rs` from the twelve plain worlds of `cand-r37b` (seeds 1-12, nudge 0, year 300):

- **The hosts.** The field host (six tenths of every realm's levy and every regiment it keeps, over all their people) had
  a median of 0.574%, past 0.6 in four worlds; the largest host among realms of 5,000 or more a median of 1.197%, past
  1.0 in seven, up to 3.57%.
- **Why.** No realm's levy part was above 0.41% of its people: the levy already followed the people. Every overrun was
  men-at-arms. In the largest-host realm of each world outside the band, the regiments' upkeep was 1.2 to 8 times the
  crown's taxes (the Chiefdom of Falthas, 6,204 people: 20 regiments, 3.22% of its people, upkeep 8.1 times its taxes; the
  Duchy of Oxmere: 21 regiments, upkeep 162 a year on taxes of 18); in the two worlds inside the band it was below them.
  The cause was the purchase rule: a regiment a year whenever the treasury held 120 gold and four times what was kept,
  so a windfall paid a standing army for decades (Oxmere sold two soulstones for 1,350 gold each in years 279 and 285
  and bought a regiment every year after). Loot (40% of a sacked town's wealth), indemnities and tribute did the same.
  Regiments were let go only when the treasury was twice a year's taxes in debt, and a coinless crown's debt was floored,
  so its unpaid regiments stayed for ever. Not small realms raising a fixed minimum: the muster's floor is under two men.
- **Wars.** 7,221 wars ended: the attacker won 50.0% (in 7.9 years on average), the defender 45.7% (9.2 years), a white
  peace 4.3% (27.7 years); every decisive end was the score reaching 100, none came of exhaustion or terms, and the
  truce was always fifteen years. Hosts were raised once a war and stood in the field until it ended; levies never went
  home for the harvest; nothing was paid in the field; no one was taken prisoner.
- **Clashes.** 27,818 skirmishes and 17,133 pitched battles (38%); 545 towns taken by siege a world (median).

## Design (rules 43)

What is history is in the record above; the numbers below that the record does not give are design, and say so.

- **Regiments by pay.** A crown raises a regiment (one a year, as before) only while the wages of all it keeps fit what
  its ordinary revenue (taxes, customs, tribute, mine royalties) left it last year after its buildings' upkeep and its
  interest (`hosts::REVENUE`, `CHARGES`), never while it owes its soldiers. History: Edward III's ordinary income
  "averaged little over £10,000 a year" against some £30,000 a year spent on war in the 1330s (Medievalists.net,
  *snippet*): wars were paid with grants, loans and plunder, a standing force with the ordinary revenue.
- **Regiments die.** A host's paid men are its realm's regiments; what comes home of them is what the realm keeps
  (`hosts::disband`). Until now a regiment destroyed in the field was on the books again the next year.
- **Arrears.** What a crown cannot pay its regiments is `Realm::arrears` (a coinless crown's debt past its floor, a
  crown's debts its lenders refuse); arrears are paid first from the treasury; of the unpaid, half desert each year
  (`DESERTING`, design); a year unpaid, they mutiny: they seize the realm's richest town, take their pay from its
  people, and go to the free companies (the Army of Flanders at Hoogstraten).
- **The free companies.** Regiments paid off (by a deep debt, austerity, a bankruptcy) and companies let go join the
  free companies of their land (`State::companies`), who dwindle a fifth a year (design); a crown at war hires as many as
  its treasury beyond a year's wages can pay for a year, at twice a regiment's wage (design); unpaid, half desert, and
  companies owed two seasons plunder the country they stand in and go.
- **The muster.** Six tenths of the levy, as many as the realm's granaries can send out with a season's food
  (`CARRIED`, design: "a couple of weeks" on the men's backs and a season in the carts); its regiments and the watch of
  its strongholds; the hired; up to six landed nobles by name; and for a war over land a siege train (one engine for each
  ten paid men, at most twelve: Stirling 1304; each speeds a siege by 5% and slows the march by two cells, design). The
  levy itself follows the harvest: a realm whose food falls short of its people raises a smaller one.
- **The seasons.** Spring: a realm at war musters again, or calls its levies back. Autumn: the levies go home for the
  harvest unless kept (before a town, in a last stand, or with an enemy host on its land), and the men kept are hands its
  next harvest lacks (`Realm::kept`). Winter: a host at home that sits before no town goes into quarters.
- **Supply and sickness.** At home the crown's purveyors feed the host from its granaries on that land; among allies and
  neutrals it buys from the town it stands in; in enemy land it forages a tenth of the town's granary and beasts a season
  (twice before a town; Devereaux's 5-15%). What it cannot find it eats from its carts; half its unfed men leave or die
  (design). Sickness takes 3%, 4%, 4% and 6% a season (spring to winter), half as much again before a town, 30-50% more
  in swamp, mountain and desert (design, set so that over a world the hosts lose more to hunger and sickness than to
  battle, as Harfleur against Agincourt; the calibration book's new band, 50-95%).
- **Battle and the chevauchée.** A host seeks battle only with a host it outmatches by a fifth (`BATTLE_EDGE`, design:
  the French "deliberately avoided battle" in 1355); otherwise it besieges, and a host in enemy land that neither fought
  nor besieged in a season harries the country (`raid`): a third of its town's granary burned and a tenth of its wealth
  carried away (the beasts it drives off are its forage, counted once), the people shaken (`Town::raided_year`, which talk
  and the townsfolk already read), and the raid scores for its side.
- **Prisoners.** A pitched battle's beaten nobles may be taken (30% at a total rout, none at an even fight) or killed;
  a town taken by siege yields its lord, and a seat its ruler three times in ten (design). A ruler's ransom is two years of
  the crown's revenue (Richard I), a noble's the same years of the revenue of the towns they hold, at least five gold.
  Each year the captive's own purse pays first, then their realm's: for a ruler all the crown can raise, into debt as
  far as its lenders go; for anyone else half its treasury. A captive may die in the keep (3% a year by their hardiness,
  design). A ruler held is a moment of weakness for the realm. The house's purse of #76 phase 2 pays in time: the payment
  is one place, `captives_year`.
- **Allies.** At a war's start each side calls the realms bound to it: by tribute, or by marriage (rulers wed or parent
  and child, near kin, a child wed into the other's family; `bond`), at peace with both, under no truce with the foe, in
  touch with it, ruled by one who does not think ill of the caller, and not called by a realm forsworn in the last
  twenty years. Each answers on a draw (`ANSWER` 0.6 times its bond, design), fights for a duchy of the foe it has a claim
  to or shares a land with, or for its ally's sake, and makes peace with the war.
- **Aims, scoring, exhaustion.** The war's aims are as they were (a claim to a throne, tribute, independence, a holy war,
  a duchy, vengeance), and allies bring their own. The score counts every battle (a host's or the frontier's), siege,
  occupation and raid of either side and its allies. Each side's exhaustion (0-100, design) is three for each year of
  war, three for each part in a hundred of its people lost, ten for each year of revenue owed past what its lenders carry
  and owed its soldiers, and sixty for the whole of its towns held by the foe. A side worn past 70 sues: its foe wins on
  terms if the score stands 20 its way, else a white peace; two sides past 50 make a peace of exhaustion (Calais, 1347).
- **Terms.** Land, tribute and indemnity as before; a truce of fifteen years after a war won, five to fifteen after a
  peace of exhaustion as both are worn (the record: two years at Bordeaux and Tours to twenty-eight at Paris); a hostage
  from the loser's ruling family for the truce's years; a white peace frees the prisoners and may be sealed by a marriage
  of the two ruling families (half the time, where there is a match). A ruler owed vengeance, or an ambitious and
  hot-headed one with twice the other's host, may break a truce (one chance in ten when the urge to war is on them,
  design): forsworn, they lose 15 legitimacy, every realm in touch thinks the worse of them, no ally answers their call
  for twenty years, and their hostages are put to death.
- **The war book.** Each war that ends is kept (`State::war_book`): its years, sides and allies, aim, outcome, what each
  side won (battles, sieges, raids) and lost, the ransoms paid in it, and its terms; `realms.md` prints the last forty,
  the wars now with their allies and exhaustion, each host's make-up, and the captives held.

## What the worlds did under the draft (against rules 37)

The usual 36 worlds (`judge.sh`; `ageforge stats --spread` against rules 37's 36), and the reader on the plain twelve.

| Measure | Rules 37 | Rules 38 |
|---|---|---|
| Field host, % of the realms' people (band 0.3-0.6) | median 0.603, inside in 19 of 36 | median 0.420 (0.324-0.512), inside in 36 of 36 |
| Largest host among realms of 5,000+ (band 0.3-1.0) | median 1.291 (0.675-3.875), inside in 12 of 36 | median 0.745 (0.428-1.175), inside in 30 of 36 |
| Hosts' losses to hunger and sickness, % of all (band 50-95) | not kept | median 70.5 (64.4-75.4), inside in 36 of 36 |
| Pitched battles / skirmishes a world (plain medians) | 1,422 / 2,328 | 793 / 3,292 |
| Towns taken by siege | 545 | 180-220 (x0.39 paired) |
| Wars declared | 614 | 681 (x1.16) |
| Wars ended: attacker / defender / white | 50.0% / 45.7% / 4.3% (of 7,221) | medians 242 / 228 / 208 a world; 280 ended when a side was worn out |
| Median war | 7 years | 8 years |

The few worlds still over 1% are each one small, rich realm paying for its regiments from its own ordinary revenue (a
dwarf hold of 6,610 people with taxes of 16 gold a thousand, five times the median). Medians over the 36 worlds of the
new counts: 399 nobles taken (363 ransomed, 19.5 dead in captivity), 388 hostages given, 8 truces broken, 166 allies
answering a call, 804 raids, 1 peace marriage, 121 men hired from the free companies, 31 regiments kept at year 300 (a
world), and no mutiny or desertion: with regiments kept within the ordinary revenue, crowns rarely fall into arrears;
the tests drive the unpaid paths. Crowns hold 2.8 times the gold at year 300 (no windfall becomes a standing army), the
population is 9% larger, the herds 9% (raids burn grain and take wealth; the beasts a host drives off are its forage),
and the frays of humans and orcs fall to two thirds and three quarters (wars end in truces more often, fewer towns
change hands); every other calibration band holds. A 300-year world takes as long as before (7.65 s, seed 3).

### What is design and what is history

- History: the bands (0.3-0.6% field, about 1% at most), the host sizes, the indenture wages, the forty days, the season
  and the harvest, a couple of weeks carried and 5-15% foraged, Harfleur's sickness against Agincourt's dead, Richard I's
  ransom at two to three years of revenue, John II's ransom, hostages and death in captivity, the Catalan Company and
  the free companies, the mutinies over pay, the chevauchée, the truces of exhaustion, the terms and the broken truce.
- Design: every number in `hosts.rs` not named above: the season carried, the foraging share, half the unfed lost, the
  sickness rates (set so the hosts lose more to hunger and sickness than to battle, as the record has it), half the
  unpaid deserting, the companies' wage and ebb, the siege train's speed, the capture and death chances, a captive's
  yearly danger, the exhaustion weights and thresholds, the truce lengths between the record's two and twenty-eight
  years, the ally's answer, a fifth's edge to seek battle and the one chance in ten of breaking a truce.

### Open

- The house's purse (#76 phase 2) pays ransoms in time: today a captive's own purse and then their realm's do, in one
  place (`captives_year`).
- The war council and the captains' minds (#79 section 6) would choose raid, siege or battle, and when to call allies or
  sue; today the rules choose.
- A played ruler cannot break a truce (`agency::war_check` still refuses one); only the world's rulers can.

## Integrated as rules 43, on the worlds of rules 42

The draft was judged against the lordships of rules 37. Integrated on the claims of rules 42 (with disease, risings,
the guilds and the market between), it was judged again on twelve seeds with nudges 1 and 2 against the 36 worlds of
rules 42. Medians of the plain worlds at year 300, rules 42 to rules 43:

- The field host, as the calibration book counts it, 0.61% of the realms' people to 0.41% (band 0.3-0.6), and the
  largest host of a realm of 5,000 or more 1.58% to 0.80% (band 0.3-1).
- Human realms fraying 0.26 to 0.20 a realm-century (band 0.03-0.3), orc realms 0.82 to 0.63; risings 9.2 to 5.0 a
  century (band 2-5).
- Wars declared 579 to 778.5, pitched battles 1,285 to 737.5, skirmishes 2,119 to 3,314, sieges won 515 to 214.5; the
  chronicle's entries 1.15 times.
- The flux of a besieging host's camp (rules 38) takes its men as every other loss does (`hosts::thin`), from the
  levies, regiments and companies alike, counts among the hosts' losses to sickness, and weighs on its war: it had cut
  the host's men alone, leaving a host more levies than men (seeds 1 and 3 by year 90).
- **The crowns' treasuries.** With regiments paid only from ordinary revenue, a windfall (loot, an indemnity, a
  ransom) is no longer spent on soldiers, and builds up: a crown's treasury, in years of its revenue (`revenue`), stood
  at a median of 1.8 to 3.5 years in three worlds of rules 40 and 1.5 to 5.4 of rules 42, and stands at 2.6 to 10.3
  under rules 43, the tenth of realms that hold most at 80 to 130 years. Crowns of the record held a few years' revenue
  at most and more often owed it. What a crown spends a hoard on (its court, largesse to its great men and the church,
  building past what its towns need) is the variable for it, and belongs to the courts and reigns of #76 phase 8.

