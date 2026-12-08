//! Character voice, speech checks, procedural dialogue, and event-reactive talk.
//!
//! Every character carries a voice built from their traits, and the agent that plays them is told that voice so it
//! speaks in character. A character with `cruel` and `ambitious` speaks differently from one with `kind` and `content`;
//! a warrior-king differs from a scholar-priest. The voice is not a script: it is a set of registers, habits and
//! preferences that the agent weaves into its own words.
//!
//! **Speech checks.** Like Fallout: New Vegas, conversations can gate options behind skill checks. A character with
//! high diplomacy can persuade; high intrigue can deceive; high martial can intimidate; high learning can reason.
//! Checks are shown as `[Diplomacy 12]` or `[Intimidation 8]` with the character's current score, so the agent
//! knows what it can attempt. The check's difficulty scales with the target's willpower, level and relevant traits.
//!
//! **Procedural dialogue.** Every character generates unique dialogue from their trait combinations, current events,
//! relationships, and memories. A character with 4 personality traits has up to 6 two-trait combos, each producing
//! different conversational habits. Combined with their class, race, station, stress, age, and the events around
//! them, no two characters ever say exactly the same things.
//!
//! **Event-reactive talk.** Characters comment on wars, famines, deaths, monsters, and politics happening around
//! them. A brave warrior talks about the war differently from a craven merchant; a zealous priest reacts to a
//! heresy differently from a cynical rogue.
//!
//! **Decision trees.** A preset character may carry a `dialogue_tree`: a JSON object whose keys are situations
//! and whose values are arrays of possible responses, each with a `tone` and a `line`. The agent is given the
//! tree as part of its context and chooses among the branches.

use crate::people::*;
use crate::tables::*;

// ---------------------------------------------------------------- voice registers

const REGISTER: [(&str, &str); 36] = [
    ("brave", "speaks plainly and without hedging; states intentions as facts, not hopes"),
    ("craven", "hedges and qualifies; often defers to others' judgment; avoids bold claims"),
    ("ambitious", "frames everything in terms of advancement and legacy; talks about the future"),
    ("content", "speaks of the present and the near; does not dwell on what could be"),
    ("cruel", "sharp-tongued; finds the weak point in what others say; relishes discomfort"),
    ("kind", "looks for the good in what is said; offers comfort before correction"),
    ("zealous", "invokes faith and duty often; speaks with conviction bordering on certainty"),
    ("cynical", "questions motives; assumes self-interest; punctures idealism with dry observation"),
    ("greedy", "weighs everything in terms of cost, profit and advantage"),
    ("generous", "offers freely; talks about what can be shared or given"),
    ("paranoid", "watches for hidden meanings; reads threat into silence; asks 'who gains from this'"),
    ("trusting", "takes words at face value; assumes good faith; speaks openly"),
    ("wrathful", "quick to anger; raises voice; speaks in absolutes when provoked"),
    ("calm", "measured pace; long pauses; never raises voice even under pressure"),
    ("honest", "says what they think, plainly, even when it costs them"),
    ("deceitful", "says what serves them; wraps lies in truth; flatters before the knife"),
    ("diligent", "precise with detail; impatient with vagueness; respects thoroughness"),
    ("lazy", "wants the short version; avoids commitments; agrees to end the conversation"),
    ("gregarious", "talks freely; asks about others; fills silences; draws people out"),
    ("shy", "speaks only when spoken to; short answers; looks away; more eloquent in writing"),
    ("lustful", "notices beauty; speaks with warmth and physicality; flatters the attractive"),
    ("chaste", "uncomfortable with intimacy in speech; redirects to duty and propriety"),
    ("gluttonous", "uses food and drink metaphors; talks about feasts, hunts and pleasures"),
    ("temperate", "measured in all things; avoids excess even in speech"),
    ("arrogant", "speaks as if their view is obvious; dismisses objections; expects deference"),
    ("humble", "deflects praise; credits others; understates their own role"),
    ("forgiving", "lets slights pass; looks for reasons behind offence; offers second chances"),
    ("vengeful", "remembers every wrong; brings up old grievances; promises to settle scores"),
    ("patient", "willing to wait; explains things twice; never rushes a decision"),
    ("impatient", "cuts people off; wants answers now; fidgets through long explanations"),
    ("just", "weighs both sides; cites precedent and principle; uncomfortable with exceptions"),
    ("arbitrary", "decides on instinct; changes mind freely; bored by rules"),
    ("compassionate", "feels for the suffering; speaks softly of hardship; acts to relieve pain"),
    ("callous", "unmoved by suffering; speaks of casualties as numbers; practical to the bone"),
    ("stubborn", "will not yield a point once stated; repeats their position; ignores counter-arguments"),
    ("fickle", "changes position mid-sentence; agrees with the last speaker; hard to pin down"),
];

struct ClassVoice {
    name: &'static str,
    register: &'static str,
}

const CLASS_VOICES: [ClassVoice; 20] = [
    ClassVoice { name: "Warrior", register: "speaks of honour, arms and the field; direct, blunt, values action over words" },
    ClassVoice { name: "Knight", register: "formal diction; speaks of duty, oaths and the code; addresses others by rank" },
    ClassVoice { name: "Ranger", register: "laconic; speaks of the land, weather and beasts; uncomfortable indoors" },
    ClassVoice { name: "Rogue", register: "street-smart; uses slang and double meanings; watches exits" },
    ClassVoice { name: "Wizard", register: "precise vocabulary; speaks of theory and principle; corrects imprecision" },
    ClassVoice { name: "Priest", register: "speaks of the divine, the congregation and moral duty; sermon cadence" },
    ClassVoice { name: "Druid", register: "speaks of cycles, seasons and the living world; uncomfortable in cities" },
    ClassVoice { name: "Runesmith", register: "speaks of craft, material and inscription; respects the work of hands" },
    ClassVoice { name: "Shaman", register: "speaks of spirits, ancestors and the unseen; uses metaphor and parable" },
    ClassVoice { name: "Necromancer", register: "clinical about death; speaks of the boundary, preservation and entropy" },
    ClassVoice { name: "Archmage", register: "speaks with authority on all magical matters; assumes others know less" },
    ClassVoice { name: "Spellblade", register: "blends martial and arcane vocabulary; speaks of the edge between disciplines" },
    ClassVoice { name: "Saint", register: "gentle authority; speaks of healing, sacrifice and the light within" },
    ClassVoice { name: "Lich", register: "detached and ancient; speaks of centuries as others speak of days; dry humour" },
    ClassVoice { name: "Dragonslayer", register: "boastful in the old way; speaks of hunts, trophies and legendary foes" },
    ClassVoice { name: "Warlord", register: "speaks of strategy, logistics and command; expects obedience" },
    ClassVoice { name: "Shadowblade", register: "quiet; speaks only what is needed; prefers actions to declarations" },
    ClassVoice { name: "Rune-Lord", register: "speaks of mastery and the deeper inscriptions; impatient with novices" },
    ClassVoice { name: "Archdruid", register: "speaks for the wild places; words carry the weight of ages of observation" },
    ClassVoice { name: "Spirit-King", register: "speaks as if hearing voices beneath the words; pauses to listen to what others cannot hear" },
];

const RACE_VOICES: [(&str, &str); 4] = [
    ("Human", "speaks as humans do, with all their variety; shaped more by station and personality than by blood"),
    ("Elf", "long pauses; speaks of centuries; patient with time, impatient with haste; formal with strangers"),
    ("Dwarf", "blunt; speaks of stone, craft and lineage; uncomfortable above ground; dry humour in adversity"),
    ("Orc", "direct to the point of bluntness; speaks of strength, honour and the tribe; respects deeds, not words"),
];

// ---------------------------------------------------------------- trait-combo patterns
// Each entry: (trait_a, trait_b, voice flavour, 3 topic hooks that this combo talks about)
// The topic hooks let the procedural dialogue weave what this person *actually brings up* in conversation
// rather than just how they say it.

const TRAIT_COMBOS: [(&str, &str, &str, [&str; 3]); 36] = [
    ("honest", "brave", "speaks truth to power without flinching",
        ["calls out what others are afraid to say", "names the problem before naming the solution", "won't soften bad news"]),
    ("deceitful", "ambitious", "every word has a purpose beyond its surface meaning",
        ["steers conversations toward leverage", "tests loyalties with leading questions", "flatters before asking favours"]),
    ("cruel", "calm", "cruelty is cold and precise, never raised in anger",
        ["describes consequences in clinical detail", "lets silences do the threatening", "chooses the word that cuts deepest"]),
    ("kind", "brave", "champions the weak and says so openly",
        ["volunteers for the thankless task", "speaks up for the absent", "confronts bullies by name"]),
    ("calm", "paranoid", "shows nothing outwardly; composure is a mask over constant vigilance",
        ["asks who benefits from every change", "circles back to verify what was said earlier", "probes for inconsistencies"]),
    ("zealous", "lustful", "devotion and desire are tangled; speaks of love and duty as one thing",
        ["mixes sacred language with passion", "sees the beloved as divinely ordained", "conflates rejection with blasphemy"]),
    ("callous", "diligent", "thorough and unmoved; plans suffering with the care of a craftsman",
        ["tracks costs in lives as calmly as gold", "runs logistics of war like a supply chain", "optimises casualty ratios"]),
    ("callous", "deceitful", "smiles while others suffer and they never see the hand that arranged it",
        ["offers condolences while sabotaging", "reframes victims as obstacles", "keeps hands clean through intermediaries"]),
    ("cruel", "gregarious", "warmth has teeth; draws people close so the knife reaches deeper",
        ["remembers every detail someone shared and weaponises it", "jokes that land just wrong enough to sting", "builds trust to betray it"]),
    ("shy", "callous", "silence is not kindness; watches and calculates, rarely offering comfort",
        ["notices what others miss but says nothing", "withholds help as a form of judgement", "keeps score in private"]),
    ("arrogant", "zealous", "certain of superiority and believes the divine agrees; tolerates no disrespect",
        ["speaks of destiny as personal guarantee", "treats disagreement as heresy", "reacts to humiliation with holy fury"]),
    ("arrogant", "lustful", "takes what they want and believes themselves entitled to it; refusal offends",
        ["mistakes desire for destiny", "treats rejection as a challenge", "assumes attraction is mutual"]),
    ("just", "compassionate", "cannot walk past injustice; mercy and principle pull the same direction",
        ["weighs punishment against rehabilitation", "asks what drove the crime before judging", "defends the accused's right to speak"]),
    ("cruel", "patient", "waits for the perfect moment to strike; malice is deliberate, never impulsive",
        ["remembers slights for years before acting", "plans revenge as carefully as a military campaign", "savours anticipation"]),
    ("gregarious", "vengeful", "charms everyone and forgets nothing; behind the laughter, a list",
        ["tells stories that expose old enemies", "builds alliances for future settling", "laughs warmly while remembering every slight"]),
    ("gluttonous", "gregarious", "loves company and appetite in equal measure; every meeting is a feast",
        ["judges character by what they eat", "seals deals over long meals", "knows every tavern and its best dish"]),
    ("brave", "stubborn", "charges forward and refuses to retreat; arguing with them is like arguing with a wall",
        ["repeats a point louder when challenged", "sees retreat as moral failure", "doubles down on a losing position"]),
    ("ambitious", "patient", "thinks in decades; every move serves a plan no one else can see yet",
        ["plants seeds in conversations for later harvest", "asks about others' long-term plans", "positions minor favours as investments"]),
    ("greedy", "diligent", "counts every coin and remembers every debt; a ledger walks on two legs",
        ["knows the price of everything discussed", "tracks who owes whom", "evaluates friendships by their returns"]),
    ("kind", "zealous", "gentle fervour; sees the good in people as proof of the divine",
        ["offers help as a form of worship", "speaks of suffering as a test of faith", "forgives in the name of the gods"]),
    ("cruel", "ambitious", "climbs over others and calls it strength of will",
        ["sees kindness as weakness to exploit", "reframes cruelty as necessary leadership", "tests people by hurting them"]),
    ("paranoid", "ambitious", "sees threats in every rival and opportunities in every crisis",
        ["reads political motives into every greeting", "builds contingencies against allies", "trusts no alliance that isn't leverage"]),
    ("honest", "humble", "tells the truth and downplays their own part in it",
        ["attributes success to circumstance", "admits mistakes before anyone asks", "speaks well of rivals unprompted"]),
    ("cynical", "gregarious", "keeps company while trusting none of it; the life of the party who believes in nothing",
        ["tells jokes that reveal uncomfortable truths", "befriends everyone and relies on no one", "entertains to gather intelligence"]),
    ("wrathful", "honest", "anger that speaks the truth no one wants to hear",
        ["shouts what others think quietly", "loses temper at hypocrisy", "apologises badly after outbursts"]),
    ("forgiving", "compassionate", "sees the wound behind the weapon; forgives the person while hating the act",
        ["asks what pain drove a betrayal", "offers second chances others think are foolish", "mourns enemies as victims"]),
    ("vengeful", "patient", "revenge served cold; a grudge that outlasts stone",
        ["mentions old wrongs in passing years later", "waits for the target to forget before striking", "keeps meticulous records of slights"]),
    ("lazy", "gregarious", "would rather talk than work; makes friends to avoid making effort",
        ["delegates through charm", "starts conversations to postpone tasks", "knows everyone's business from long idle chats"]),
    ("ambitious", "deceitful", "tells everyone what they want to hear on the way up",
        ["flatters superiors and undermines peers", "takes credit for others' work smoothly", "adjusts their story to the audience"]),
    ("stubborn", "just", "holds to principle even when it costs everything; the immovable judge",
        ["refuses to bend law even for friends", "cites the same precedent until it sticks", "sees flexibility as corruption"]),
    ("brave", "compassionate", "runs toward the fire to pull people out; courage driven by care",
        ["speaks of risk as the price of kindness", "volunteers for danger when others are at stake", "downplays heroism as basic decency"]),
    ("arrogant", "diligent", "perfectionism worn as superiority; holds others to their own impossible standard",
        ["corrects small mistakes publicly", "takes pride in others' dependence on their work", "dismisses praise as stating the obvious"]),
    ("cynical", "patient", "waits for the other shoe to drop and is never surprised when it does",
        ["predicts failure early and accurately", "says 'I told you so' without satisfaction", "advises caution by citing past disasters"]),
    ("greedy", "deceitful", "makes every deal sound generous while tilting every term",
        ["offers friendship with conditions buried in small talk", "frames exploitation as partnership", "knows exactly what they can get away with"]),
    ("wrathful", "vengeful", "fury with a memory; a storm that returns to strike the same place",
        ["catalogues every insult in vivid detail", "makes threats they intend to keep", "sees forgiveness as surrender"]),
    ("kind", "shy", "quietly does good and hopes no one notices",
        ["leaves gifts without attribution", "helps from the edges of a gathering", "speaks up only when someone is being hurt"]),
];

// ---------------------------------------------------------------- event reactions
// Each entry: (event_category, trait, reaction_style, 4 reaction templates)
// The hash of (character_id, year, event_text) selects which template is used, so the same
// character never says the same thing about the same event.

const EVENT_REACTIONS: [(&str, &str, &str, [&str; 4]); 45] = [
    // war
    ("war", "brave", "eager", [
        "talks about the campaign with professional interest, noting which side has better ground",
        "compares this war to ones fought before and says what should be done differently",
        "speaks of the fighting as something that tests what people are made of",
        "names the commanders and judges their quality from what has been seen so far"]),
    ("war", "craven", "anxious", [
        "asks repeatedly how close the fighting is and whether the town walls will hold",
        "talks about which roads are still safe and where refugees are heading",
        "wonders aloud whether surrender might spare more lives than resistance",
        "mentions that this might be a good year to visit relatives far from the front"]),
    ("war", "cruel", "enthusiastic", [
        "speaks of enemy casualties with grim satisfaction and wants to hear the numbers",
        "suggests tactics that would break the enemy's spirit more than their army",
        "talks about what will happen to the defeated with something close to anticipation",
        "criticises the war's conduct for being too restrained"]),
    ("war", "compassionate", "pained", [
        "speaks of the displaced, the widowed and the orphaned before speaking of victory",
        "asks whether peace talks have been tried and what it would cost to end this",
        "mentions the wounded they have seen and what it has done to the town's healers",
        "wonders what the people on the other side are saying about their own dead"]),
    ("war", "ambitious", "calculating", [
        "talks about which positions will open when the dust settles",
        "considers how the war's outcome will reshape the balance of power",
        "weighs which side to visibly support and what it might be worth later",
        "speaks of the war as an opportunity that comes once in a generation"]),
    ("war", "just", "principled", [
        "asks what cause the war serves and whether the casus belli was legitimate",
        "speaks of prisoners' rights and the laws of war as things that matter even now",
        "judges both sides by the conduct of their soldiers, not just their banners",
        "calls for a just peace rather than a victorious one"]),
    // famine
    ("economy", "compassionate", "distressed", [
        "talks about the children going hungry and what the town's stores look like",
        "asks why the granary was not better supplied and who is responsible",
        "speaks of sharing what little remains and organising the distribution",
        "mentions families they know personally who are suffering"]),
    ("economy", "greedy", "calculating", [
        "talks about grain prices and which merchants are hoarding",
        "considers whether the shortage will drive up the value of stored food",
        "speaks of trade routes that might bring supply and what the markup will be",
        "mentions their own stores and how long they can hold out"]),
    ("economy", "generous", "giving", [
        "talks about donating to the town and urges others to do the same",
        "organises relief and speaks of it as basic duty, not charity",
        "mentions how much they have given and asks what others can spare",
        "speaks of past famines and what saved the people then"]),
    ("economy", "cynical", "bitter", [
        "points out that the rulers' tables are still full while the commons starve",
        "says this was predicted and ignored, and names who ignored it",
        "doubts that aid will reach the ones who need it and says why",
        "tells a story about the last famine and how the powerful profited from it"]),
    // death of important person
    ("lives", "kind", "mourning", [
        "speaks well of the dead and recalls a time they showed their better nature",
        "offers comfort to those who grieve and asks what they need",
        "says that the dead would want the living to carry on and find purpose",
        "organises something to honour the memory and invites others to join"]),
    ("lives", "callous", "pragmatic", [
        "asks what changes now that the dead are gone and who fills the gap",
        "assesses the political consequences before offering any condolence",
        "mentions the dead's failures alongside their achievements, since it is relevant now",
        "moves the conversation quickly to what needs to be done next"]),
    ("lives", "vengeful", "sharp", [
        "remembers what the dead did to them and says death does not settle the account",
        "says that justice was not served in life and cannot be served in death",
        "speaks of the dead's enemies and whether they had a hand in this",
        "warns that whoever fills the gap will inherit the grudges too"]),
    ("lives", "honest", "blunt", [
        "says plainly whether the dead deserved the grief people are showing",
        "refuses to embellish the dead's record and says why honesty matters more now",
        "points out what everyone is thinking but no one will say about the succession",
        "speaks of the dead as they were, not as people want to remember them"]),
    // monsters / beasts
    ("war", "brave", "determined", [
        "talks about hunting the beast and what it would take to bring it down",
        "names the beast's strengths and weaknesses from what has been reported",
        "says someone needs to deal with this and they are willing to go",
        "compares the beast to others slain before and rates its danger"]),
    ("war", "craven", "terrified", [
        "describes the beast's size and ferocity with widening eyes and urges caution",
        "asks why the heroes' guild has not dealt with it and whether the town is protected",
        "suggests that the beast might move on if left alone",
        "mentions that a town further away has stronger walls"]),
    // culture / faith
    ("culture", "zealous", "fervent", [
        "sees the event as a sign from the divine and interprets its meaning",
        "calls for prayer, fasting or celebration depending on what has happened",
        "speaks of the faith's role in holding the community together through this",
        "judges the event through scripture and says what the texts demand"]),
    ("culture", "cynical", "dismissive", [
        "doubts the significance that others are reading into this and says why",
        "points out who benefits from the narrative being told about this event",
        "tells a similar story from the past and how differently it turned out",
        "asks whose power this serves and whether that is a coincidence"]),
    ("culture", "gregarious", "social", [
        "has heard three different versions of the story and shares the most interesting",
        "knows who was there and what they said, because someone always tells them everything",
        "suggests gathering at the tavern to discuss it properly over drinks",
        "has already spoken to the key people and reports what the mood is"]),
    ("culture", "shy", "private", [
        "has a thoughtful observation but needs to be asked before sharing it",
        "wrote something about it in their journal and might show it to the right person",
        "listens to everyone else's reaction before forming an opinion",
        "noticed a detail no one else caught because they were watching quietly"]),
    // magic
    ("magic", "zealous", "awestruck", [
        "calls the magical event a miracle or an abomination, depending on its nature",
        "asks whether the working was sanctioned by the faith or practiced in defiance of it",
        "speaks of the caster's power with either reverence or holy dread",
        "warns of the consequences of wielding forces that belong to the gods"]),
    ("magic", "cynical", "skeptical", [
        "asks what the caster wanted and whether the magic served a hidden purpose",
        "points out that magic solves one problem and creates three more",
        "mentions the last time someone wielded this kind of power and what it cost",
        "wonders whether the display was genuine power or carefully staged theatre"]),
    ("magic", "ambitious", "covetous", [
        "asks how the magic was done and whether it could be learned or bought",
        "considers what having that power would mean for their own position",
        "speaks of the caster with competitive respect and plots to surpass them",
        "frames the magical event as proof that greater power is achievable"]),
    ("magic", "compassionate", "concerned", [
        "asks who was affected and whether anyone was hurt by the working",
        "speaks of the responsibility that comes with such power",
        "wonders whether the magic could be used to heal or protect instead",
        "mentions the fear that magical events cause in ordinary people"]),
    // politics / succession
    ("realm", "ambitious", "scheming", [
        "immediately considers how the political shift opens paths for their own advancement",
        "talks about which alliances are now strong and which are now weak",
        "names the new power holders and assesses what they want",
        "suggests positioning before the dust settles"]),
    ("realm", "just", "evaluating", [
        "asks whether the succession was lawful and what precedent it sets",
        "speaks of the people's right to good governance regardless of who sits the throne",
        "weighs the new ruler's record and says what standard they should be held to",
        "warns that an unlawful succession invites the next one"]),
    ("realm", "paranoid", "suspicious", [
        "asks who really arranged this and what the public story is hiding",
        "mentions that the timing is too convenient to be coincidence",
        "warns of a broader plot and names who might be behind it",
        "suggests checking whether the new arrangement serves someone in the shadows"]),
    ("realm", "trusting", "hopeful", [
        "takes the change at face value and speaks of fresh starts",
        "says that the new ruler deserves a chance to prove themselves",
        "trusts that the transition will go smoothly and says why",
        "mentions the good that could come from new leadership"]),
    // crime and justice
    ("realm", "just", "judging", [
        "speaks of the punishment fitting the crime and nothing more",
        "asks whether evidence was weighed fairly or whether power decided the outcome",
        "cites the law and says what it demands, even when that is uncomfortable",
        "warns that unjust punishment makes the next crime more likely"]),
    ("realm", "cruel", "satisfied", [
        "says the punishment was deserved and perhaps not harsh enough",
        "speaks of making an example and what it will prevent",
        "describes what should happen to the guilty in graphic detail",
        "sees soft justice as an invitation to repeat the offence"]),
    ("realm", "compassionate", "troubled", [
        "asks about the criminal's circumstances and what drove them to it",
        "speaks of the families affected on both sides",
        "wonders whether mercy might serve better than punishment in this case",
        "mentions that the conditions that bred the crime are still in place"]),
    ("realm", "deceitful", "calculating", [
        "considers how the crime or its punishment can be turned to advantage",
        "speaks of justice publicly while thinking of leverage privately",
        "notices who benefits from the guilty verdict and says nothing",
        "offers sympathy to whichever side is more useful to befriend"]),
    // discovery / exploration
    ("culture", "ambitious", "excited", [
        "asks what the discovery is worth and who controls access to it",
        "speaks of claiming it before rivals and what it would mean for their position",
        "frames the find as the start of something larger and positions to lead it",
        "names the possibilities and assigns values to each one"]),
    ("culture", "diligent", "methodical", [
        "asks for details and says that the find needs to be properly catalogued",
        "wants to know the exact circumstances and what has been verified",
        "speaks of the work needed to understand the discovery fully",
        "warns against drawing conclusions before the evidence is complete"]),
    ("culture", "lazy", "unimpressed", [
        "says they have heard of things like this before and nothing came of them",
        "asks whether this means more work for everyone and hopes not",
        "suggests letting someone else deal with it and reporting back",
        "yawns and changes the subject to something that requires less effort"]),
    // general / seasonal
    ("lives", "gregarious", "chatty", [
        "has news from three different towns and shares it in rapid succession",
        "knows who married whom, who fought whom, and who left for where",
        "turns any event into a story and tells it better than it happened",
        "asks what everyone thinks and genuinely wants to hear all of it"]),
    ("lives", "shy", "observant", [
        "mentions something they noticed that no one else seems to have seen",
        "says little but their expression gives away strong opinions",
        "writes their thoughts in a journal and might share if pressed",
        "listens carefully and remembers details others forget"]),
    ("lives", "patient", "philosophical", [
        "sets the event in a longer view and says what it means for the years ahead",
        "reminds that this too will pass and something else will take its place",
        "draws on past experience to put the present in proportion",
        "says there is no need to rush to judgement and explains why"]),
    ("lives", "impatient", "reactive", [
        "demands to know what is being done about it and why it is not done yet",
        "says that talking is wasting time and action is needed now",
        "cuts through the discussion to ask what specifically changes today",
        "shows visible frustration at the pace of events and says so"]),
    ("lives", "arrogant", "superior", [
        "predicted this and says so, citing what they said before",
        "explains what should have been done as if the answer were obvious",
        "dismisses others' reactions as naive or uninformed",
        "speaks as if they alone grasp the significance"]),
    ("lives", "humble", "measured", [
        "says they are not sure they understand all of it and asks good questions",
        "credits others with insights and builds on what they said",
        "mentions their own small role and asks what more they could do",
        "says that everyone here has something to offer and means it"]),
    // natural disaster / plague
    ("lives", "brave", "resolute", [
        "speaks of rebuilding and what needs to happen first",
        "volunteers to lead the response and says what they need from others",
        "frames the disaster as something that reveals who can be counted on",
        "tells people not to give in to despair and says why they should not"]),
    ("lives", "paranoid", "searching", [
        "asks whether this was really natural or whether someone caused it",
        "warns that the disaster creates opportunities for the unscrupulous",
        "mentions that the response effort can be infiltrated and names how",
        "checks who was away when it happened and considers why"]),
    ("lives", "zealous", "prophetic", [
        "calls the disaster a divine judgement and names what provoked it",
        "organises prayer and fasting as the first response before practical measures",
        "speaks of the survivors as chosen and the dead as called home",
        "warns that unless the people change their ways, worse will follow"]),
    ("lives", "generous", "selfless", [
        "gives away what they have and asks others to match it",
        "speaks of the community's strength and how sharing will see them through",
        "organises relief without being asked and assigns tasks to volunteers",
        "says that times like these show what people are really made of"]),
];

// ---------------------------------------------------------------- speech check system

pub struct SpeechCheck {
    pub name: &'static str,
    pub skill_name: &'static str,
    pub your_score: f64,
    pub difficulty: f64,
    pub description: &'static str,
}

pub fn speech_checks_for(ch: &Character, target: &Character, year: i64) -> Vec<SpeechCheck> {
    let dip = ch.attr(0, year);
    let mar = ch.attr(1, year);
    let intr = ch.attr(3, year);
    let lrn = ch.attr(4, year);
    let speech = if ch.skills.len() > 14 { ch.skills[14] } else { 0.0 };

    let t_wil = target.attributes[2];
    let t_level = target.level as f64;
    let base_resist = t_wil * 0.5 + t_level * 0.3;

    let paranoid_bonus = if target.has_trait("paranoid") { 3.0 } else { 0.0 };
    let trusting_penalty = if target.has_trait("trusting") { -3.0 } else { 0.0 };
    let stubborn_bonus = if target.has_trait("stubborn") { 4.0 } else { 0.0 };
    let craven_penalty = if target.has_trait("craven") { -4.0 } else { 0.0 };
    let arrogant_bonus = if target.has_trait("arrogant") { 2.0 } else { 0.0 };
    let humble_penalty = if target.has_trait("humble") { -2.0 } else { 0.0 };
    let cynical_bonus = if target.has_trait("cynical") { 3.0 } else { 0.0 };

    let mut checks = vec![];

    // [Diplomacy] — persuade through eloquence and reason
    let persuade_score = dip + speech * 0.3;
    let persuade_diff = base_resist + stubborn_bonus + arrogant_bonus + humble_penalty;
    checks.push(SpeechCheck {
        name: "Diplomacy", skill_name: "dip",
        your_score: persuade_score, difficulty: persuade_diff,
        description: if persuade_score >= persuade_diff { "you could persuade them" } else { "they would not be swayed by words alone" },
    });

    // [Intimidation] — cow them with martial prowess and force of personality
    let intim_score = mar + ch.attributes[0] * 0.3 + ch.renown * 0.002;
    let intim_diff = base_resist + craven_penalty + if target.has_trait("brave") { 5.0 } else { 0.0 };
    checks.push(SpeechCheck {
        name: "Intimidation", skill_name: "mar",
        your_score: intim_score, difficulty: intim_diff,
        description: if intim_score >= intim_diff { "you could cow them into submission" } else { "they would not be frightened of you" },
    });

    // [Deception] — lie convincingly
    let deceit_score = intr + speech * 0.2 + if ch.has_trait("deceitful") { 4.0 } else { 0.0 };
    let deceit_diff = base_resist + paranoid_bonus + trusting_penalty + cynical_bonus;
    checks.push(SpeechCheck {
        name: "Deception", skill_name: "intr",
        your_score: deceit_score, difficulty: deceit_diff,
        description: if deceit_score >= deceit_diff { "you could deceive them" } else { "they would see through your lies" },
    });

    // [Reasoning] — convince with logic and knowledge
    let reason_score = lrn + ch.attributes[1] * 0.3;
    let reason_diff = base_resist + if target.has_trait("arbitrary") { -3.0 } else { 0.0 }
        + if target.has_trait("diligent") { 2.0 } else { 0.0 };
    checks.push(SpeechCheck {
        name: "Reasoning", skill_name: "lrn",
        your_score: reason_score, difficulty: reason_diff,
        description: if reason_score >= reason_diff { "you could convince them with logic" } else { "reason alone would not reach them" },
    });

    // [Inspiration] — move them with passion and charisma
    let inspire_score = dip * 0.5 + ch.renown * 0.003 + if ch.has_trait("gregarious") { 3.0 } else { 0.0 }
        + if ch.has_trait("zealous") { 3.0 } else { 0.0 };
    let inspire_diff = base_resist + cynical_bonus + if target.has_trait("content") { 3.0 } else { 0.0 };
    checks.push(SpeechCheck {
        name: "Inspiration", skill_name: "dip",
        your_score: inspire_score, difficulty: inspire_diff,
        description: if inspire_score >= inspire_diff { "you could inspire them to action" } else { "they would not be moved by passion" },
    });

    // [Espionage] — extract secrets through social engineering
    let espionage_score = intr + if ch.has_trait("gregarious") { 2.0 } else { 0.0 }
        + if ch.has_trait("patient") { 2.0 } else { 0.0 };
    let espionage_diff = base_resist + paranoid_bonus + trusting_penalty
        + if target.has_trait("shy") { -2.0 } else { 0.0 };
    checks.push(SpeechCheck {
        name: "Espionage", skill_name: "intr",
        your_score: espionage_score, difficulty: espionage_diff,
        description: if espionage_score >= espionage_diff { "you could draw secrets from them" } else { "they would give nothing away" },
    });

    checks
}

pub fn speech_checks_prose(checks: &[SpeechCheck]) -> String {
    let mut lines = vec!["Speech checks available in this conversation:".to_string()];
    for c in checks {
        let pass = c.your_score >= c.difficulty;
        let margin = (c.your_score - c.difficulty).abs();
        let confidence = if margin > 5.0 { "easily" } else if margin > 2.0 { "likely" } else { "barely" };
        lines.push(format!("  [{}  {:.0} vs {:.0}] — {} ({}{})",
            c.name, c.your_score, c.difficulty,
            c.description,
            if pass { confidence } else { "would fail" },
            if !pass && margin < 3.0 { ", close" } else { "" },
        ));
    }
    lines.join("\n")
}

// ---------------------------------------------------------------- procedural dialogue generation

fn trait_hash(ch_id: usize, year: i64, seed: u64) -> usize {
    let mut h = ch_id as u64 ^ (year as u64).wrapping_mul(2654435761) ^ seed;
    h = h.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    h as usize
}

pub fn procedural_topics(ch: &Character, ch_id: usize, year: i64) -> Vec<String> {
    let personality: Vec<&str> = ch.personality.iter().filter_map(|&p| PERSONALITY.get(p).copied()).collect();
    let mut topics = vec![];
    for i in 0..personality.len() {
        for j in (i + 1)..personality.len() {
            let (a, b) = (personality[i], personality[j]);
            if let Some(combo) = TRAIT_COMBOS.iter().find(|c| (c.0 == a && c.1 == b) || (c.0 == b && c.1 == a)) {
                let pick = trait_hash(ch_id, year, i as u64 * 7 + j as u64) % 3;
                topics.push(combo.3[pick].to_string());
            }
        }
    }
    topics
}

pub fn event_reaction(ch: &Character, ch_id: usize, year: i64, event_cat: &str, event_text: &str) -> Option<String> {
    let personality: Vec<&str> = ch.personality.iter().filter_map(|&p| PERSONALITY.get(p).copied()).collect();
    let text_hash = event_text.bytes().fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64));

    for tr in &personality {
        if let Some(er) = EVENT_REACTIONS.iter().find(|e| e.0 == event_cat && e.1 == *tr) {
            let pick = trait_hash(ch_id, year, text_hash) % 4;
            return Some(format!("{} ({}): {}", er.2, tr, er.3[pick]));
        }
    }
    None
}

pub fn gossip_context(ch: &Character, ch_id: usize, year: i64, news: &[(&str, &str)]) -> String {
    let mut lines = vec![];
    let topics = procedural_topics(ch, ch_id, year);
    if !topics.is_empty() {
        lines.push("What you tend to bring up in conversation this year:".into());
        for t in &topics { lines.push(format!("  - {t}")); }
    }
    if !news.is_empty() {
        lines.push(String::new());
        lines.push("Your reactions to recent events (what you say when these come up):".into());
        for (cat, text) in news {
            if let Some(reaction) = event_reaction(ch, ch_id, year, cat, text) {
                let short = if text.len() > 80 { &text[..80] } else { text };
                lines.push(format!("  On \"{short}\": {reaction}"));
            }
        }
    }
    lines.join("\n")
}

// ---------------------------------------------------------------- voice_for

pub fn voice_for(ch: &Character, year: i64) -> String {
    let mut lines: Vec<String> = vec![];

    let personality: Vec<&str> = ch.personality.iter().filter_map(|&p| PERSONALITY.get(p).copied()).collect();
    if !personality.is_empty() {
        let registers: Vec<&str> = personality.iter()
            .filter_map(|p| REGISTER.iter().find(|r| r.0 == *p).map(|r| r.1))
            .collect();
        if !registers.is_empty() {
            lines.push(format!("Your character ({}):", personality.join(", ")));
            for r in registers { lines.push(format!("  - {r}")); }
        }
    }

    let top_class = ch.classes.iter().max_by_key(|c| c.1).map(|c| CLASSES[c.0].name);
    if let Some(cls) = top_class {
        if let Some(cv) = CLASS_VOICES.iter().find(|v| v.name == cls) {
            lines.push(format!("As a {}: {}", cls, cv.register));
        }
    }

    let people_name = PEOPLES[ch.people.min(PEOPLES.len() - 1)];
    if let Some(rv) = RACE_VOICES.iter().find(|r| r.0 == people_name) {
        lines.push(format!("As {}: {}", rv.0, rv.1));
    }

    let level = ch.level;
    let renown = ch.renown;
    let age = ch.age(year);
    if level >= 30 {
        lines.push("You are among the greatest of your age; your words carry the weight of that standing.".into());
    }
    if renown > 1500.0 {
        lines.push("You are a legend; people hang on your words, and your speech carries the gravity of that fame.".into());
    }
    if age > 60 {
        lines.push("Age has given you a long view; you speak of decades with the ease of seasons.".into());
    }

    for combo in &TRAIT_COMBOS {
        if ch.has_trait(combo.0) && ch.has_trait(combo.1) {
            lines.push(format!("You {}.", combo.2));
        }
    }

    if ch.stress > 60.0 {
        lines.push("You are under great strain; it shows in clipped sentences and restless energy.".into());
    }

    lines.join("\n")
}

// ---------------------------------------------------------------- conversation context

pub fn conversation_context(ch_a: &Character, ch_b: &Character, _year: i64, relation: f64) -> String {
    let warmth = if relation > 30.0 { "warm" } else if relation > 0.0 { "cordial" } else if relation > -30.0 { "cool" } else { "hostile" };
    let power = if ch_a.level as f64 > ch_b.level as f64 * 1.5 { "you are far their superior in power"
    } else if ch_a.level > ch_b.level { "you outrank them in power"
    } else if ch_b.level as f64 > ch_a.level as f64 * 1.5 { "they far outrank you in power"
    } else if ch_b.level > ch_a.level { "they outrank you in power"
    } else { "you are roughly equals in power" };

    let shared_traits: Vec<&str> = ch_a.personality.iter().filter_map(|&p| {
        if ch_b.personality.contains(&p) { PERSONALITY.get(p).copied() } else { None }
    }).collect();
    let opposed_traits: Vec<(&str, &str)> = ch_a.personality.iter().filter_map(|&p| {
        let opp = p ^ 1;
        if ch_b.personality.contains(&opp) {
            Some((PERSONALITY.get(p).copied().unwrap_or(""), PERSONALITY.get(opp).copied().unwrap_or("")))
        } else { None }
    }).collect();

    let mut result = format!("You are speaking with {}. The feeling between you is {warmth}; {power}.", ch_b.name);
    if !shared_traits.is_empty() {
        result.push_str(&format!(" You share common ground: you are both {}.", shared_traits.join(" and ")));
    }
    if !opposed_traits.is_empty() {
        let pairs: Vec<String> = opposed_traits.iter().map(|(a, b)| format!("your {} against their {}", a, b)).collect();
        result.push_str(&format!(" You are at odds: {}.", pairs.join("; ")));
    }
    result
}

// ---------------------------------------------------------------- special dialogue context

pub fn special_dialogue_context(tree: &serde_json::Value) -> String {
    let mut lines = vec!["You have specific ways of handling these situations:".to_string()];
    if let Some(obj) = tree.as_object() {
        for (situation, responses) in obj {
            let label = situation.replace('_', " ");
            lines.push(format!("\nWhen {}:", label));
            if let Some(arr) = responses.as_array() {
                for resp in arr {
                    let when = resp.get("when").and_then(|w| w.as_str()).unwrap_or("always");
                    let tone = resp.get("tone").and_then(|t| t.as_str()).unwrap_or("neutral");
                    let line = resp.get("line").and_then(|l| l.as_str()).unwrap_or("");
                    if !line.is_empty() {
                        lines.push(format!("  - ({tone}, {when}) \"{line}\""));
                    }
                }
            }
        }
    }
    lines.join("\n")
}
