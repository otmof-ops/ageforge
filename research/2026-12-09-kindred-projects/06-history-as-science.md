# Historical dynamics, agent-based social science and calibration data

This family covers the work that models, measures or checks how societies behave over centuries. It has three kinds of
member: formal and agent-based models of how states rise, strain, split and fall (cliodynamics and the political-science
models around it); the methods agent-based modellers use to describe, calibrate and validate their models; and the
historical datasets that supply ranges to check against (ruler lives, dynasties, inequality, prices, populations,
borders, kinship). Ageforge sits across all three. It is a generative history of named people, houses and realms, and
every world writes a calibration report that sets its numbers beside pre-modern ranges. Its known failure is the kind
this family studies most: in a 617-year world one house ended on 41 of 49 thrones, and nothing in the calibration report
flagged it.

## The projects

### Cycling in the Complexity of Early Societies (Gavrilets, Anderson, Turchin)
Sergey Gavrilets, David Anderson, Peter Turchin; 2010 (Cliodynamics), reprinted 2014; published, no maintained code.

Villages on a hex grid pay a share of their resources (0.1-0.3) up a hierarchy to a chief. Wars are won with odds of
power to the alpha, chiefs annex villages battle by battle, subordinates secede when they can resist, and at each
paramount chief's death (expected tenure 5, 10 or 20 years) a random set of villages goes free ([Gavrilets et
al.](https://www.socionauki.ru/book/files/history_and_mathematics_4/136-158.pdf)). Chief tenure explains 55.5% of the
variance in the lifetime of significant chiefdoms and alpha 19.9%; with alpha = 2 a single polity occasionally holds
every village, for up to 35% of the run
([same](https://www.socionauki.ru/book/files/history_and_mathematics_4/136-158.pdf)). The authors suggest rapid collapse
can happen without drought or overpopulation; in their model it comes from defeat in war, rebellion of subchiefs and
fragmentation at the chief's death ([same](https://www.socionauki.ru/book/files/history_and_mathematics_4/136-158.pdf)).

Where it meets Ageforge: `weakness()` in core/src/war.rs already makes a new reign, a regency or doubtful legitimacy
into the moments when a realm may fray, which is Gavrilets' tenure effect carried by named rulers. Ageforge lacks the
model's main diagnostic, the relative size of the largest polity over time.

### War, space and Old World complex societies (Turchin et al. 2013) and its replication
Peter Turchin, Thomas Currie, Edward Turner, Sergey Gavrilets (PNAS 2013); replication by Madge et al. (Alan Turing
Institute, 2019, Python code tagged guard v0.15).

Agricultural cells of 100 by 100 km fight across borders; power rises with polity size and mean "ultrasocial" traits,
elevation helps defenders, military technology spreads from the steppe and raises the chance that a conquered cell
copies the winner's traits, and polities break up with a probability that rises with size and falls with ultrasociality
([Turchin et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC3799307/)). The model is scored on "imperial density", how
often each cell lay inside a large polity: R² 0.65 overall, 0.48 without elevation, 0.16 without the technology effect
on ethnocide, 0.17 with technology seeded at random ([same](https://pmc.ncbi.nlm.nih.gov/articles/PMC3799307/)). The
replication reproduced the fit by era (0.66, 0.66, 0.49) but found individual simulated polities do not match historical
empires in size or shape; only the average of 20 runs matches ([Madge et al.](https://arxiv.org/pdf/1903.11729)).
Letting polities pick weaker neighbours cut R² to 0.22-0.39 and reduced the steppe's influence
([same](https://arxiv.org/pdf/1903.11729)). The replicators needed the original APL code listing and help from Turchin
and James Bennett.

Where it meets Ageforge: its targeted, commander-led conquest is closer to the "greedy" variant that fitted history
worse. The ablation table is the model of how to find which mechanism drives one house to 41 thrones.

### Structural-demographic theory and the Political Stress Indicator
Jack Goldstone (1991); Peter Turchin and Sergey Nefedov (2009); still applied in 2025-2026.

Society is three compartments (population, elites, state). Population growth depresses wages, low wages raise elite
revenues, elite numbers grow, average elite income falls and intra-elite competition rises; a youth bulge follows
release from the Malthusian trap ([SDT page](https://peterturchin.com/research/structural-demographic-theory)).
Stachowiak and Pasek implement Psi = MMP x EMP x SFD (mass mobilisation from urban share, share aged 20-29 and relative
wage; elite mobilisation from elite share over relative elite income; fiscal distress from debt times distrust)
([Stachowiak and Pasek](https://arxiv.org/html/2405.01163v2)). They use mu0 = 0.1 and w0 = 1 in the elite equation, note
that Turchin used 0.002 in one place and 0.1 in another, and find the equation ill-posed, sensitive to its parameters
and only fitted "post hoc" to Poland ([same](https://arxiv.org/html/2405.01163v2)). The SDT page, after Goldstone's
earthquake analogy, says triggers are very hard, perhaps impossible, to predict while slow pressures can be forecast
([SDT page](https://peterturchin.com/research/structural-demographic-theory)). Turchin puts disintegrative phases at
many decades, sometimes over a century, and says ruling classes that refused reform usually ended in violent overthrow
or conquest by outside elites ([Turchin 2025](https://peterturchin.substack.com/p/how-do-societies-end-end-times)).

Where it meets Ageforge: it already holds every input as individual data (younger sons, lordships granted and bought,
treasuries, legitimacy, town moods) but no measure relating elite aspirants to positions.

### Seshat CrisisDB
Seshat team (Hoyer, Francois, Reddish, Bennett, Turchin and others); 2025-2026; active.

CrisisDB codes 168 historical crises "from the prehistoric to the post-industrial". Their consequences "are highly
variable", "uncorrelated with one another" and "largely unpredictable": "there is no typical societal crisis" ([Social
Science History 50(2)](https://www.cambridge.org/core/product/identifier/S0145553225101132/type/journal_article)). The
2026 brief scores each crisis on 15 possible outcomes, with only about 10 mild on its chart (read from a figure) ([SUERF
brief](https://www.suerf.org/wp-content/uploads/2026/02/SUERF-Policy-Brief-1359_Hoyer-Francois-Reddish-Bennett-Turchin.pdf)).
A separate four-case study (Hoyer et al. 2025) found averted crises shared three moves: shutting off the "wealth pump",
expanding state capacity, and elites giving up short-term privilege (US Progressive Era, Chartist England)
([same](https://www.suerf.org/wp-content/uploads/2026/02/SUERF-Policy-Brief-1359_Hoyer-Francois-Reddish-Bennett-Turchin.pdf)).
A secondary visualisation of the Polaris 2026 workbook reports civil war after 84 of 166 coded crises and population
collapse after 7 ([GLOBAIA](https://globaia.org/tides/)).

Where it meets Ageforge: crowns already answer strain with charters and relief, but nothing groups a realm's bad years
into one crisis and counts what followed.

### The vulnerability of aging states (Scheffer et al. 2023)
Marten Scheffer and five co-authors; PNAS 2023.

Survival analysis on 324 MOROS states and 291 Seshat polities finds that a constant-risk model "consistently produces a
bad fit"; risk rises over about two centuries and then saturates ([Scheffer et
al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC10691336/)). That disputes Arbesman's memoryless fit to 41 empires (lambda
0.46 per century, mean about 220 years) ([Arbesman](https://gwern.net/doc/history/2011-arbesman.pdf)). The authors call
many dynastic changes "largely just a replacement of the ruling elite", short of termination, and the result held with
dynasties excluded ([Scheffer et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC10691336/)).

Where it meets Ageforge: the breakaway band (`BREAKAWAY_25`, 50-90% standing after 25 years, game/src/books.rs) rests
partly on Arbesman; there is no hazard-by-age row for all realms.

### Cederman's war-size model
Lars-Erik Cederman; working paper dated 22 May 2001, published as "Modeling the Size of Wars" ([APSR 97(1),
2003](https://www.cambridge.org/core/product/identifier/S0003055403000571/type/journal_article)).

States on a grid split resources across fronts, attack when a stochastic force-ratio threshold (centred at 2.2) is
passed, absorb provinces, and tax with a rate that falls with distance to a floor of about 20%; the model excludes
secession ([Cederman](https://pdodds.w3.uvm.edu/files/papers/others/2002/cederman2002u.pdf)). Offensive-technology
shocks produce cumulative war-size slopes of -0.75 to -0.41 on log-log axes
([same](https://pdodds.w3.uvm.edu/files/papers/others/2002/cederman2002u.pdf)). Cederman calls calibration "rather
difficult", the model "too nervous", and warns that a power law alone does not prove self-organised criticality
([same](https://pdodds.w3.uvm.edu/files/papers/others/2002/cederman2002u.pdf)).

Where it meets Ageforge: distance already weakens far duchies (`overstretch`), and Ageforge has secession, which
Cederman excludes. It has no war-size distribution.

### Pattern-oriented modelling and ODD
Volker Grimm, Steven Railsback and colleagues; 2005-2020; the standard method and description protocol.

POM holds a model to several observed patterns at different scales at once, each a pass-or-fail filter, and uses
patterns to choose between alternative submodels, including a deliberately too-simple null ([Grimm and Railsback
2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3223804/)). A model fitted to one pattern does not constrain structure
enough; a pattern earns its place by separating candidates (in the forest-fire case, a fire-size slope)
([same](https://pmc.ncbi.nlm.nih.gov/articles/PMC3223804/)). ODD 2020 asks for a purpose-and-patterns section, a
schedule, and reports of failed patterns, and its motto is "Describe what the program does, not what you think the model
does" ([Grimm et al. 2020](https://www.jasss.org/23/2/7.html)).

Where it meets Ageforge: the calibration book is already a POM filter set with failures printed OUTSIDE (`Band`,
`verdict()` in game/src/books.rs). It lacks a pattern for its known failure, throne concentration.

### Artificial Anasazi and Janssen's replication
Dean, Gumerman, Epstein, Axtell and others (original); Marco Janssen (NetLogo, 2009; code on openabm.org).

Households of five farm a reconstructed maize landscape in Long House Valley, AD 800-1350, scored against the
archaeological household count ([Janssen 2009](https://www.jasss.org/12/4/13.html)). Janssen ran about 272,000 runs over
a grid and, choosing the best run by smallest squared error (his own procedure), found that a carrying-capacity null
with no agent behaviour scores only 10-50% worse: the agent rules add "only a modest improvement"
([same](https://www.jasss.org/12/4/13.html)). The original code link was dead, the description disagreed with the code,
and the port was checked by "eyeballing the results" ([same](https://www.jasss.org/12/4/13.html)).

Where it meets Ageforge: byte-for-byte replay avoids the code-against-description drift; Ageforge has no null or ablated
run to show what each mechanism adds.

### Bayesian history matching (Andrianakis et al. 2015)
Andrianakis, Vernon, McCreesh and others; PLOS Computational Biology 2015.

A stochastic HIV simulator with 22 inputs is calibrated to 18 outputs, each treated as an interval whose width is four
standard deviations of observation error ([Andrianakis et
al.](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003968)). Implausibility divides the gap
between observation and emulator mean by the square root of the summed observation, emulator, ensemble and discrepancy
variances; points above 3 are ruled out in waves. Gaussian-process emulators replace most simulator runs (10 minutes to
3 hours each), and each design point was run 100 times in wave 1 to estimate stochastic variance
([same](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003968)). The 10% discrepancy was set
for illustration; a full analysis would elicit it
([same](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003968)).

Where it meets Ageforge: its bands map onto interval targets and `stats --spread` already gives the ensemble term. About
376 floating-point constants are compiled in with no runtime override, so no sweep is possible today.

### Delivering Stability (Kokkonen and Sundell 2014)
Andrej Kokkonen and Anders Sundell; APSR 108(2); open copy.

961 monarchs in 42 European states, 1000-1800 ([Kokkonen and Sundell](https://gup.ub.gu.se/file/135245)). Under
primogeniture: 16% deposed, mean tenure 21.6 years, accession age 26.0, succeeded by sons 56%; election 49% deposed,
tenure 12.4; agnatic seniority 57% deposed, tenure 9.1. Morby's coding gives 8%, 21% and 43% because it leaves out
murders and civil-war deaths. Primogeniture's hazard ratio against election is 0.25 without controls and 0.37-0.52 with
them; a son as successor gives 0.20 (Model 5a) ([same](https://gup.ub.gu.se/file/135245)). They code by nominal rule,
counting regents "only as servants of the nominal monarch (i.e., the minor)", so the reign stays the child's
([same](https://gup.ub.gu.se/file/135245)).

Where it meets Ageforge: `Reign` and `finished_reigns` hold enough to compute tenure, deposed share, accession age and
successor relation; none is banded.

### Storm from the Steppes (Smith 2025-2026)
Daniel Steven Smith; APSR 120(2), open access.

Over 300 Eurasian dynasties: average reign length rises from roughly 12 years at the Inner Asian border to roughly 22-23
at 2,500 km, with rulers 2,000 km away expecting reigns about 50% longer
([Smith](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/5C02DCBEA731533340E3D6B144C32924/S000305542510097Xa.pdf/storm_from_the_steppes_warfare_and_succession_institutions_in_premodern_eurasia_10001799_ce.pdf)).
Cavalry warfare favoured lateral or open succession that tested candidates; Smith cites Gray and Smith (2023) that
hereditary succession lengthened reigns but produced less competent leaders
([same](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/5C02DCBEA731533340E3D6B144C32924/S000305542510097Xa.pdf/storm_from_the_steppes_warfare_and_succession_institutions_in_premodern_eurasia_10001799_ce.pdf)).

Where it meets Ageforge: orcs already get a steppe fraying band (`ORC_FRAYS`); no people has a reign-length band.

### Feudal Revolution and Europe's Rise (Blaydes and Chaney 2013)
Lisa Blaydes and Eric Chaney; APSR 107(1).

Two ruler datasets (Bosworth plus Morby, N = 1,574; Nüssli's Euratlas polities, N = 2,820). After about 1000 CE a
Western European ruler was 14 to 35 percentage points less likely than a sultan to be deposed ("removal by conquest or
overthrow")
([appendix](https://static.cambridge.org/content/id/urn:cambridge.org:id:article:S0003055412000561/resource/name/S0003055412000561sup001.pdf)).
In their game the military revolts if and only if the chance of success exceeds its share of the land. Polity size does
not predict duration after 1000 CE (p = 0.27), and a structural-break test dates Japan's rise in tenure to 1142
([same](https://static.cambridge.org/content/id/urn:cambridge.org:id:article:S0003055412000561/resource/name/S0003055412000561sup001.pdf)).
They dropped Japanese rulers before 300 CE for "a suspiciously large number" of exactly 30-year reigns. Historians
dispute the dating ([Koyama 2025](https://www.broadstreet.blog/p/feudalism-as-a-contested-concept)).

Where it meets Ageforge: realms carry a government form (core/src/civics.rs), but no reign or deposition band is split
by it.

### History's Masters (Ottinger and Voigtländer 2025)
Sebastian Ottinger and Nico Voigtländer; Econometrica 93(1).

339 monarchs of 13 states. One standard deviation more inbreeding (Wright's coefficient from full pedigrees) costs 0.25
sd of state performance, 5% of territory and 4% of urban population, about 75% of it through cognitive ability
([Ottinger and Voigtländer](https://www.anderson.ucla.edu/faculty_pages/nico.v/Research/Historys_Masters_WP.pdf)). Ruler
ability mattered only for unconstrained rulers; those facing "substantial limitations on their authority" made almost no
difference ([same](https://www.anderson.ucla.edu/faculty_pages/nico.v/Research/Historys_Masters_WP.pdf)).

Where it meets Ageforge: the house doctrine is selected by thrones lost, but no measured channel ties ruler quality to
outcomes, and charters do not damp a ruler's effect.

### Dynastic peaks: Capetians and Habsburgs
Wikipedia; used because no quantitative study of throne concentration turned up.

Around 1370-1382 Capetian branches held about six kingdoms through five separate, sometimes rival, branches ([Capetian
dynasty](https://en.wikipedia.org/wiki/Capetian_dynasty)). The Habsburg peak under Charles V (elected 1519) split into
Spanish and Austrian lines at his abdication in 1556 ([House of
Habsburg](https://en.wikipedia.org/wiki/House_of_Habsburg)). Both came by marriage and inheritance and were partitioned
within a generation; shares of all crowns are estimates assembled from reign dates.

Where it meets Ageforge: the only historical anchor for a band on one house's share of thrones, and it is design, not
measurement.

### Royal minorities and Chaining the Leviathan
Wikipedia regnal lists; Gothenburg project (contact Andrej Kokkonen), funded 2027-2029.

England 1066-1422: 4 of 15 accessions under 15, none killed during the minority ([English
monarchs](https://en.wikipedia.org/wiki/List_of_English_monarchs)). Scotland 1286-1567: 8 of 13 main-line accessions
under 15 (62%) ([Scottish monarchs](https://en.wikipedia.org/wiki/List_of_Scottish_monarchs)). The funded project treats
minorities as "recurring shocks to personalized rule" and will build the first comparative dataset, partly with language
models over documents
([Gothenburg](https://www.gu.se/en/research/chaining-the-leviathan-child-monarchs-regencies-power-sharing-and-their-consequences-for-politics)).

Where it meets Ageforge: `regency()` in core/src/dynasty.rs lets a cruel regent kill the child at 4% a year; nothing
measures minority share, length or ending.

### Balance-of-power failure (Wohlforth et al. 2007; Hui 2005; Wight 1977)
Wohlforth, Little, Kaufman, Kang, Charles Jones, Hui, Eckstein, Deudney, Brenner (EJIR 2007); Victoria Tin-bor Hui;
Martin Wight.

The 2007 study challenged the universal form of balance-of-power theory with eight counterexamples (Assyria, the
Hellenistic states against Rome, the Warring States against Qin and five more), arguing hegemony is likely when a rising
power can absorb and administer conquests and the system's boundaries stay stable ([Wikipedia
summary](https://en.wikipedia.org/wiki/Balance_of_power_(international_relations))). The finding is disputed
(Eilstrup-Sangiovanni 2009). Wight wrote that "most states systems have ended in the universal empire"
([same](https://en.wikipedia.org/wiki/Balance_of_power_(international_relations))). Hui argues Qin's unification "was
not a natural or inevitable process" ([Hui](https://politicalscience.nd.edu/people/faculty/victoria-tin-bor-hui/)).

Where it meets Ageforge: hegemony is historically possible, so the problem is not that one power dominates but that in
the 617-year test world one house held 41 of 49 thrones, apparently across all four peoples (not yet checked across
seeds). The historical case concerns states absorbing territory, not dynastic accumulation across peoples (an inference,
not a published finding).

### ORBIS
Walter Scheidel, Elijah Meeks, Jonathan Weiland (Stanford); 2012 to now; live.

751 sites, 84,631 km of road, 28,272 km of river and canal, 900 sea routes; sea legs close in months when waves of 12
feet or more occur 10% of the time; five short routes stay open (three ferries plus the Gibraltar and Dover crossings)
([ORBIS v1.0](https://orbis.stanford.edu/orbis2012/ORBIS_v1paper_20120501.pdf)). With the faster ship, almost all
Mediterranean trips longer than a day fall within ±30% of the reported times, against a reference sample of 117 routes.
Edict freight rates correlate with sailing days at r = 0.88; river freight costs 0.0034 denarii per kg-km downstream and
0.0068 up, against 0.028-0.035 by donkey or wagon
([same](https://orbis.stanford.edu/orbis2012/ORBIS_v1paper_20120501.pdf)). The authors dropped linking every pair of
coastal sites within 500 miles once it was clear this would take months of computing and give a "speciously efficient
sailing environment" ([same](https://orbis.stanford.edu/orbis2012/ORBIS_v1paper_20120501.pdf)).

Where it meets Ageforge: core/src/trade.rs has roads, sea legs and quays but no rivers and two seasons with no storm
closure.

### Galton-Watson branching
Bienaymé (1845), Galton and Watson (1873-75), Steffensen (1930), Lotka (1931); settled theory.

A line dies out with certainty unless mean heirs per holder exceed 1; above that, extinction is the smallest root of d =
h(d) ([Galton-Watson process](https://en.wikipedia.org/wiki/Galton%E2%80%93Watson_process)). With offspring 0, 1, 2 at
0.1, 0.6, 0.3 (mean 1.2), a line still dies a third of the time, almost all within 10-20 generations ([Branching
process](https://en.wikipedia.org/wiki/Branching_process)). Hull found a two-sex process gives "a somewhat higher"
extinction probability than Lotka's one-sex figure ([Hull
2001](https://www.cambridge.org/core/journals/journal-of-applied-probability/article/reconsideration-of-lotkas-extinction-probability-using-a-bisexual-branching-process/7CC8C80D4804834C7831164BB48B2655)).

Where it meets Ageforge: `primo_heir` walks lines through either sex, and when a line fails `pool` adds the four most
prestigious nobles of other houses while `claim_score` adds house prestige / 100 with no cap (core/src/dynasty.rs).
Failed lines are refilled preferentially by the strongest house. That this drives the 41-of-49 outcome is an inference
to test, not a measurement.

### Lifespans of the European Elite (Cummins 2017)
Neil Cummins (LSE); Journal of Economic History 77(2).

115,650 nobles who died over 20, born 800-1800
([Cummins](https://researchonline.lse.ac.uk/id/eprint/83576/1/Cummins_Lifespans%20of%20european%20elite_2017.pdf)).
Battle deaths are detected by improbable shared death dates: 30% of noble men died in battle before 1550, under 5%
after. Adult age at death in England rose from 48 (born 800-1400) to 54 and then 56. Noble plague years ran 1.5-2 times
normal deaths, against almost 30 times in Siena in 1363, and noble women had higher plague-season odds (1.16-1.26).
Cummins calls the plague result a lower bound, since wiped-out lineages are less likely to survive in family trees
([same](https://researchonline.lse.ac.uk/id/eprint/83576/1/Cummins_Lifespans%20of%20european%20elite_2017.pdf)).

Where it meets Ageforge: the age-at-death band (44-52) is measured on all notables, not house members; there is no
battle-death or noble plague row.

### A Network of Thrones (Benzell and Cooke 2021)
Seth Benzell and Kevin Cooke; AEJ: Applied 13(3).

87,241 dyad-years of European monarchies, 1495-1918; apolitical deaths of relatives on the kinship path between two
rulers serve as a natural experiment ([appendix](https://www.aeaweb.org/content/file?id=14782)). Complete disconnection
of rulers whose children had married raised the yearly chance of war by 9.5 points; nearly half the post-1800 fall in
war is credited to growing kinship ([AEA](https://www.aeaweb.org/research/familial-ties-network-thrones)), and the share
of monarchs with kinship ties increased threefold ([article](https://www.aeaweb.org/articles?id=10.1257/app.20180521)).

Where it meets Ageforge: an alliance marriage adds +25 to relations once and can even give a claim for war; no
ruler-to-ruler kinship distance exists.

### The Rise and Fall of Imperial China and "Sons and Lovers" (Wang)
Yuhua Wang (Harvard); working paper 2018, book 2022.

Of 282 Chinese emperors, 53.9% died naturally, 26.95% were removed by elites (12.09% murdered, 8.51% deposed, 6.03%
forced to abdicate, 0.35% suicide), 11.34% fell in civil war, 2.48% in external war, 2.12% to family, 3.19% other ([Wang
2018](https://www.Gwern.net/doc/history/2018-wang-2.pdf)). In the pooled China-Europe sample, rulers with at least one
son (among those with any child) had a deposition hazard ratio of 0.47-0.57; in China a son as heir apparent gave
0.18-0.27 against deposition by elites. Wang calls the son-as-successor estimate "merely correlational"
([same](https://www.Gwern.net/doc/history/2018-wang-2.pdf)). Strong elite networks both threatened emperors and made the
state capable ([Fairbank](https://fairbank.fas.harvard.edu/research/blog/how-an-emperor-can-lose-his-power/)).

Where it meets Ageforge: `Reign::how` records each ending, but the books count only murders; having a son does not
change plot odds.

### SOCSIM and rsocsim
Hammel, Wachter and others (Berkeley, from 1976); R port by Theile, Alburez-Gutierrez and others (MPIDR); rsocsim 1.9.18
on CRAN, 2026-06-05, GPL-3.

A closed population grows person by person from monthly age- and sex-specific rates; each event's waiting time is drawn
and the shortest wins ([rsocsim](https://mpidr.github.io/rsocsim/)). Output is one row per person with kin IDs, and
marriages in a separate file ([reference](https://mpidr.github.io/rsocsim/reference/index.html)). Its makers warn that
runs sharing a folder can corrupt one another ([rsocsim](https://mpidr.github.io/rsocsim/)).

Where it meets Ageforge: the scientific counterpart of its people model; the calibration book has no kin counts
(siblings, cousins, living heirs at accession).

### Cliopatria
Bennett, Mutch, Tollefson and others (Seshat); Scientific Data 12:247, Feb 2025; initial version.

One GeoJSON row per polity per unchanged span, 3400 BCE-2024 CE; polities are included if they cover at least 5,000 km²
and last at least 50 years; composites (empires, personal unions) are explicit ([Cliopatria
paper](https://www.ebi.ac.uk/europepmc/webservices/rest/PMC11822181/fullTextXML)). Most polities, including the largest,
last "just a few centuries". Areas match Seshat's own with a nearly 1:1 fit explaining nearly 90% of variance, and size
statistics resemble Taagepera's apart from more steppe empires. Validation was "largely by visual inspection", and
sparse early maps make ancient borders look stable
([same](https://www.ebi.ac.uk/europepmc/webservices/rest/PMC11822181/fullTextXML)). Record counts differ by release
(about 15K in the paper, about 14K in the [README](https://github.com/Seshat-Global-History-Databank/cliopatria)).

Where it meets Ageforge: the source for bands on realm count per area, largest-realm share and realm lifespan, all
absent.

### Cultural transmission (Cavalli-Sforza and Feldman; McElreath and Strimling)
Cavalli-Sforza and Feldman (1981); Boyd and Richerson; McElreath and Strimling (Current Anthropology 2008).

Under vertical transmission alone, selection keeps what wins; oblique copying from non-parents can spread traits against
it, as in the fall of Italian family size
([SEP](https://plato.stanford.edu/archives/spr2023/entries/evolution-cultural/)). Conformist bias "can overcome the
effects of error-prone learning" ([same](https://plato.stanford.edu/archives/spr2023/entries/evolution-cultural/)).
Vertical learning is favoured in stable environments; oblique learning "recovers more quickly from rapid environmental
change", and parent-only learning does not keep groups distinct unless there is no migration ([McElreath and
Strimling](https://collections.lib.utah.edu/dl_files/16/17/16178ee1fbee35acedd8212df3b2a81181f8d0da.pdf)).

Where it meets Ageforge: house doctrine changes "by inheritance only" (core/src/minds.rs); there is no oblique, prestige
or conformist route, so theory predicts doctrines lag after each warm or cold age.

### Dörner's microworlds
Dietrich Dörner (Bamberg) and colleagues; Lohhausen published 1983; Phil. Trans. R. Soc. B 1990; Dörner and Funke 2017.

In Moro, deep wells and tsetse control grow the herds until a slight drop in rain brings overgrazing and famine within
about 12 simulated years ([Dörner 1990](https://www.gwern.net/doc/existential-risk/1990-dorner.pdf)). Subjects checked
the effects of only 30-50% of their measures, falling below 10% after a crisis in year 10; successful subjects asked
many questions before acting, and a thermostat task separated oscillating "doers" from converging "wait-and-see"
subjects ([same](https://www.gwern.net/doc/existential-risk/1990-dorner.pdf)). Dörner's remedy for forgetting is
"spatialization" of time with diagrams. In Lohhausen (over 2,000 variables) staying calm predicted performance, not IQ
([Dörner and Funke](https://www.frontiersin.org/articles/10.3389/fpsyg.2017.01153/full)).

Where it meets Ageforge: seats already get "What came of your last decisions" (game/src/immersion.rs); there is no
time-series view, no attribution of delayed effects, and no scoring of seat behaviour.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Asabiya model and metaasabiya | Turchin's cohesion-territory equations give one rise and fall; a second slow resource gives repeated cycles | Ageforge cohesion is a function of present state, not a stock | [Cheon and Poghosyan](https://arxiv.org/html/1512.07715v2) |
| Lawson and Oak 2014 | Faction game: a state is "least stable when its leadership is at the height of its political power"; not validated on data | Strength can conceal fragility | [PLOS ONE](https://pmc.ncbi.nlm.nih.gov/articles/PMC4014536) |
| Generalised Gompertz law (2026) | An ever-growing administrative cost fitted to 14 empires; eight excluded, curves "stylized trajectories" | Ageforge's administrative burden is a fixed cap | [Roman et al.](https://arxiv.org/html/2608.29202v1) |
| HANDY | Commoner-elite-nature model; Akhavan and Yorke prove elite-dominated conditions force collapse | Do not let elites grow by rule faster than commoners | [Akhavan and Yorke](https://arxiv.org/pdf/1908.02870) |
| Tainter formalised | Shortfalls recruit administrators who never revert; best output near 6% administrators | Ageforge's admin innovations cost nothing | [Schunck et al.](https://arxiv.org/html/2102.06698v3) |
| Currie et al. 2010 | Phylogenetic test on 84 Austronesian societies: rises stepwise; increase-only models ranked 5th and 6th | Realms end in one step; no demotion of an empire to a kingdom | [HRAF](https://hraf.yale.edu/documents/1053) |
| MERCURY and its ABC study | Roman tableware trade; ABC over about 2.04 million runs ranks three learning hypotheses, without absolute validation | Method for trade, too costly for full worlds | [Carrignon, Brughmans, Romanowska](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0240414) |
| Sensitivity guides | Extended one-at-a-time first, Sobol and Morris after; Thiele's pattern cost and measured budgets | No sensitivity analysis exists in core/src | [ten Broeke et al.](https://www.jasss.org/19/1/5.html), [Thiele et al.](https://www.jasss.org/17/3/11.html) |
| Epstein civil violence | Revolt when grievance minus risk exceeds a threshold; a sudden legitimacy drop sparks revolt, a slow one does not | Risings run at 36.3 a century against a 2-5 band | [Epstein 2002](https://pmc.ncbi.nlm.nih.gov/articles/PMC128592/) |
| Sugarscape | Skewed wealth emerges from vision and metabolism rules | Ageforge's wealth split is "an input, not a finding" | [NetLogo](https://ccl.northwestern.edu/netlogo/models/Sugarscape3WealthDistribution) |
| Village Ecodynamics | Mesa Verde households; no quantitative comparison, single runs | Cautionary against single-seed reporting | [Cockburn et al.](https://www.jasss.org/16/4/4.html) |
| ABM frameworks | krABMaga (Rust) offers sweeps, genetic and Bayesian exploration | Shape for a headless experiment runner | [krABMaga](https://github.com/krABMaga/krABMaga) |
| Validation surveys | Indirect calibration, Werker-Brenner, history-friendly; nine methods incl. role-play | Ageforge does indirect calibration without the filtering step | [Windrum et al.](https://www.jasss.org/10/2/8.html), [Collins et al.](https://www.jasss.org/27/1/11.html) |
| Eisner, Killing Kings | 1,513 monarchs; 15% murdered, about 10 per 1,000 ruler-years; murders come in waves | Already the base of `MURDERS`; contagion unmodelled | [Cambridge](https://www.cam.ac.uk/research/news/killing-kings) |
| Milanovic, Lindert, Williamson | 28 pre-industrial Ginis, mean 45.7; extraction ratio median 75.5% | No income Gini in the book | [Economic Journal](https://stonecenter.gc.cuny.edu/files/2011/03/Milanovic-pre-industrial-inequality-2011.pdf) |
| Dube and Harish, Queens | 193 reigns in 18 polities that had a queen; at war in 30% of years | No realm-years-at-war band | [2019 draft](https://harishsp01.github.io/papers/Harish%20Dube%20Queens.pdf) |
| Onishi 2026 (preprint) | Weibull k of reigns: hereditary 1.298, elective 1.019 | One-number hazard shape check | [Research Square](https://assets-eu.researchsquare.com/files/rs-9296676/v1/b984deaf-ee50-4111-9af0-a266cdf9239a.pdf?c=1779691268) |
| Karaman and Pamuk | Tax per head in days of wages; under 5 in most of Europe 1500-1550 | Crown revenue against wages | [LEQS](https://www.lse.ac.uk/assets/ERPA/ei/fullText/LEQSPaper37.htm) |
| Abramson 2017 | European borders 1100-1790; small states stayed modal | Realm size distribution | [IO](https://www.cambridge.org/core/product/BAFAD6019A07EFA5219B247131839264/core-reader) |
| Asch, Aristocracy and Gentry | Nobility 1-2% (at most 3%) in Germany, France, England; 5-10% in Poland, Hungary, Castile | No nobility-share band | [encyclopedia.com](https://encyclopedia.com/history/encyclopedias-almanacs-transcripts-and-maps/aristocracy-and-gentry) |
| Brecke Conflict Catalog | Conflicts of 32+ deaths since 1400 | War deaths per capita | [OWID](https://ourworldindata.org/grapher/global-death-rate-in-violent-political-conflicts-over-the-long-run) |
| Coale and Demeny tables | Four regional mortality families; West recommended when pattern unknown | Only four mortality points are checked | [IUSSP](https://demographicestimation.iussp.org/content/introduction-model-life-tables) |
| GPIH | Price and wage series; welfare ratio = wage x 250 / (3 x basket) | No real-wage measure | [Allen et al.](https://gpih.ucdavis.edu/files/Allen_et_al.pdf) |
| HYDE 3.2 | Gridded population and land use, rule-based field allocation | Density and cropland; settings and maps | [ESSD 2017](https://essd.copernicus.org/articles/9/927/2017/essd-9-927-2017.pdf) |
| Clark, The Son Also Rises | Surname persistence 0.7-0.8 per generation against 0.41-0.48 parent-child | No intergenerational persistence row | [EEH](https://faculty.econ.ucdavis.edu/faculty/gclark/The%20Son%20Also%20Rises/EEH%202014.pdf) |
| CBDB | Prosopography with composed kin codes, step distances and per-record sources | Model for a person and kin export | [User guide](https://cbdb-project.github.io/cbdb-user-guide/chapter_2_the_structure_of_cbdb) |
| Axelrod, Complexity of Cooperation | Essays incl. "Building New Political Actors": tribute and commitments forming clusters | Minimal model of blocs | [Axelrod](https://public.websites.umich.edu/~axe/research/Building.pdf) |

## What holds across the family

- **Succession is the hinge of political instability.** Gavrilets et al. found chief tenure the largest control on
  chiefdom lifetime; Kokkonen and Sundell and Wang tie succession law and sons to deposition, Smith ties military
  exposure to succession custom and reign length, Blaydes and Chaney tie military institutions to deposition, and Eisner
  finds young rulers most at risk.
- **One aggregate fit says little about mechanisms.** Janssen's no-agent null nearly matched Artificial Anasazi; Madge
  et al. found the Turchin map fit hides wrong polity shapes; POM calls for several patterns at several scales, and
  Windrum et al.'s indirect calibration holds a model to several stylised facts.
- **Ablation and nulls localise causes.** Turchin's Table 1, Janssen's carrying-capacity null and POM's strong inference
  all score a model with a mechanism removed.
- **Replication needs more than the paper.** Janssen (dead link, description against code), Madge et al. (APL listing
  and author help) and ODD 2020 ("describe what the program does") make the same point.
- **Coding choices move the numbers.** Kokkonen and Sundell's two codings differ two to three times; Cliopatria's
  composites change rankings; Scheffer and Arbesman disagree on hazard shape with different samples.
- **Concentration happens but does not last.** Wight and Wohlforth et al. treat hegemony as historically common; the
  Capetian and Habsburg peaks split within a generation; Cliopatria finds most polities, the largest included, last a
  few centuries.
- **Indices are reading aids, not laws.** Stachowiak and Pasek find the elite equation ill-posed; CrisisDB finds no
  typical crisis; Cederman warns a power law proves little.

## Where Ageforge stands

Ahead of the family:
- Worlds replay byte for byte and `ageforge verify` proves it, with rules versioned (`RULES_VERSION = 40`,
  core/src/lib.rs) and golden hashes; Artificial Anasazi and Turchin 2013 both needed a second team to reconstruct the
  code.
- Every world writes its own calibration report, with sample floors that print "too few to judge" and failures printed
  OUTSIDE (game/src/books.rs), which ODD 2020 asks for and says is often skipped. Gavrilets, Turchin 2013, Cederman and
  the asabiya and Gompertz models validate against one aggregate map or one fitted distribution.
- Rule changes are judged on paired seeds with nudged baselines (`stats --spread`); none of the validation surveys
  describes an equivalent regression test.
- Realm endings are typed (conquest, partition, reunion, union, dying out) and secession is negotiated before it is
  fought; Cederman excludes secession and Turchin 2013 has only random collapse.
- Elite microdata is native: younger sons, cadet branches and lordships granted, bought and forfeited, which
  structural-demographic work must estimate.
- Bands are scaled by lifespan per people, with a separate steppe band for orcs, in line with Smith's regional split.

What the family has and Ageforge lacks:
- Any measure of throne or realm concentration, realm lifespan, realm count per area or hazard by realm age.
- Ruler-life rows: reign length, deposed share, accession age, exit types, minority share.
- Ablation runs, runtime constant overrides, sensitivity analysis or a formal calibration search.
- Intergenerational persistence, income Gini, real wages, full mortality schedules and kin counts.
- Oblique or prestige routes for cultural inheritance, and any kinship effect on war beyond a one-off marriage bonus.

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Concentration rows: largest house's share of thrones and throne-years (counted by ruling house, cadets apart), largest realm's share of towns and people, effective number of realms, independent realms over time; print without a verdict until a band is sourced, or as design from the Capetian and Habsburg peaks | Wohlforth et al.; Wight; Gavrilets et al.; POM | game/src/books.rs `world_bands`; core/src/metrics.rs `HouseTable` | 5 | S | Read-only; book hashes re-stored; band is design |
| House branching-factor diagnostic: mean heirs who go on to hold, and Galton-Watson extinction q per house | Galton-Watson | metrics.rs, books.rs | 5 | S | Read-only; noisy for small houses, needs a sample floor |
| Cap or saturate the prestige term in `claim_score` and weight blood and nearness over prestige in `pool`; judge concentration on 12 seeds | Galton-Watson; Wang | core/src/dynasty.rs | 5 | M | Rules bump; may raise civil wars and houseless claimants |
| Test the two hegemony conditions with paired seeds: a cost of holding many crowns, and outside entrants | Wohlforth et al.; Hui | governance.rs, dynasty.rs, war.rs; stats harness | 5 | M | Experiment is read-only; any shipped rule needs a bump |
| Realm survival curve and hazard by age band for all realms, dynastic change reported apart (Scheffer et al. call many dynastic changes largely a replacement of the ruling elite) | Scheffer et al.; Arbesman | books.rs `fraying_bands`; core/examples/realm_lives.rs | 5 | S | Read-only; historical samples are large states |
| Polity count, size and lifespan bands from a pinned Cliopatria release, with its 5,000 km² and 50-year filters applied to realms | Cliopatria | offline script, research note, books.rs | 5 | M | Check its licence first; composites change counts |
| Named constant overrides recorded in the world record, defaults equal to today's consts | krABMaga; Thiele et al.; Andrianakis et al. | core/src modules, meta.json, game/src stats | 5 | M | Replay must apply overrides before the first draw |
| Morris screening of 20-40 constants against the bands, then one-at-a-time plots of the top ones | SALib; ten Broeke et al. | new subcommand beside stats.rs | 5 | M | Needs overrides; short worlds miss slow effects |
| Ruler-life rows: tenure, deposed share in one stated coding, accession age, son-succession share, exit types (Wang's eight shares incl. 0.35%), Weibull k, split by people and government form | Kokkonen and Sundell; Smith; Wang; Onishi; Blaydes and Chaney | books.rs `finished_reigns`; a cause classifier on `Reign::how` | 5 | S | Read-only; free-text causes need a tested classifier; the split by "conquest or overthrow" is Ageforge's own reading |
| Child accessions, regency length and how minorities end (measure only); historians code the reign to the child, so moving tyranny to the regent is a design choice the record does not settle | Regnal lists; Kokkonen and Sundell | books.rs; dynasty.rs `regency` | 4 | S | Read-only; band from two kingdoms |
| Band distance per world (Thiele's cost), with the per-band table kept | Thiele et al.; POM | books.rs `Band`; stats.rs | 4 | S | One number loses information |
| Seat specification and health: program, model, prompt hash, parsing and retry policy, answered or not each year; warn when a seat never answers | ODD+LLM; Larooij and Tornberg | game/src agent seats; tools/agents/PROTOCOL.md | 4 | S | Recording does not make a model deterministic |
| Seat feedback and scoring: a 10-20 year series in the dispatch, named links from orders to later famine or bankruptcy, and a report of checked measures, flip-flopping and repeated failing orders | Dörner 1990; Dörner and Funke | game/src/immersion.rs, agents.rs, core/src/explain.rs | 4 | M | Longer prompts; attribution must name only real links |
| Oblique and prestige routes for doctrine: pull an heir's copy towards a fostering or regent house, or rarely the most prestigious house of the same people | Cavalli-Sforza and Feldman; McElreath and Strimling | core/src/minds.rs, on `mind_rng` | 4 | M | Rules bump; can flatten variety or spread a winner's doctrine |
| Elite overproduction index per realm: aspirants against positions and lordship income | SDT; Stachowiak and Pasek; SUERF brief | metrics.rs, books.rs; later titles.rs | 4 | M | Measuring is read-only; any feedback must be bounded |
| Mortality schedule by age group against Coale-Demeny West at matching level | Coale and Demeny; IUSSP | books.rs `calibration_bands` | 4 | M | Table values must be obtained and cited by version |
| Welfare ratio per town from a nutrient basket priced from the 29 goods | GPIH; Allen et al. | books.rs; economy.rs, trade.rs | 4 | M | Depends on what a day's wage means in the model |
| History matching of constants to the bands, in waves | Andrianakis et al.; Windrum et al. | outside script reading metrics.json | 4 | L | Hundreds of worlds per wave; new defaults need a bump |
| Son and named-heir guard in `plots`, and raised risk after a murdered predecessor | Wang; Eisner (BJC) | dynasty.rs `plots` | 4 | M | Rules bump; re-tune to stay in `MURDERS` |
| Ablation switches for doctrine, alliance marriage, plots and breakaways, with a contribution table | Turchin et al.; Janssen; POM | dynasty.rs, court.rs, minds.rs, governance.rs | 3 | M | Extra code paths; ablated worlds must be labelled |
| Succession-linked rows: share of frays and endings within 5-10 years of a death or regency | Gavrilets et al. | war.rs `weakness`, metrics.rs | 3 | S | Logging the cause may change the save format |
| Crisis records with a consequence count | CrisisDB | war.rs, titles.rs, books.rs | 3 | M | The checklist is Ageforge's own design |
| Stress composite (Psi) per realm as a reading aid, not a band | SDT; Stachowiak and Pasek | metrics.rs, realms book | 3 | M | Contested index |
| Realm-years at war (reference: 30% in Dube and Harish's queen-ruled sample) and the heavy-tail shape of war sizes | Dube and Harish; Cederman | war.rs, books.rs | 3 | S | Shape check only; Cederman's slopes measure dyad-periods |
| Kinship restraint: shortest living kin path between rulers lowers war odds and lapses when a linking relative dies | Benzell and Cooke | war.rs, dynasty.rs | 3 | M | Rules bump; may entrench a dominant house |
| Elite demography rows: house members' adult age at death, battle deaths of noble men, noble plague-year index, nobility share of people | Cummins; Asch | books.rs; disease.rs | 3 | S | Named notables undercount lesser nobility |
| Status persistence: parent-child and house-level regressions of standing | Clark | books.rs | 3 | M | Wealth split is an input; cite numbers, not the genetic reading |
| Income Gini and extraction ratio from the towns' classes | Milanovic et al. | books.rs Economy table | 3 | S | Partly measures an assumed split |
| HYDE allocation rules for starting towns and fields in world settings and player maps | HYDE 3.2 | core/src/settings.rs, world generation | 3 | M | Changes generated worlds; weights in fixed RNG order |
| Density and land-use bands (global ranges public; regional lower and upper grids only on request) | HYDE 3.2 | books.rs `world_bands` | 3 | S | Needs a fixed cell size in km |
| River legs with direction-dependent cost, storm closure of sea legs, a few always-open crossings, no all-pairs sea links | ORBIS | core/src/trade.rs, disease.rs | 3 | L | Rules bump; price bands need re-checking |
| Person, kin and posting export with relation codes and step distances | CBDB | new export beside books.rs | 3 | M | Needs its own format version |
| Kin-count export and an offline rsocsim reference run | SOCSIM | books.rs or stats.rs | 3 | M | Monthly against yearly stepping |
| Model description in ODD order with a band-to-mechanism table and the yearly schedule | ODD 2020 | new doc beside README.md | 3 | M | Can drift; link to code names |
| Inbreeding coefficient for nobles, and ruler effects damped by charters | Ottinger and Voigtländer | dynasty.rs, minds.rs | 3 | L | Rules bump; pedigree walks cost time |

Left out because a premise did not hold: cohesion as a frontier-driven stock (Turchin's equation depends on size, not
war or peace), the "mamluk cutoff" as a scaled revolt chance (the model holds success odds fixed), and a war-size slope
read as proof of cascading conquest.

## Not confirmed

Entries used but unchecked: Scheffer et al. (the saturating hazard's functional form was not stated on the page);
Schunck et al. (its wording on mobility goes beyond the paper); ODD and ODD+LLM (the 0.35 to 1.00 figure is the share of
runs settling on the favoured convention, from a 20-seed reimplementation on a different model); the sensitivity guides
(ten Broeke's 10-20% Sobol error comes from an appendix test model and the "14 of 1,000 samples" figure from regression
analysis); the minimal models; the validation surveys; neural simulation-based inference (Dignum et al. say NPE and NRE
"generally" beat ABC).

Claims removed as unsupported: HANDY "is not a forecasting model"; Andrianakis's "10^11 times smaller" and the
emulator's speed; CrisisDB cases "suggested by historians" and outcomes unpredictable from "territorial size or
religion"; Arbesman's "Mongol-era" rows and "615 states"; that neither the Capetians nor the Habsburgs held an Orthodox
throne (the Habsburg title list includes Serbia and Bulgaria); a Ward dissertation on child kingship; "steady" rise of
inequality and Alfani's tax-record basis; a 50-year plague levelling band; Hull's result as evidence about male-line
law.

Not confirmed on any page opened: Turchin 2013's exact collapse formula; Bennett 2016's extension; Secular Cycles phase
dates and instability rates; Wohlforth et al.'s full text and the names of five of its eight cases; numeric ranges for
hegemony; Coale-Demeny table values; Axelrod's tribute-model parameters; Lotka's fitted parameters; Wang's "64%" and
"130 crowned princes"; Benzell and Cooke's exact network measure; Blaydes and Chaney's absolute reign lengths;
Lohhausen's subject and population counts; Dörner and Güss's 24 errors; Cliopatria's licence; Dube and Harish's
published magnitude (39 points is from the 2019 draft); Ciliberti 2025 and Taagepera 1997 lifetimes. No entry in this
family was dropped as wrong.

## Sources

- [Gavrilets, Anderson, Turchin, History & Mathematics
  reprint](https://www.socionauki.ru/book/files/history_and_mathematics_4/136-158.pdf)
- [Turchin et al. 2013, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC3799307/)
- [Madge et al. 2019 replication](https://arxiv.org/pdf/1903.11729)
- [Structural-demographic theory page](https://peterturchin.com/research/structural-demographic-theory)
- [Stachowiak and Pasek, PSI of Poland](https://arxiv.org/html/2405.01163v2)
- [Turchin 2025, end times](https://peterturchin.substack.com/p/how-do-societies-end-end-times)
- [SUERF Policy Brief
  1359](https://www.suerf.org/wp-content/uploads/2026/02/SUERF-Policy-Brief-1359_Hoyer-Francois-Reddish-Bennett-Turchin.pdf)
- [CrisisDB, Social Science
  History](https://www.cambridge.org/core/product/identifier/S0145553225101132/type/journal_article)
- [GLOBAIA, The Tides of Societies](https://globaia.org/tides/)
- [Cederman working paper](https://pdodds.w3.uvm.edu/files/papers/others/2002/cederman2002u.pdf)
- [Cederman, APSR 2003](https://www.cambridge.org/core/product/identifier/S0003055403000571/type/journal_article)
- [Scheffer et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10691336/)
- [Arbesman 2011](https://gwern.net/doc/history/2011-arbesman.pdf)
- [Cheon and Poghosyan, metaasabiya](https://arxiv.org/html/1512.07715v2)
- [Lawson and Oak 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4014536)
- [Roman, Jayakumar, Wiesner 2026](https://arxiv.org/html/2608.29202v1)
- [Akhavan and Yorke on HANDY](https://arxiv.org/pdf/1908.02870)
- [Schunck et al., Tainter formalised](https://arxiv.org/html/2102.06698v3)
- [Currie et al., HRAF summary](https://hraf.yale.edu/documents/1053)
- [Pattern-oriented modelling review](https://pmc.ncbi.nlm.nih.gov/articles/PMC3223804/)
- [ODD 2020](https://www.jasss.org/23/2/7.html)
- [ODD+LLM](https://arxiv.org/abs/2611.08932)
- [Janssen, Artificial Anasazi](https://www.jasss.org/12/4/13.html)
- [Andrianakis et al. 2015](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003968)
- [Carrignon, Brughmans, Romanowska 2020](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0240414)
- [ten Broeke et al. 2016](https://www.jasss.org/19/1/5.html)
- [Thiele, Kurth, Grimm 2014](https://www.jasss.org/17/3/11.html)
- [SALib Morris sampler](https://salib.readthedocs.io/en/latest/api/SALib.sample.morris.html)
- [Epstein 2002](https://pmc.ncbi.nlm.nih.gov/articles/PMC128592/)
- [Sugarscape wealth model](https://ccl.northwestern.edu/netlogo/models/Sugarscape3WealthDistribution)
- [Village Ecodynamics model](https://www.jasss.org/16/4/4.html)
- [krABMaga](https://github.com/krABMaga/krABMaga)
- [Windrum, Fagiolo, Moneta 2007](https://www.jasss.org/10/2/8.html)
- [Collins, Koehler, Lynch 2024](https://www.jasss.org/27/1/11.html)
- [Larooij and Tornberg 2025](https://arxiv.org/abs/2504.03274)
- [Kokkonen and Sundell 2014](https://gup.ub.gu.se/file/135245)
- [Smith, Storm from the
  Steppes](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/5C02DCBEA731533340E3D6B144C32924/S000305542510097Xa.pdf/storm_from_the_steppes_warfare_and_succession_institutions_in_premodern_eurasia_10001799_ce.pdf)
- [Ottinger and Voigtländer, History's
  Masters](https://www.anderson.ucla.edu/faculty_pages/nico.v/Research/Historys_Masters_WP.pdf)
- [Milanovic, Lindert, Williamson
  2011](https://stonecenter.gc.cuny.edu/files/2011/03/Milanovic-pre-industrial-inequality-2011.pdf)
- [Dube and Harish, Queens, 2019 draft](https://harishsp01.github.io/papers/Harish%20Dube%20Queens.pdf)
- [Capetian dynasty](https://en.wikipedia.org/wiki/Capetian_dynasty)
- [House of Habsburg](https://en.wikipedia.org/wiki/House_of_Habsburg)
- [List of English monarchs](https://en.wikipedia.org/wiki/List_of_English_monarchs)
- [List of Scottish monarchs](https://en.wikipedia.org/wiki/List_of_Scottish_monarchs)
- [Chaining the
  Leviathan](https://www.gu.se/en/research/chaining-the-leviathan-child-monarchs-regencies-power-sharing-and-their-consequences-for-politics)
- [Onishi 2026
  preprint](https://assets-eu.researchsquare.com/files/rs-9296676/v1/b984deaf-ee50-4111-9af0-a266cdf9239a.pdf?c=1779691268)
- [Karaman and Pamuk working paper](https://www.lse.ac.uk/assets/ERPA/ei/fullText/LEQSPaper37.htm)
- [Brecke data via Our World in
  Data](https://ourworldindata.org/grapher/global-death-rate-in-violent-political-conflicts-over-the-long-run)
- [Abramson 2017](https://www.cambridge.org/core/product/BAFAD6019A07EFA5219B247131839264/core-reader)
- [Asch, Aristocracy and
  Gentry](https://encyclopedia.com/history/encyclopedias-almanacs-transcripts-and-maps/aristocracy-and-gentry)
- [Balance of power, Wikipedia](https://en.wikipedia.org/wiki/Balance_of_power_(international_relations))
- [Hui faculty biography](https://politicalscience.nd.edu/people/faculty/victoria-tin-bor-hui/)
- [IUSSP model life tables](https://demographicestimation.iussp.org/content/introduction-model-life-tables)
- [ORBIS v1.0 paper](https://orbis.stanford.edu/orbis2012/ORBIS_v1paper_20120501.pdf)
- [Allen et al., GPIH working paper 1](https://gpih.ucdavis.edu/files/Allen_et_al.pdf)
- [HYDE 3.2, ESSD 2017](https://essd.copernicus.org/articles/9/927/2017/essd-9-927-2017.pdf)
- [Axelrod, Building New Political Actors](https://public.websites.umich.edu/~axe/research/Building.pdf)
- [Galton-Watson process](https://en.wikipedia.org/wiki/Galton%E2%80%93Watson_process)
- [Branching process](https://en.wikipedia.org/wiki/Branching_process)
- [Hull
  2001](https://www.cambridge.org/core/journals/journal-of-applied-probability/article/reconsideration-of-lotkas-extinction-probability-using-a-bisexual-branching-process/7CC8C80D4804834C7831164BB48B2655)
- [Cummins 2017](https://researchonline.lse.ac.uk/id/eprint/83576/1/Cummins_Lifespans%20of%20european%20elite_2017.pdf)
- [Eisner, Cambridge release](https://www.cam.ac.uk/research/news/killing-kings)
- [Benzell and Cooke article](https://www.aeaweb.org/articles?id=10.1257/app.20180521)
- [Benzell and Cooke, AEA Research Highlight](https://www.aeaweb.org/research/familial-ties-network-thrones)
- [Benzell and Cooke online appendix](https://www.aeaweb.org/content/file?id=14782)
- [Wang 2018 working paper](https://www.Gwern.net/doc/history/2018-wang-2.pdf)
- [Wang, Fairbank post](https://fairbank.fas.harvard.edu/research/blog/how-an-emperor-can-lose-his-power/)
- [rsocsim documentation](https://mpidr.github.io/rsocsim/)
- [rsocsim reference index](https://mpidr.github.io/rsocsim/reference/index.html)
- [CBDB user guide](https://cbdb-project.github.io/cbdb-user-guide/chapter_2_the_structure_of_cbdb)
- [Blaydes and Chaney online
  appendix](https://static.cambridge.org/content/id/urn:cambridge.org:id:article:S0003055412000561/resource/name/S0003055412000561sup001.pdf)
- [Koyama on feudalism](https://www.broadstreet.blog/p/feudalism-as-a-contested-concept)
- [Cliopatria paper](https://www.ebi.ac.uk/europepmc/webservices/rest/PMC11822181/fullTextXML)
- [Cliopatria repository](https://github.com/Seshat-Global-History-Databank/cliopatria)
- [Clark, surnames paper](https://faculty.econ.ucdavis.edu/faculty/gclark/The%20Son%20Also%20Rises/EEH%202014.pdf)
- [SEP, Cultural Evolution](https://plato.stanford.edu/archives/spr2023/entries/evolution-cultural/)
- [McElreath and Strimling
  2008](https://collections.lib.utah.edu/dl_files/16/17/16178ee1fbee35acedd8212df3b2a81181f8d0da.pdf)
- [Dörner 1990](https://www.gwern.net/doc/existential-risk/1990-dorner.pdf)
- [Dörner and Funke 2017](https://www.frontiersin.org/articles/10.3389/fpsyg.2017.01153/full)
