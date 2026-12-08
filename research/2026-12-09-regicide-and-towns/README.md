# Murdered rulers, towns and battles: measured, then fixed (rules 30)

Issue #75 parts 1 and 4, and its smaller items. Twelve seeds at 480 x 270 for 300 years, plain and under nudges 1
and 2, against main at `fd96e0b` grown with the same measuring build (so both sides carry the new rows).

## What the record says

**Regicide.**
- Manuel Eisner, "Killing Kings: Patterns of Regicide in Europe, AD 600-1800", *British Journal of Criminology*
  51(3), 2011, pp. 556-577 (read through the [University of Cambridge release](https://www.cam.ac.uk/research/news/killing-kings);
  the paper is behind a paywall). 1,513 monarchs in 45 monarchies: 22% died violently (accident, battle or murder),
  15% were murdered, about 10 murders per 1,000 ruler-years.
- Eisner, "From Swords to Words", *Crime and Justice* 43, 2014, pp. 36-37 ([PDF](https://www.antoniocasella.eu/nume/Eisner_2014.pdf)):
  1,628 monarchs, 218 murdered (14%), 1,003 per 100,000 ruler-years. About 2,000 per 100,000 in the seventh and eighth
  centuries, about 200 in the eighteenth. Most regicides were done by members of the elite, not outsiders.
- Keywood and Baten, draft of 2017, pp. 14-16 ([PDF](https://warwick.ac.uk/fac/soc/economics/research/centres/cage/events/11-07-17-cage_summer_school_2017/details/thomas_keywood_university_of_warwick_draft_keywood_and_baten.pdf)):
  3,923 rulers, 500-1900; clear assassinations just under 12% of rulers, 21% with battle and doubtful deaths. They
  cite Eisner (2011, p. 564) that most were killed by prospective successors, their families or competing nobility.
- The Cambridge release ranks the motives: succession; a neighbouring ruler or competitor; a personal grievance or
  revenge; an outsider.
- Bagge (2019), seen only second-hand through Wikipedia's "Regicide": 21.8% of monarchs in 600-1200, 6% in 1200-1800.

**Towns.**
- Paolo Malanima, "Decline or Growth?", *Jahrbuch für Geschichte des ländlichen Raumes* 6, 2009, p. 18
  ([PDF](https://journals.univie.ac.at/index.php/rhy/article/download/7026/6982/17117)): in northern and central
  Europe a settlement of about 2,000 is mostly not farming and counts as a town; 5,000 is used for convenience; his
  own series uses 10,000. Table 1: Europe in towns of 5,000 or more, 9.5% in 1300 (Bairoch). Table 4: in towns of
  10,000 or more, 5.3% in 1300; England 4.0%.
- Bruce Campbell, "Benchmarking medieval economic development", *Economic History Review* 61(4), 2008, tables 7 and
  16 ([PDF](https://pureadmin.qub.ac.uk/ws/files/1641214/Benchmarking_paper.pdf)): about 1290, England had 9% of its
  people in towns of 2,000 or more and 15% in all towns; Scotland and Ireland 3%; England and Wales about 6% in towns of
  5,000 or more.
- Klep (1976), table 2: Brabant had 27-41% in centres of 5,000 or more in 1374-1526, a core no ordinary region matched.

**Battles.** John Gillingham, "Richard I and the Science of War" (1984): Richard fought two or three pitched battles
in about 25 years of campaigning, Henry II none; ravaging and besieging were the norm. No headcount line for a
battle was found; the engine's own (`war::SKIRMISH`, under 30 men a side as the chronicle counts them) is kept.

## What the worlds showed on main

| Measure (median of 12 plain worlds) | Main | Band |
|---|---|---|
| Human rulers murdered, per 100 years of finished reigns | 2.87 | 0.5-1.5 |
| Elven, the same (band scaled by lifespan) | 0.92 | 0.06-0.19 |
| Dwarven | 1.49 | 0.14-0.43 |
| Orc | 2.98 | 0.68-2.05 |
| Finished human reigns ending in murder, % | 40.3 | 10-22 |

Across the 12 worlds, 1,697 rulers were murdered by their courts and 596 by the Quiet Hand's contracts. The book's old
row divided murders by the years of every reign, living ones included, which read about 1.0.

Two causes, both real gaps rather than wrong numbers:
- **Each plotter rolled**, so a court of several plotters stacked their chances; and one able plotter alone gave a
  ruler up to 8% a year, whatever drove them. Mild dislike counted as much as a vendetta.
- **The Quiet Hand rolled its own contracts on rulers**, unseen beside the court's plots, and the world's best blade
  could serve every war at once.

## What changed (rules 30)

`dynasty.rs` `plots` now makes **one roll a year for the ruler**:
- each plotter's danger is their cunning over the guard, times how far they are **driven** (dislike alone 0.25;
  ambition, a claim of blood and the regency add, a vendetta and hatred most) and how **near** they stand (the court
  at hand; a renowned lord elsewhere at half);
- the most dangerous sets the odds (1% a point, at most 8%), more plotters raise them by the square root of their
  number (at most 12%), a crowned ruler's **legitimacy** guards them (the sacredness of kingship, which the long fall
  of regicide followed), and the court's **Bodyguard**, set every year but never read until now, joins the guard;
- the long-lived plot at the pace of their lives (the lifespan scaling the demography uses);
- the hand that strikes is drawn by danger, so the driven and the cunning are likeliest;
- a **hired knife** joins the same roll: an enemy at war whose ruler would buy a murder and can pay a year of the
  realm's revenue sets the Quiet Hand's best blade on the ruler, one blade to one contract a year. The guild's own
  contracts (`society.rs`) keep to heroes.

The odds of 1% a point are the one number set to the record: with the plotters' resolve and reach and the knives in
the roll, they give about one murder in 100 years of finished human reigns, Eisner's rate.

## Measured

| Measure (median of 12 plain worlds) | Main | Rules 30 | Band |
|---|---|---|---|
| Human rulers murdered, per 100 years of finished reigns | 2.87 | 1.36 | 0.5-1.5 |
| Elven | 0.92 | 0.04 | 0.06-0.19 |
| Dwarven | 1.49 | 0.19 | 0.14-0.43 |
| Orc | 2.98 | 1.82 | 0.68-2.05 |
| Finished human reigns ending in murder, % | 40.3 | 21.4 | 10-22 |
| Murdered by their courts, 12 worlds | 1,697 | 670 | |
| Murdered by the Quiet Hand, 12 worlds | 596 | 269 | |

The Quiet Hand now does about 28% of the murders, in line with the record's second motive (a neighbouring ruler or
competitor). Elves fall a little under their scaled floor: their finished reigns are few and mostly end with the realm.

Every other measure that `stats --spread` flags follows from fewer murders: fewer successions and civil wars
(realms founded -2.4%, towns -4%, the chronicle's crime and politics entries down), fewer houses come to a throne and
grow a mind (-15%), and fewer works mark new reigns (-11%). Population, growth, food and every demographic band hold;
the mean age at death of those who reach twenty rises 1%.

## Towns, measured on the town proper

A town's record holds its villages: three in ten of its people farm. Counting every soul of a town over a line read
34% in towns of over 2,000, against England's 9%. The rows now count a town's people who do not work the land, as
historians draw the line on a settlement that is mostly not farming:

| People in towns proper (median of 12) | Main | Band |
|---|---|---|
| over 2,000 | 8.5% | 4-15 (England c. 1290: 9%) |
| over 5,000 | 4.5% | 2-10 (England and Wales: about 6%; Europe: 9.5%) |
| over 10,000 | judged only in a world of a million people | 3-6 |

## Smaller items

- `metrics.json` counts `pitched_battles` and `skirmishes` apart (about two thirds of clashes are skirmishes).
- The market budget test takes the least of seven runs a side.
- `tools/ci-local.sh` already compiles `core/gen_tables.py`, which exists; the warning in #75 came from an older tree.

## Not done here

- Eisner's rates changed by century (about 2.5 per 100 years in the seventh, about 0.5 in the fifteenth). The world's
  eras could carry that fall; it is left for the culture work (#76 phase 3).
- Murders by intrigue education (#75 part 10) are measured with that part.
