# Friends and rivals outside the court: research (2026-12-09)

Issue #73 found three faults in how Ageforge's people hold one another: a weak hook replaced a strong one, friendships
and rivalries formed on their own only between a ruler and their council, and nothing ended a rivalry but a played
person. This note gathers what social science and medieval history say about how ties form among people who share a
place or a group, how they decay, and how quarrels end, and then says what the world now does (`core/src/opinion.rs`).

Each figure carries the source it was read in. Sources marked "search result" were seen only as a summary in a search
this session, not opened. What is history and what is design (a number chosen for the world) is said at each step.

## 1. Who becomes friends: sharing a place and a group

- **Propinquity.** The effect "was first theorized by psychologists Leon Festinger, Stanley Schachter, and Kurt Back in
  what came to be called the Westgate studies conducted at MIT (1950)": friendships among married students followed
  the layout of their housing ([Wikipedia, Propinquity](https://en.wikipedia.org/wiki/Propinquity)). The review
  below calls space "perhaps the most basic source of homophily: We are more likely to have contact with those who are
  closer to us in geographic location than those who are distant", and cites the Westgate dormitories among its
  examples.
- **Foci.** McPherson, Smith-Lovin and Cook, "Birds of a Feather: Homophily in Social Networks", *Annual Review of
  Sociology* 27 (2001), 415-44 ([PDF](https://pdodds.w3.uvm.edu/files/papers/others/2001/mcpherson2001.pdf)):
  - "Geographic propinquity, families, organizations, and isomorphic positions in social systems all create contexts in
    which homophilous relations form."
  - "School, work, and voluntary organizational foci provide the great majority of ties that are not kin (Louch 2000,
    p. 53), supporting Feld's (1981, 1982, 1984) argument that focused activity puts people into contact with one
    another to foster the formation of personal relationships." Shrum et al. found "88% of all third graders'
    friendship ties are formed in their own grade at school."
- **Homophily.** The same review opens "Similarity breeds connection", and ranks the divides: "Homophily in race and
  ethnicity creates the strongest divides in our personal environments, with age, religion, education, occupation, and
  gender following in roughly that order." Lazarsfeld and Merton's "status homophily" (similar station) is one of its
  two kinds.
- **How many.** Zhou, Sornette, Hill and Dunbar, "Discrete hierarchical organization of social group sizes" (*Proc. R.
  Soc. B*, 2005; [arXiv](https://ar5iv.labs.arxiv.org/html/cond-mat/0403299)): the innermost layer, the support clique
  ("the set of individuals from whom the respondent would seek personal advice or help in times of severe emotional and
  financial distress"), has a mean size of 4.6; the next, the sympathy group of those "with whom one has special
  ties", 14.3.

## 2. How ties decay

- **Dissolution mirrors formation.** McPherson et al.: "Ties between nonsimilar individuals also dissolve at a higher
  rate"; "the patterns of tie dissolution mimic those of tie formation, but perhaps in a somewhat weaker manner." Of
  Burt's four-year study of bankers' ties (Burt, "Decay functions", *Social Networks* 22, 2000): "ties among bankers
  survive much longer than ties between bankers and those outside the banker role." Family ties last: "because of their
  strong affective bonds and slow decay", they tolerate more difference than "more voluntary, easier to dissolve ties".
- **Ties need upkeep.** Raeder, Lizardo, Hachen and Chawla, "Predictors of short-term decay of cell phone contacts in a
  large scale communication network" ([arXiv 1102.1753](https://ar5iv.labs.arxiv.org/html/1102.1753)): "In general
  embeddedness increases the odds that a tie will persist", and reciprocated contact predicts persistence.
- **Friends cost more than kin** (search result): Roberts and Dunbar, "The costs of family and friends: an 18-month
  longitudinal study of relationship maintenance and decay" (*Evolution and Human Behavior* 32, 2011;
  [ORA record](https://ora.ox.ac.uk/objects/uuid:0a8fe8a0-ee1a-47de-b70f-06da958af4a5)) followed 25 students from
  school to university; the emotional intensity of friendships fell more than that of kin ties when contact fell.

## 3. How quarrels end

- **Grudges fade, goodwill does not return by itself.** McCullough, Fincham and Tsang, "Forgiveness, Forbearance, and
  Time" (*JPSP* 84, 2003, 540-557; [PDF](https://pages.ucsd.edu/~memccullough/Papers/FFT_JPSP.pdf)), followed 73
  students weekly after a hurt: "people's avoidance and revenge motivations tend to decrease over time", but "people do
  not reliably demonstrate increases over time in benevolence motivations"; they expected the motivations of those
  who suffered "relatively severe transgressions to decrease more slowly".
- **Peace is made with those who matter** (search result): the valuable relationships hypothesis (de Waal and Aureli,
  1997) holds that reconciliation is likelier between partners whose relationship is worth more; a review in the
  results: "in nonhuman primates, a higher reconciliation tendency is directed toward valuable partners (friends and
  kin)".
- **Medieval peace-making was an institution.**
  - The *loveday* (*dies amoris*): a day set to settle a quarrel by arbitration rather than judgement. Clanchy traced it
    to a twelfth-century maxim, "agreement prevails over law, and love over judgement"; lovedays "often broke down"
    (in 1411 one party ambushed the other on the way, "with 500 armed men"), and some ended in feasts "which the entire
    manor attended" ([Wikipedia, Loveday](https://en.wikipedia.org/wiki/Loveday_(arbitration)), citing Bennett 1958
    and Clanchy 1983).
  - **Guilds settled their members' quarrels.** The Cambridge guild returns of 1388
    ([trans-lex.org](https://www.trans-lex.org/801300/)): in the Guild of St Katherine, if "disputes shall spring up
    between the brothers or sisters of our guild", the Warden "within six days ... with the help and advice of two
    brothers of our guild ... shall take pains to settle the said conflicts and disputes", and one who refuses pays 40
    pence; the Guild of the Annunciation sends such disputes to "the arbitration ... of the Master and two fellows".
  - **The Church** (secondary): Dallen's summary of Bossy, "The Mass as a Social Institution, 1200-1700" (*Past and
    Present* 100, 1983): "Bossy then underscores the medieval Mass as expressive of the sense of solidarity and social
    cohesion" ([CTSA Proceedings](https://ejournals.bc.edu/index.php/ctsa/article/download/3456/3056/6118)).
  - **Peace did not always hold.** Gregory of Tours (*Histories* IX.19) tells of Sichar and Chramnesind of Tours:
    "Bishop Gregory of Tours, now aided by other authority figures, was able to bring Sichar and Chramnesind into
    negotiation"; "Both sides were fined"; they "settled back down in Tours and tried to coexist", until "Chramnesind
    could not bury his hate for Sichar" and killed him
    ([The Historian's Hut](https://thehistorianshut.com/2020/03/08/the-christmas-feud-of-sichar-austregesil-and-chramnesind)).
    A Cambridge introduction in the search results adds that the two "became close friends after that and even shared a
    bed".
- **Sworn brotherhood.** Comrades in arms bound themselves by oath. Sir William Neville and Sir John Clanvowe "had a
  ceremony of 'wedded brotherhood'", "died on pilgrimage near Constantinople, Neville two days later than Clanvowe",
  and their tombstone "was sculpted with two helms kissing each others"
  ([Wikipedia](https://en.wikipedia.org/wiki/William_Neville_(Lollard_knight)), citing Bray, *The Friend*, 2006). A
  search result (a masonic encyclopedia, secondary) describes knights who bound one another "by reciprocal oaths" before
  battle, to share the spoils and defend each other.

## 4. What Ageforge does with it (design)

History gives the shape; the numbers below are the world's own, chosen for a world of about a thousand named people at
480 x 270 and measured in section 5.

**Where bonds form** (`State::circles_year`), each year, after the court's own:
- **Circles**, from Feld's foci and propinquity: the grown people of a home town, split by standing (those of a house or
  holding land, and the rest: status homophily), a hero party (comrades who share danger, as sworn brothers did), and
  a guild. Townsfolk not yet met are no one's neighbours: they are not people of the world until met.
- **Chance**, lower than the court's 30%: each circle has one draw a year, and one more for each eight members (a large
  town knows more people, but any two of them are less likely to meet); a draw happens on 10% for a town, 20% for a
  party and 5% for a guild (whose members are spread over a people's lands). A draw picks two members at random.
- **Thresholds**, the court's own: friends when the two opinions of each other sum above +60, rivals below -40. Spouses
  do not become each other's friends or rivals: they are already more.
- **Caps**: no one takes up a new bond from a circle while holding five living friends and rivals (the support clique,
  about 4.6 in Zhou et al.), and the world forms at most four plus one for each hundred living people a year. The year's
  work is the draws alone, never all pairs.

**How bonds end** (`State::bonds_end_year`):
- **Rivals reconcile** once the memories behind the rivalry have faded (neither remembers a wrong of the other, and
  neither has sworn vengeance on the other) and their opinion of each other, the rivalry itself set aside, is back
  above the -40 that made them rivals: they would not become rivals today. Rivals whose dislike stands without any
  grudge (two peoples, two faiths) stay rivals: the reasons for it are not gone. Grudges fading is not goodwill
  returning (McCullough et al.), so even then peace is a small yearly chance:
  3%, raised by 6 points for kin or spouse (valuable relationships), 3 for a shared faith (the Church's peace), 4 for a
  common foe (a person both hold as rival, as a target of vengeance, or in a grudge of -30 or worse), and 3 for a guild
  in common (a guild's warden settles its members' quarrels). The chronicle says which brought the peace, and each
  remembers the peace made (+10, fading in ten years), as a loveday ended in a feast. A pair at peace may fall out
  again, as Sichar and Chramnesind did.
- **Friendships fade** when the opinion behind them, the friendship itself set aside, sums below nought (a fall of more
  than 60 from what made it): on 20% a year they drift apart, and when it has fallen below -40, the rivals' threshold,
  they part as rivals.

**A hook keeps its strength.** `gain_hook` keeps the stronger of two holds on a person: a weak hook never replaces a
strong one, a strong one still upgrades a weak one, and the chronicle speaks only of a real change.

## 5. Measured

Twelve seeds at 480 x 270 for 300 years, each plain and under nudges 1 and 2 (36 worlds), against main (rules 29).
Bonds are counted in each world's `details.md`; medians over the 36 worlds, with the least and the most.

| Per world, over 300 years | Median | Range |
|---|---|---|
| Friends made by neighbours | 798.5 | 611-1035 |
| Rivals made by neighbours | 62.5 | 21-104 |
| Friends / rivals made by party comrades | 34 / 22.5 | 18-56 / 8-61 |
| Friends / rivals made by guild fellows | 54 / 29 | 38-75 / 16-39 |
| Friends / rivals made at court (main: 773.5 / 58.5) | 731.5 / 61 | 472-967 / 14-95 |
| Rivals at peace | 1.5 | 0-8 |
| Friends drifted apart / fallen out as rivals | 2 / 2 | 0-9 / 0-7 |

- **Where peace came from.** 73 in all: 33 by time alone, 25 in a shared faith, 13 by a guild, one by kin and one against
  a common foe. Peace is rare because most rivalries the circles make are between neighbours of two peoples and two
  faiths. On seed 1, every living rival pair without a grudge stood 40 to 82 below nought with the rivalry set aside
  (people 20 apart, faith 30 to 60). McPherson et al. rank race and ethnicity first and religion third among the
  divides, and no fading memory mends these. Such rivals stay rivals, as designed. Peace comes where a grudge made the
  rivalry.
- **Living ties.** On seed 1 at year 300 the living hold 89 friendships and 10 rivalries, against 31 and 3 on main.
  The cap of five almost never binds: at year 300 no one of about 1,100 living holds more than three ties, and at year
  250 one person held five.
- **The spread** (`ageforge stats --spread`, chance alone moves about ten measures of a hundred). Seven moved:
  - heart events (x1.49, higher in all 36 pairs), minor events and chronicle entries rose, which are the new lines;
  - four have paired intervals that cross no change: dungeon delves and towns founded down, infant deaths a little down
    (26.8 / 27.1 / 26.9% against 27.1-27.3; band 22-32) and land workers a little up (71.8 / 71.5 / 72.0% against
    70.3-71.4; band 55-90).
  
  Every other calibration band stays inside main's spread, among them rulers murdered (0.92 / 0.94 / 0.93 per 100
  years of rule), remarriage and children per mother.
- **Cost.** The snapshot is no larger (mean ratio 0.999). The year's opinion phase costs about 0.23 ms more at 480 x
  270, from 0.2% to 1.0% of a year's phases.
