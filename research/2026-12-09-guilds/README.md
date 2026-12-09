# Guilds belong to towns: research (2026-12-09)

Issue #76 phase 5 found Ageforge's guilds thin: one guild of each kind for each people (fighters, mages, smiths,
merchants, thieves), plus the Quiet Hand, so a people's smiths in every town belonged to one body with no masters, no
apprentices, no privileges and no part in their towns' politics. Issue #75 part 8 found the specialists' year to be the
world's largest maker of people from nothing: a smith, a merchant or a priest was made out of thin air whenever no kin
took up the trade. This note gathers what the history of European craft guilds says about how they were made up, how a
trade was entered, what guilds held and how they lost it, and how they stood in their towns; then it says what the
world now does (`core/src/guilds.rs`, `crafts.rs` `spawn_specialists`) and how it was judged.

Each figure carries the source it was read in. Where a page was opened its words are quoted; "search result" marks a
source seen only as a summary in a search this session. What is history and what is design (a number chosen for the
world) is said at each step.

## 1. Who was in a guild

- **Most townsmen were not.** Ogilvie, "The Economics of Guilds", *Journal of Economic Perspectives* 28(4), 2014,
  169-192 ([PDF](https://bollettinoadapt.it/wp-content/uploads/2019/12/Ogilvie-2014-The-Economics-of-Guilds.pdf)),
  p.172-3: citizenship was "enjoyed by less than half the inhabitants of a typical premodern European town: in
  sixteenth-century London or 's-Hertogenbosch it was an unusually high 75 percent, in most other English and Dutch
  towns 30-50 percent, in medieval Venice 5-10 percent". Guild masters were, in London or Augsburg, "50-60 percent of
  householders and 12-13 percent of inhabitants"; in Barcelona, Rouen and Venice "40-50 percent of householders and 9-10
  percent"; in Paris, Florence and Turin "at most 20 percent of householders and 5 percent".
- **How large.** The same, p.172: in Florence in 1300 "each of the 21 guilds averaged only about 350 members"; in Fulda
  in 1784 (8,500 people) "the 21 guilds averaged only 13 members apiece"; "London had 72 livery companies" around 1500.
- **Who was kept out.** Ogilvie, p.172-3: "Jews, bastards, migrants, laborers, farmers, propertiless men, former serfs
  and slaves" and "those who couldn't afford the admission fees"; of women, "Half the population was inherently
  excluded", with "second-class status permitted to masters' widows".

## 2. How a trade was entered

- **The term.** Wallis, "Apprenticeship and Training in Premodern England" (LSE working paper, 2007;
  [PDF](https://www.lse.ac.uk/Economic-History/Assets/Documents/Research/FACTS/WorkingPapers/2007/2207Wallis.pdf)), p.4,
  on the Statute of Artificers of 1563: "all householders over 24 years can take apprentices, the term of service should
  be at least seven years, apprentices should be 24 or older when they finish". Minns and Wallis, "Rules and reality"
  (LSE working paper 118/09; [PDF](https://www.lse.ac.uk/asset-library/information/wp118.pdf)), p.4: the statute
  "applied London's existing customs throughout the country". Elsewhere, Wallis p.5-6: "shorter terms of three to five
  years seem to have been more common elsewhere in Europe"; Richardson
  ([EH.net, Medieval Guilds](https://eh.net/encyclopedia/medieval-guilds/)) gives terms "usually lasting from five to
  nine years".
- **The age.** A study of "22,156 apprentices bound between 1575 and 1810" in London
  ([LSE Research Online 32401](https://researchonline.lse.ac.uk/id/eprint/32401)) found the mean age at binding falling
  from about 17.4 to 14.7 (the two figures are the page's summary as read, not a quotation). No medieval figure was
  found. The issue's 12 to 14 is the young end of the record, and the world's choice.
- **How many to a master.** Millett, 1915, on thirteenth-century Paris
  ([Project Gutenberg](https://gutenberg.org/files/78623/78623-h/78623-h.htm)): "Usually, however, the number was
  limited to one or two". The slipper-makers of Lüneburg, 1525
  ([GHDI](https://germanhistorydocs.org/en/from-the-reformations-to-the-thirty-years-war-1500-1648/ghdi:document-3964)):
  "Every master may hold two apprentices and one youth or helper".
- **How many finished.** Minns and Wallis, p.19: "apprenticeship contracts were ended early as often as they were
  completed", and "Perhaps ten percent of apprentices died during their term"; p.11: "Across Europe, a relatively small
  proportion of apprentices became citizens or freemen". Wallis 2007, p.6: "roughly 10 percent of London's population
  in 1550 were apprentices, and two-thirds of all adult male Londoners at that time had served apprenticeships".
- **The ways in, and how they changed.** London's new freemen came in by apprenticeship "twenty-seven percent" of the
  time in the early fourteenth century and "almost ninety percent" by the sixteenth (Lombardi's thesis, summarised at
  [medievalists.net](https://www.medievalists.net/2012/09/apprentices-and-apprenticeship-in-early-fourteenth-century-london/)).
  The others came by patrimony (a freeman's child) or redemption (bought).
- **Masters' sons first.** Millett on Paris: "All the sons of the master and his wife, if she knows the trade, may rise
  to the 'mastery'"; "The widow of a master was generously permitted to carry on the business in his stead". Ogilvie,
  p.182: the Paris goldsmiths admitted "one-quarter of its new masters via special 'privileges,' one-third as
  nonapprenticed masters' offspring, and less than half by proper apprenticeship"; the Rouen ribbon-makers "over one-half
  as nonapprenticed masters' sons". Against this, Prak et al., "Access to the Trade", *Journal of Social History* 54(2)
  ([OUP](https://academic.oup.com/jsh/article/54/2/421/5644454)): for 1600-1800 "most guild masters and apprentices were
  immigrants or unrelated locals", and "openness was much more common than closure, especially in larger centers".
- **Who came to the trades.** Of 12,137 apprentices whose disputes came before the Lord Mayor's Court of London in
  1573-1723 and whose fathers' occupations are given, 18.19% were the sons of citizens of London, 15.72% of yeomen,
  6.32% of husbandmen, 3.25% of clerks, and the rest mostly of tradesmen; 13.07% were the sons of a gentleman, 1.58% of
  an esquire and 0.38% of a knight, about one in seven in all (*Apprenticeship Disputes in the Lord Mayor's Court of
  London 1573-1723*, UK Data Archive study 8490, introduction, table 1;
  [PDF](https://doc.ukdataservice.ac.uk/doc/8490/mrdoc/pdf/8490introduction.pdf)). The sample is of apprenticeships
  that broke down, as the introduction says. The masters came mostly from the commons.
- **Fees.** Ogilvie, p.176: the sixteenth-century Paris grocers "charged a journeyman the equivalent of about nine years
  of wages for mastership"; the eighteenth-century Paris furriers "charged even a master's son (who paid the lowest
  fees) the equivalent of over nine years of wages".

## 3. Dues, the hall and the purse

- **Dues.** Lüneburg, 1525 (GHDI, as above): each master "shall give 2 pence to the Marian fund" each Saturday;
  admitting a youth cost "3 shillings for the guild hall and 4 shillings to the Marian fund".
- **What it went on.** Richardson: "prayers, processions, banquets, masses"; "Some guilds kept chaplains on call";
  "helping the children of members afford apprenticeships and dowries". Ogilvie, p.176: one German weavers' guild "spent
  a sum equivalent to 115 days of earnings for a guild master on lobbying and external conflicts every year between 1598
  and 1760".

## 4. Privileges: monopoly, price and quality, bought and taken away

- **What a guild held.** Ogilvie, p.174: "a monopoly over producing specific goods and services, together with a
  monopsony over purchasing particular inputs"; guilds "set output prices above the competitive level". She gives cases
  where trade grew when a monopoly was lifted (p.176-7: Brno in the 1760s, Bergen after 1440) but no mark-up figure.
- **Quality.** Richardson: guilds "employed officers known as searchers who scrutinized members' merchandise". The
  London assay office ([history of hallmarking](https://assayofficelondon.co.uk/about-us/history-of-hallmarking)): the
  statute of 1300 had "no manner of vessel of silver depart out of the hands of the workers" unmarked, the wardens going
  "shop to shop"; 1363 "established the maker's mark". Ogilvie, p.180, quotes an inspector of 1660: "the cloth-sealing
  takes place very badly".
- **The town's own price rule.** The assize of bread and ale "regulated the price, weight and quality of the bread and
  beer" ([Wikipedia](https://en.wikipedia.org/wiki/Assize_of_Bread_and_Ale)): a lord's or a town's rule, not a guild's.
- **Granted for money.** The Weavers' Company ([its history](https://www.weavers.org.uk/about/history/1100-2/)) quotes
  Henry II's charter of 1155: "Know that I have conceded to the Weavers of London to hold their gild in London", and a
  "payment of £16" in 1130. **Taken away for money.** King John's charter of 1202
  ([Fordham sourcebook](https://sourcebooks.web.fordham.edu/source/1202Weavers1.asp)) says the guild "shall not exist
  henceforth in our City of London": the citizens outbid the weavers' yearly payment (18 marks against 20, as the page
  was read). Ogilvie, p.187: guilds kept their monopolies "only by getting support from political authorities in
  exchange for a share of the rents", offering "highly attractive bribes, gifts, loans, fiscal services".
- **Taken away in anger.** Ghent refused Charles V's taxes in 1539; in 1540 "the privileges of all guilds save the
  shippers and butchers were stripped", and "The weavers and 53 other crafts guilds were merged into 21 corporations"
  ([Wikipedia, Revolt of Ghent](https://en.wikipedia.org/wiki/Revolt_of_Ghent_(1539%E2%80%931540))). After 1349 Louis of
  Male "excluded the weavers… for almost a decade"
  ([University of Iowa, Morris archive](https://morrisarchive.lib.uiowa.edu/the-revolt-of-ghent-introduction)).

## 5. Guilds in their towns' politics

- **On the council.** Cologne's Verbundbrief of 1396 ([de.wikipedia](https://de.wikipedia.org/wiki/Verbundbrief)):
  "Der Rat wurde von 22 Gaffeln gewählt" (the council was chosen by 22 guild associations). In Flanders, "After 1302 the
  guilds of Bruges and Ghent obtained a far-reaching say in local government"
  ([Canon van Vlaanderen](https://www.canonvanvlaanderen.be/en/events/1302/)). Liège's Letter of Saint-Jacques of 1343
  "re-established the direct election of jurors, half of them trades"
  ([History Files](https://www.historyfiles.co.uk/FeaturesEurope/FranceLiege03.htm)).
- **Combinations and strikes.** Douai, filed under 1244
  ([Fordham sourcebook](https://sourcebooks.web.fordham.edu/source/1244douai.asp)): a forfeit "of £60, and… banished from
  the town for a year" for weavers who combined. The Ciompi of Florence in 1378 "did not belong to any guilds", and
  forced "three additional guilds" beside "the seven major and fourteen minor"
  ([Wikipedia](https://en.wikipedia.org/wiki/Ciompi_Revolt)).
- **Rivals.** Ogilvie, p.175: "constant demarcation conflicts—between guilds governing adjacent trades, merchant guilds
  and craft guilds, guilds of different towns". The weavers' and fullers' feuds of Ghent were seen only in a search
  result and are not leant on.
- **The Hanse.** Ogilvie, p.171: "a core group of 70 north German, Dutch, and Baltic cities and a penumbra of about 100
  smaller towns"; p.176: after the Hansa won the Skåne fairs "the fairs contracted", and after Norway cut its Bergen
  privileges in 1440 "the Norwegian trade expanded". In London "local merchants exerted continuing pressure for the
  revocation of privileges" ([Wikipedia, Hanseatic League](https://en.wikipedia.org/wiki/Hanseatic_League)); the Treaty
  of Utrecht (1474) "granted the League ownership of the London Steelyard"
  ([Wikipedia, Anglo-Hanseatic War](https://en.wikipedia.org/wiki/Anglo-Hanseatic_War)).

## 6. The two readings

- **Ogilvie (the critical reading).** Guilds let "guild members and political elites… collaborate in capturing a larger
  slice of the economic pie" (p.170); "guilds were neither necessary nor sufficient for ensuring that people invested in
  their own human capital" (p.182); institutions survive "not because they are efficient but because they serve the
  distributional interests of powerful groups" (p.188).
- **Epstein (the other side).** "Craft guilds, apprenticeship and technological change in preindustrial Europe",
  *Journal of Economic History* 58(3), 1998 ([RePEc](https://ideas.repec.org/a/cup/jechis/v58y1998i03p684-713_02.html)):
  "This article argues that medieval craft guilds emerged in order to provide transferable skills through
  apprenticeship."
- **The world takes both.** The searchers' mark makes a smith's work surer and a weavers' cloth sound (Epstein's skills
  and standards); the monopoly and the price rule raise what the town's people pay and keep wares out, and the rents go
  to the guild and on to the lord who granted them (Ogilvie's exchange).

## 7. What the world measured first

Twelve seeds with nudges 1 and 2 at 480 x 270, grown 300 years under rules 34 by a build that counted and drew
nothing (its 36 worlds matched the judging worlds number for number). Medians:

- **People made with no parents after year 0: 4,768 a world.** The specialists' year made 2,970 of them (62%); the
  marriage market's made-up spouses 989; heroes 226; shinobi 100 and their mates 143; speakers of the Four Tongues 77
  and their mates 123; pirates 71; risings' leaders 25; rulers raised from nothing 16.
- **How trades were entered: 88.5% from nothing,** 8.4% by ambition, 3.1% by kin. Kin never filled a smith's,
  captain's, shipwright's, tamer's or outlaw's post: the made specialists had no house, so they were outside the circle
  in which people fall in love and marry (`heart.rs`), and had no children.
- **Who else there was.** When a post found no one, the realm held some 14 grown people without a trade (85% of them of
  a house) and 1.7 named youths near the age of binding; 4.7% of such posts had no free grown person at all. At year
  300 the world named 1,070 living people, 218 of them children; 334 specialists, 91% of them with no parents.
- **The towns.** 573 living towns a world, a median of 218 people (90th centile 777); 27 towns had 100 craftsmen or
  more, 16 had 50 traders or more, 18 kept a weavers' guild.
- **The old guilds.** The people-wide smiths' guilds held 83 members at year 300, the merchants' 33; their purses only
  grew (0.37 and 0.90 million gold).

## 8. What the world does now (rules 40)

History and design, by part:

| Part | History | Design (the world's choice) |
|---|---|---|
| A chapter in a town with enough of the trade | guilds were town bodies of 13 (Fulda) to 350 (Florence) | 20 hands (40 for the weavers, as since rules 30); a fifth of the craftsmen are metalworkers, two fifths of the traders merchants; closed under a quarter |
| Apprentices taken young, masters' sons first | 7 years (London, 1563); bound at 17.4 falling to 14.7; one or two to a master | bound at 12 to 14 (the issue's), 7 years, a place for each named master and one more, three at most; a master's child first, none of a ruling court |
| Journeymen, then masters | contracts as often broken as served; few became freemen | a journeyman waits for a post in the realm, found before anyone outside the trade's families |
| Dues, hall and purse | 2 pence a week (Lüneburg); feasts, masses, alms | a twentieth of a master's gold, a quarterage of half a gold a hand; a tenth of the purse spent in the town each year |
| Privileges bought and taken | the weavers' 1130 payment, King John's 1202 abolition for a higher bid, Ghent 1540 | 150 gold a privilege, half to confirm under a new lord, lapsed if unpaid; harsh lords break strikes and punish refusals |
| Monopoly, price, quality | prices above the competitive level; searchers and marks | a quarter on outsiders' wares of the trade, a fiftieth on all wares under a merchants' monopoly, a price rule of a fifth, the mark worth a smith's perk and a tenth more cloth |
| Politics | Cologne 1396, Flanders after 1302, Ghent 1539, the Ciompi | strikes, surtaxes refused, charters bought from crowns in debt, guilds backing the claimant who granted their privileges, or of the house that did, or their town's lord |
| Rivals | demarcation conflicts; the Hanse's privileges in London and Bergen | drapers against weavers over cloth; a league port's merchants hold no monopoly against the league |

**No one is made for a trade.** `crafts.rs` `spawn_specialists` asks for someone who already lives, in this order: a
master's child of the trade (or a great merchant house's own person, its factor), a journeyman of a chapter of the
trade in the realm, and one whose ambition it was (`guilds.rs` `take_up`); then a townsperson of the realm whose own
work leads to the post, met with their household (`townsperson_for`, `guilds::FOLK_ROUTE`: a town's smith for a smith,
a peddler or a chandler for a merchant, an acolyte for a priest, a herbalist for an alchemist, a port's carpenter for a
shipwright, a sailor for a captain, a hunter or a drover for a tamer); and only then the realm's most skilled person
without a trade who fits it (`from_the_realm`). With no one, the post stays empty that year. `State::from_nothing` counts everyone still made with no
parents after year 0, by the module that asked; the metrics give `parentless_made` and a count for each reason.

## 9. How it was judged

Twelve seeds with nudges 1 and 2 against the same 36 worlds of rules 34 (`ageforge stats --spread`). Medians:

- **People made with no parents after year 0: 1,857 a world (from 4,768); none for a trade (from 2,970).**
- **The ways in:** apprenticed 365, born to it 518, by ambition 112.5, from among the realm's people 1,416; posts left
  empty 3,435.5 times in 300 years. **38.2%** of the guild trades' new masters served an apprenticeship (band 25-90,
  London's 27% to 90%). Chapters 105 a world, 62 holding privileges; 31.5 named apprentices and 46.5 journeymen at year
  300; 73.5 strikes, 7.5 surtaxes refused and 6.5 charters bought in 300 years, and 156 backings in wars for a throne
  over the 36 worlds. The chapters' hands are 5.0% of their towns' people (band 2-13: three trades of the twenty or
  more a town's guilds covered).
- **What moved, and why.** Fewer people are named (0.72 alive at year 300, 0.75 ever born): the 2,970 are not made.
  Fewer specialists (194 alive at year 300, against 334) mean fewer items (0.78), fewer faiths proclaimed (0.81) and
  less crime told (0.60). People's gold is up 11%: town lords are paid for the privileges they grant.
- **What moved, and was not traced.** Battles rose 7% and wars declared 5%. Ablations, each on the same 36 worlds,
  kept the rise (battles 8-12% up) with: the old making from nothing put back as a last resort (so not the empty
  posts); no noble taking up a trade (so not the noble masters' renown or their place among the great); no charters,
  refusals or burghers' anger; no guild market effects; no backing in wars for a throne; the people-wide smiths' and
  merchants' guilds kept. Paying a crown's fees into its ruler's own purse had raised people's gold by 27% and wars by
  8%, and a crown's fee now goes to its treasury. What is left in common is the chapters themselves (their circles,
  their apprentices' teaching, the weavers' guild kept while its looms fall to a quarter of its founding, and where
  new masters live); the rise is reported here as a finding.
- **Bands.** Every calibration band holds: children per married woman 4.99 (4.5-7, down 4%), age at death from 20
  47.7 (44-52), infant deaths, deaths before 15, remarriage, childbed deaths and the share on the land in theirs.
  Population, town wealth, the markets, cloth and wool sold are inside main's spread.
- **Cost.** With fewer named people a 300-year world takes 7.0 seconds of processor time against 8.7 (seed 1) and 8.65
  against 9.76 (seed 5), and its snapshot is 25.1 MB against 27.0 MB (median of 36 worlds).

### Integrated as rules 40, on the worlds of rules 39

The drafter's judging above was against rules 34. Integrated on rules 39 (#92), the guilds were judged again on twelve
seeds with nudges 1 and 2 against the 36 worlds of rules 39. Two changes came of it.

- **Trades from the townsfolk.** With the realm's people without a trade as the last way in, the posts went to the
  younger members of noble houses, since almost every named person belongs to one. Merchant houses, founded by a
  merchant grown rich in trade (#90), fell from 39.5 to 5.5 a world, and houses bought with lordships from 39 to 5:
  the new merchants had houses already. The record has the masters mostly commoners (section 2). With the townsfolk's
  route the merchant houses stand at 40 a world (39.5 under rules 39), houses at 513.5 (526), and the named alive at
  year 300 at 1.01 of rules 39's.
- **Plotters placed where they live.** The guilds alone raised the murders of human kings from 1.70 to 2.09 for each
  hundred years of finished reigns. A count of who plots and who strikes found most of the kin who strike living away
  from the ruler's seat: since lordships passed to cadets (rules 37), the kin plotting from their own lordships had
  nearly doubled (1.75 to 3.38 for each ruler's year), and they counted as at court. Kin who live away from the seat
  now reach the ruler as a renowned lord does (`dynasty.rs` `PLOT_AFAR`), in their danger and in the crowd of plotters.
  The murders stand at 1.55 (1.01 of rules 39's). Most of the kin who still strike are cousins further off than uncles
  and nephews, who stand to gain little; the claims of #74 step 3 are the variable for that.

Medians of the plain worlds at year 300 (rules 40, after both):

- Masters by the way they came: born to it 1,221, from the realm 1,314.5, from the townsfolk 916.5, apprenticed 409,
  by ambition 224.5; posts left empty 665 times in 300 years. Chapters 103.5 a world, 60.5 of them holding privileges.
- People made with no parents after year 0: 3,343 a world, of whom 2,789.5 are townsfolk met with their households,
  real people of their towns, and none for a trade.
- Items 0.91 of rules 39's (fewer smiths made from nothing), crime told 0.95; chronicle entries 1.12 (the lines of the
  guilds and of the masters' coming, in the economy and the lives); battles, wars, population and growth inside the
  base's spread.

## 10. Hygiene (#76's step before a phase)

`SocGuild`'s purse (`gold`) was written and read by nothing but the society book: it is now spent, a tenth a year, in
its people's seat. Its list of guildmasters (`masters`) was written and never read: the society book now gives the
guildmaster's year and how many have held the guild. A chapter's every field is read by a rule: its founding year
gates its first petition, its warden answers for a broken strike, and the rest are read where the table above says.
