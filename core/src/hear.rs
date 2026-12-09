//! Hearing: what a played person says in their own words, read the way the one they speak to would read it.
//!
//! **What is caught.** The words are read for what any listener would catch at once: courtesy or rudeness; thanks,
//! apologies, insults, threats, praise, flirting and sympathy; a question; yes or no; the speaker's own name, where
//! they say they come from, and a deed they claim. Every name in the words is looked up among what the world holds (a
//! person living or lately dead, a town, a realm, a beast, a ruin, a thing of renown, a faith, a book, a spell), and a
//! name that is nothing the listener could know is kept as unknown. The topics the words point at are scored from
//! their vocabulary.
//!
//! **How.** By rule, not by guess: word lists and the world's own names, matched on word boundaries, a name only where
//! it is written with a capital (so "I fear the dark" names no spell called Fear). Nothing here draws on the world's
//! dice or changes it; the same words to the same person in the same world are heard the same on every replay.

use crate::people::NONE;
use crate::state::State;

/// A thing of the world named in words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ent { Person(usize), Dead(usize), Town(usize), Realm(usize), Beast(usize), Ruin(usize), Thing(usize), Faith(usize), Work(usize), Spell(usize) }

/// What was heard in a played person's words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    /// What the words do (`ACTS`), in the order of `ACTS`.
    pub acts: Vec<&'static str>,
    /// The topics their vocabulary points at, strongest first, and how strongly the first (a word of it counts one,
    /// a word of its name half again).
    pub topics: Vec<&'static str>,
    pub topic_weight: f64,
    /// The things of the world named, in the order named, with the words that named them.
    pub named: Vec<(Ent, String)>,
    /// A name written with a capital that is nothing the listener knows (the first such).
    pub unknown: Option<String>,
    /// The name the speaker gave as their own.
    pub given: Option<String>,
    /// Where they said they come from: the town or realm, if it is one, and the words.
    pub from: Option<(Option<Ent>, String)>,
    /// A deed they claimed: what it was done to (as said), and whether it is true, false or not known to the listener.
    pub claim: Option<(String, &'static str)>,
    /// How they spoke: 1 courteous, 0 plain, -1 rude.
    pub tone: i8,
    /// How the words lean on a matter: 1 well of it, -1 ill, 0 neither (for an opinion asked).
    pub lean: i8,
    /// A plain answer: Some(true) yes, Some(false) no, None neither.
    pub yes: Option<bool>,
    /// Whether they asked something.
    pub question: bool,
    /// The words only ask the other to go on ("go on", "tell me more", "and then?"), or give the other's own last
    /// words back as a question: a continuer, which hands the turn back on what is being spoken of.
    pub more: bool,
    /// A question about someone or something not named ("where is it?", "who is he?"): about what the talk is of.
    pub refers: bool,
    /// They say they are a stranger here, or newly come.
    pub stranger: bool,
    /// What they assert of the world, of a thing named: "dead", "alive", "war", "peace", "ruler".
    pub claims: Vec<(Ent, &'static str)>,
    /// What an argument in the words leans on: kin, faith, coin, honour, safety, home, realm, ruler, grievance, duty.
    pub appeals: Vec<&'static str>,
    /// Said in irony (a reading's word: rules do not catch it).
    pub irony: bool,
    /// How the words stand to the other's last line (a reading's word): accepts, disputes, doubts, mocks, echoes,
    /// evades.
    pub stance: Option<&'static str>,
    /// What the words say, in one plain sentence (a reading's word), for whoever voices the reply.
    pub gist: Option<String>,
}

/// What words can do, each caught by its phrases.
pub const ACTS: [&str; 16] = ["greet", "farewell", "thanks", "apology", "insult", "threat", "praise", "flirt", "condolence", "promise", "offer",
                              "whoami", "howfare", "name", "origin", "boast"];

/// Words that only ask the other to go on: a continuer hands the turn back on what is being said, and is not a matter
/// of its own.
const CONTINUERS: &[&str] = &["go on", "go ahead", "carry on", "keep on", "continue", "do continue", "do go on", "say on", "speak on", "say more",
    "tell me more", "tell me", "tell me of it", "tell me about it", "tell me everything", "tell me all", "i would hear more", "i'd hear more",
    "i would know more", "i'd know more", "more", "and then", "what then", "and then what", "what else", "what more", "anything else",
    "how so", "why so", "why", "how", "how come", "is that so", "is it so", "really", "truly", "and", "and so", "so", "what of it",
    "what about it", "what do you mean", "how do you mean", "meaning", "such as", "for instance", "for example", "explain", "explain yourself",
    "i'm listening", "i am listening", "i hear you", "mm", "hm", "hmm", "go on then", "and what then", "then what", "what happened",
    "what happened then", "what happened next", "and after", "after that", "what next", "say it", "out with it", "spit it out"];
/// Words said around a continuer that do not change what it asks ("go on, then, friend, please").
const FILLER: &[&str] = &["please", "pray", "then", "friend", "now", "well", "oh", "ah", "do", "good", "sir", "madam", "mistress", "master",
    "lady", "lord", "my", "if", "you", "would", "will", "yes", "aye", "go", "on", "so", "and", "more", "of", "that", "this", "it", "me", "about"];
/// Words that point at someone or something already in the talk.
const PRONOUNS: &[&str] = &["he", "him", "his", "she", "her", "hers", "it", "its", "they", "them", "their", "the beast", "the thing", "the place",
    "the man", "the woman", "this one", "that one", "that man", "that woman", "this fellow", "that fellow"];
/// Saying one is a stranger here, or newly come.
const STRANGER: &[&str] = &["new in town", "new here", "new to this town", "new to these parts", "new to the town", "a stranger here",
    "a stranger in", "stranger to these parts", "stranger in these parts", "just arrived", "only just arrived", "newly come", "new come",
    "first time in", "first time here", "never been here", "never been to", "not from here", "not from these parts", "not from around here",
    "passing through", "only passing", "just passing", "far from home", "a long way from home", "i arrived today", "i came in today",
    "i came in this morning", "arrived this morning", "arrived last night"];
/// What an argument leans on, by its words.
const APPEALS: &[(&str, &[&str])] = &[
    ("kin", &["your children", "your family", "your kin", "your wife", "your husband", "your son", "your daughter", "your mother", "your father",
              "your little ones", "your brother", "your sister", "your people", "your blood"]),
    ("faith", &["the gods", "for the faith", "the temple", "your god", "your gods", "pray", "blessing", "blessed", "heaven", "holy"]),
    ("coin", &["gold", "coin", "silver", "pay you", "reward", "profit", "worth your while", "pay well", "paid"]),
    ("honour", &["honour", "honor", "your name", "shame", "glory", "renown", "your good name", "remembered"]),
    ("safety", &["safe", "danger", "harm", "protect", "die", "death", "kill you", "save your", "before it is too late", "before it's too late"]),
    ("home", &["your town", "this town", "your home", "your neighbours", "your neighbors", "your street", "your village", "your hearth"]),
    ("realm", &["the realm", "the kingdom", "the crown", "our realm", "your realm", "the land"]),
    ("ruler", &["the king", "the queen", "your lord", "your lady", "the ruler", "your liege", "the throne"]),
    ("grievance", &["revenge", "vengeance", "avenge", "wronged you", "pay them back", "what they did to you", "justice"]),
    ("duty", &["duty", "oath", "sworn", "you promised", "your word", "it is right", "it's right", "owe it"]),
];
/// What is asserted of a thing named, by the words after its name ("Harl is dead") or before it ("war with Orn").
const DEAD_AFTER: &[&str] = &["is dead", "was killed", "has died", "died", "is slain", "was slain", "has fallen", "fell", "is no more",
    "was murdered", "lies dead", "has been killed", "has been slain", "is killed", "is gone to the grave", "was hanged", "was beheaded"];
const ALIVE_AFTER: &[&str] = &["is alive", "lives", "still lives", "is living", "yet lives", "lives still", "is still alive", "is well"];
const RULER_AFTER: &[&str] = &["is king", "is queen", "is the king", "is the queen", "rules", "rules now", "is the ruler", "sits the throne",
    "sits on the throne", "wears the crown", "has the crown", "is on the throne"];
const WAR_BEFORE: &[&str] = &["war with", "at war with", "war against", "fighting", "marching on", "invaded by"];
const WAR_AFTER: &[&str] = &["is at war", "has declared war", "marches on", "makes war", "has gone to war", "is fighting", "has invaded"];
const PEACE_BEFORE: &[&str] = &["peace with", "truce with", "at peace with", "a peace with", "a truce with"];
const PEACE_AFTER: &[&str] = &["is at peace", "has made peace", "sued for peace", "made peace", "has sued for peace", "signed a truce"];

const GREET: &[&str] = &["hello", "hail", "greetings", "good morrow", "good day", "good evening", "good morning", "well met", "hi", "hey", "salutations",
                         "good den", "gods be with you"];
const FAREWELL: &[&str] = &["farewell", "goodbye", "good bye", "fare well", "fare you well", "i must go", "i must be going", "i'll take my leave",
                            "i take my leave", "i will take my leave", "until next time", "until we meet again", "gods keep you", "be well", "bye",
                            "i'll be going", "i will be going", "i should go", "i'll leave you", "i will leave you", "take care"];
const THANKS: &[&str] = &["thank", "thanks", "thankful", "grateful", "my thanks", "much obliged", "obliged to you", "i owe you"];
const APOLOGY: &[&str] = &["sorry", "apologise", "apologize", "apologies", "forgive me", "pardon me", "i was wrong", "i regret", "my fault",
                           "i beg your pardon"];
/// Words that insult, when they are said of the one spoken to ("you fool", "you are a coward", "Fool!"), not of
/// someone or something else ("only a fool would", "a rat in the granary").
const INSULT: &[&str] = &["fool", "fools", "idiot", "coward", "wretch", "scum", "cur", "worm", "pig", "filth", "liar", "half-wit", "halfwit", "dolt",
                          "oaf", "simpleton", "vermin", "swine", "knave", "churl", "stupid", "worthless", "pathetic", "imbecile", "buffoon", "dullard",
                          "lout", "toad", "maggot", "rat", "dog", "useless", "ugly", "hag", "brute", "witless", "craven", "fraud", "thief", "traitor"];
const THREAT: &[&str] = &["or i'll", "or i will", "or else", "i'll kill", "i will kill", "i'll burn", "i will burn", "you'll regret", "you will regret",
                          "i'll gut", "i'll end you", "i will end you", "last warning", "you'll hang", "you will hang", "break your neck", "break your legs",
                          "cut your throat", "slit your throat", "i'll have your head", "i will have your head", "you'll die", "you will die",
                          "i'll see you dead", "i will see you dead", "or you die", "before i lose my temper", "i'll make you regret",
                          "i will make you regret", "i'll make you pay", "i will make you pay"];
/// Praise, said of the one spoken to ("you are wise", "how brave of you") or of their work and words.
const PRAISE_OF: &[&str] = &["wise", "kind", "brave", "skilled", "clever", "generous", "honourable", "honorable", "noble", "splendid", "remarkable",
                             "gracious", "learned", "strong", "good", "great", "fine", "skilful", "skillful", "admirable", "worthy", "just"];
const PRAISE: &[&str] = &["well said", "good work", "fine work", "well done", "i admire", "admire you", "you have my respect", "great respect",
                          "impressive", "a fine smith", "a fine house", "a fine town", "you have a good eye", "a good heart"];
const FLIRT: &[&str] = &["you are beautiful", "you're beautiful", "you are lovely", "you're lovely", "you are pretty", "you're pretty", "you are handsome",
                         "you're handsome", "you are comely", "you're comely", "lovely eyes", "beautiful eyes", "fair face", "your smile", "kiss me",
                         "a kiss", "dine with me", "walk with me", "darling", "sweetheart", "my love", "share a drink with me", "take you to bed",
                         "court you", "may i court", "fond of you", "taken with you", "you are fair", "you're fair"];
const CONDOLENCE: &[&str] = &["sorry for your loss", "my condolences", "condolences", "sorry about your", "sorry for your", "may they rest",
                              "rest in peace", "sorry to hear", "my sympathies", "grieve with you", "your loss", "for your grief", "gods rest",
                              "at peace now"];
const PROMISE: &[&str] = &["i promise", "i swear", "on my honour", "on my honor", "you have my word", "i give you my word", "i vow", "i pledge",
                           "my oath", "i'll see it done", "i will see it done"];
const OFFER: &[&str] = &["can i help", "may i help", "how can i help", "i can help", "i'll help", "i will help", "let me help", "do you need",
                         "need anything", "need help", "any work", "any task", "anything i can do", "how may i serve", "at your service",
                         "need a hand", "what troubles you", "what is troubling you", "what's troubling you", "is something wrong",
                         "something on your mind", "what ails you", "lend a hand", "could use help", "need of help"];
const WHOAMI: &[&str] = &["who are you", "your name", "what are you called", "what do they call you", "who might you be", "who be you",
                          "what do you do", "what is your trade", "what's your trade", "what work do you do", "who are ye"];
const HOWFARE: &[&str] = &["how are you", "how fare you", "how do you fare", "how goes it", "how is life", "how's life", "are you well",
                           "how have you been", "how fares", "you look tired", "you look troubled", "you seem troubled", "how do you do",
                           "how do things stand with you", "how are things", "how is it with you", "how fares it", "how are you keeping",
                           "how goes your", "how is your day", "how goes the day", "how stand you", "all well with you", "are you keeping well"];
const COURTEOUS: &[&str] = &["please", "pray", "kindly", "if you would", "if you please", "good sir", "good lady", "good master", "good mistress",
                             "my lord", "my lady", "your grace", "your majesty", "your highness", "with respect", "with your leave", "forgive my",
                             "may i", "might i", "would you be so", "by your leave", "honoured", "honored"];
const RUDE: &[&str] = &["shut up", "hurry up", "tell me now", "answer me", "out with it", "don't waste my time", "do not waste my time",
                        "i don't care", "i do not care", "whatever", "stop babbling", "get to the point", "speak up", "spit it out",
                        "be quick", "move aside", "out of my way", "listen here", "now!"];
/// An answer that opens with one of these is a yes, or a no: the longest that fits ("I will not" is a no, though it
/// opens with "I will").
const YES_START: &[&str] = &["yes", "aye", "yea", "of course", "certainly", "gladly", "indeed", "surely", "very well", "willingly", "with pleasure",
                             "i'd be glad", "i would be glad", "i will", "i shall", "i do", "i have", "that i will", "agreed", "sure", "go on",
                             "tell me", "i'll hear", "i will hear", "i would", "i'd", "no problem", "why not", "no doubt", "no question"];
const NO_START: &[&str] = &["no", "nay", "never", "not", "i won't", "i will not", "i shan't", "i shall not", "i don't", "i do not", "i haven't",
                            "i have not", "i'd rather not", "i would rather not", "i cannot", "i can't", "none", "nothing", "i'm afraid not",
                            "i am afraid not", "i wouldn't", "i would not", "i'd not", "i do no", "i have no", "i keep no", "i will never",
                            "i shall never", "i would never", "i'd never"];
/// Otherwise a no anywhere in it, then a yes anywhere in it.
const NEG: &[&str] = &["not", "never", "no", "none", "nothing", "nay", "refuse", "decline", "won't", "can't", "cannot", "don't", "haven't",
                       "wouldn't", "shan't", "isn't", "aren't", "didn't"];
const YES: &[&str] = &["yes", "aye", "yea", "indeed", "certainly", "of course", "gladly", "i will", "i shall", "i would", "i do", "i have",
                       "very well", "agreed", "surely", "willingly", "that i will", "i'd be glad", "sure", "i keep", "i'll hear", "i will hear",
                       "i'd stay", "i will stay"];
/// Titles a name may stand behind ("I am Lord Vaelith").
const TITLES: &[&str] = &["lord", "lady", "sir", "dame", "king", "queen", "prince", "princess", "captain", "master", "mistress", "elder",
                          "father", "mother", "brother", "sister", "magister", "archmage", "high", "the"];
const HEDGE: &[&str] = &["not sure", "perhaps", "maybe", "i don't know", "i do not know", "who knows", "hard to say", "it depends", "we'll see",
                         "we will see", "i cannot say", "can't say", "i can't say"];
const WELL: &[&str] = &["good", "great", "a just", "wise", "strong", "fair", "brave", "loyal", "love", "admire", "worthy", "gracious",
                        "beloved", "noble", "glory", "best", "fine", "support", "stand with", "fight for", "faithful", "devout",
                        "true", "deserves", "blessed", "proud", "honest", "gladly", "willing", "yes", "aye", "of course", "indeed"];
const ILL: &[&str] = &["bad", "weak", "cruel", "tyrant", "unjust", "foolish", "fool", "coward", "hate", "despise", "corrupt", "wicked", "false",
                       "never", "nay", "rot", "curse", "damn", "terrible", "awful", "lazy", "greedy", "craven", "usurper", "mad",
                       "won't", "will not", "wrong", "doomed", "pointless", "folly", "butcher", "thief"];
/// Words that claim a deed.
const BOASTS: &[&str] = &["i slew", "i have slain", "i've slain", "i killed", "i have killed", "i've killed", "i defeated", "i have defeated",
                          "i destroyed", "i cleared", "i have cleared", "i conquered", "i bested", "i felled", "i rule", "i am the ruler of",
                          "i am king of", "i am queen of", "i'm the king of", "i'm the queen of", "i am the king of", "i am the queen of",
                          "i hunted down", "i brought down", "i put down", "it was i who"];
/// A question opens with one of these, or with one of `AUX` followed by one of `WHO` ("do you", "is there").
const WH: &[&str] = &["what", "where", "who", "whom", "whose", "why", "how", "when", "which"];
const AUX: &[&str] = &["is", "are", "do", "does", "did", "can", "could", "would", "will", "have", "has", "should", "may", "might", "shall", "was", "were"];
const WHO: &[&str] = &["you", "i", "we", "they", "he", "she", "it", "there", "your", "thy", "any", "anyone", "anything", "ye"];
/// Words a capital does not make a name.
const NOT_NAMES: &[&str] = &["i", "i'm", "i'll", "i've", "i'd", "the", "a", "an", "my", "lord", "lady", "sir", "dame", "king", "queen", "prince", "princess", "god", "gods",
                             "your", "you", "he", "she", "they", "we", "it", "aye", "yes", "no", "nay", "please", "thank", "thanks", "hail", "well",
                             "good", "greetings", "farewell", "mother", "father", "master", "mistress", "majesty", "grace", "highness", "elder",
                             "brother", "sister", "friend", "stranger", "captain", "sergeant", "priest", "father's", "mother's", "o", "oh", "ah",
                             "and", "but", "or", "if", "so", "then", "there", "here", "what", "where", "who", "why", "how", "when", "which", "is",
                             "are", "do", "does", "did", "can", "could", "would", "will", "have", "has", "should", "may", "tell", "let", "have",
                             "this", "that", "these", "those", "our", "their", "his", "her", "its", "me", "him", "them", "us", "not", "never",
                             "forgive", "pardon", "indeed", "truly", "perhaps", "now", "today", "tomorrow", "yesterday", "spring", "summer",
                             "autumn", "winter", "north", "south", "east", "west", "sea", "realm", "town", "city", "crown", "council", "court",
                             "dawn", "dusk", "night", "day", "one", "two", "three", "first", "second", "last", "old", "new", "great", "little",
                             "dear", "honoured", "honored", "noble", "holy", "blessed", "faith", "church", "temple", "listen", "look", "come",
                             "go", "see", "hear", "speak", "say", "said", "ask", "asked", "know", "knew", "think", "thought", "want", "need"];

/// The topics, each with the words that point at it (beyond `talk::TOPICS`' own).
const TOPIC_WORDS: &[(&str, &[&str])] = &[
    ("weather", &["rain", "snow", "storm", "storms", "sun", "wind", "cold", "heat", "frost", "drought", "season", "weather", "sky"]),
    ("harvest", &["harvest", "crop", "crops", "grain", "wheat", "barley", "rye", "field", "fields", "sow", "reap", "plough", "cattle", "sheep", "herd", "herds", "orchard"]),
    ("town", &["this town", "your town", "this village", "this city", "the town", "streets", "this place", "live here", "folk here"]),
    ("self", &["how are you", "how fare you", "yourself", "your life", "you fare", "are you well", "how goes it"]),
    ("family", &["family", "children", "son", "sons", "daughter", "daughters", "wife", "husband", "spouse", "kin", "kids", "brother", "sister", "parents", "your father", "your mother"]),
    ("work", &["work", "trade", "craft", "your job", "living", "labour", "shop", "forge", "business", "what do you do", "your trade", "your work", "earn"]),
    ("past", &["your past", "youth", "grew up", "childhood", "where you come from", "your story", "before you came"]),
    ("ambition", &["ambition", "dream", "dreams", "hope", "hopes", "wish", "goal", "desire", "future", "what you want"]),
    ("faith", &["faith", "god", "gods", "pray", "prayer", "prayers", "temple", "priest", "worship", "holy", "divine", "belief", "believe", "shrine"]),
    ("gossip", &["gossip", "neighbours", "neighbors", "who's who", "folk around", "people here"]),
    ("ruler", &["king", "queen", "ruler", "crown", "throne", "reign", "majesty", "emperor", "empress", "chieftain", "duke", "the lord"]),
    ("council", &["council", "court", "marshal", "steward", "spymaster", "court mage", "loremaster", "admiral", "advisers", "advisors"]),
    ("love", &["love", "lover", "romance", "sweetheart", "courting", "your heart"]),
    ("grief", &["grief", "mourn", "mourning", "grieve", "grieving", "sorrow", "your loss"]),
    ("you", &["of me", "about me", "what do you think of me", "my name", "my deeds", "heard of me"]),
    ("history", &["history", "legend", "legends", "old days", "ancient", "long ago", "ages past", "old wars", "chronicle", "the past"]),
    ("war", &["war", "wars", "battle", "battles", "army", "armies", "soldiers", "fight", "fighting", "enemy", "enemies", "invasion", "siege", "conquest", "front"]),
    ("peace", &["peace", "truce", "treaty", "armistice"]),
    ("famine", &["famine", "hunger", "hungry", "starving", "starve", "bread", "shortage"]),
    ("plague", &["plague", "sickness", "sick", "fever", "disease", "pestilence", "illness", "pox", "cough"]),
    ("raid", &["raid", "raiders", "raided", "attack", "attacked", "sacked", "pillage", "burned", "burnt"]),
    ("beast", &["beast", "beasts", "monster", "monsters", "creature", "dragon", "wyvern", "troll", "wolves", "griffin", "drake", "basilisk",
                "manticore", "ogre", "giant", "serpent", "hydra", "wyrm", "chimera", "lair", "hunt"]),
    ("calamity", &["calamity", "doom", "end of the world", "great beast", "cataclysm", "apocalypse"]),
    ("ruin", &["ruin", "ruins", "dungeon", "tomb", "crypt", "cave", "cavern", "tower", "fortress", "barrow", "catacomb", "vault", "delve", "depths"]),
    ("relic", &["relic", "relics", "treasure", "artifact", "artefact", "heirloom", "blade of", "sword of", "crown of", "legendary"]),
    ("book", &["book", "books", "tome", "treatise", "library", "scroll", "scrolls", "writing", "learning", "scholar", "read"]),
    ("magic", &["magic", "spell", "spells", "sorcery", "wizard", "wizards", "mage", "mages", "witch", "arcane", "enchantment", "ritual", "mana", "cast"]),
    ("trade", &["trade", "market", "prices", "price", "goods", "merchant", "merchants", "sell", "buy", "wares", "cost"]),
    ("road", &["road", "roads", "travel", "journey", "path", "route", "the way to", "how far", "travelling", "traveling"]),
    ("sea", &["sea", "ship", "ships", "boat", "boats", "harbour", "harbor", "sail", "sailing", "pirates", "port", "fishing", "waves", "ocean"]),
    ("crime", &["crime", "thief", "thieves", "outlaw", "outlaws", "bandit", "bandits", "bounty", "murder", "murderer", "wanted", "criminal", "justice"]),
    ("heresy", &["heresy", "heretic", "heretics", "unbeliever", "unbelievers", "blasphemy", "false god", "false gods"]),
    ("death", &["death", "died", "dead", "funeral", "burial", "buried", "killed", "passed away"]),
    ("crowning", &["crowning", "coronation", "succession", "new king", "new queen", "new ruler", "heir", "crowned"]),
    ("wedding", &["wedding", "bride", "groom", "betrothed", "betrothal"]),
    ("birth", &["birth", "baby", "newborn", "babe", "born"]),
    ("strangers", &["strangers", "stranger", "outsiders", "newcomers", "foreigners", "foreign", "travellers", "travelers"]),
    ("poverty", &["poverty", "poor", "hard times", "money", "debt", "debts", "beggar", "beggars", "alms"]),
    ("taxes", &["tax", "taxes", "levy", "levies", "tithe", "tithes", "toll", "tolls"]),
    ("building", &["building", "built", "walls", "mill", "granary", "construction", "masons"]),
    ("plots", &["plot", "plots", "plotting", "treason", "conspiracy", "conspire", "secret", "secrets", "betray", "traitor", "traitors"]),
    ("need", &["help", "trouble", "troubles", "problem", "favour", "favor", "task", "aid", "assist", "work for you"]),
    ("quest", &["quest", "bargain", "reward", "payment", "our deal", "it's done", "it is done", "i have done", "finished", "as you asked", "your request"]),
    ("rumours", &["rumour", "rumours", "rumor", "rumors", "news", "tidings", "whispers", "heard anything", "what's new", "what is new"]),
];

/// Lowercase, with every mark but the apostrophe a space, padded so a phrase is found on word boundaries.
fn padded(s: &str) -> String {
    let mut t = String::with_capacity(s.len() + 2);
    t.push(' ');
    for ch in s.chars() {
        if ch.is_alphanumeric() || ch == '\'' || ch == '-' { t.extend(ch.to_lowercase()); } else { t.push(' '); }
    }
    t.push(' ');
    t.split(' ').filter(|w| !w.is_empty()).fold(String::from(" "), |mut a, w| { a.push_str(w); a.push(' '); a })
}

/// Whether `word` is said of the one spoken to: within a few words after "you", "you are", "you're" or "ye" ("you
/// stupid fool", "you are a coward", "you're nothing but a liar").
fn addressed(pad: &str, word: &str) -> bool {
    let toks: Vec<&str> = pad.split(' ').filter(|w| !w.is_empty()).collect();
    toks.iter().enumerate().any(|(i, t)| matches!(*t, "you" | "you're" | "ye" | "thou") && toks.iter().skip(i + 1).take(4).any(|x| *x == word))
}

/// Where `phrase` first stands in the padded text, on word boundaries.
fn at(pad: &str, phrase: &str) -> Option<usize> { pad.find(&format!(" {phrase} ")) }
fn any(pad: &str, phrases: &[&str]) -> bool { phrases.iter().any(|p| at(pad, p).is_some()) }

/// The words of the original text, each with whether it begins with a capital and whether it opens a sentence.
fn words_of(s: &str) -> Vec<(String, bool, bool)> {
    let mut out = vec![];
    let mut open = true;
    let mut cur = String::new();
    let push = |cur: &mut String, out: &mut Vec<(String, bool, bool)>, open: &mut bool| {
        if !cur.is_empty() {
            let cap = cur.chars().next().is_some_and(|c| c.is_uppercase());
            out.push((std::mem::take(cur), cap, *open));
            *open = false;
        }
    };
    for ch in s.chars() {
        if ch.is_alphanumeric() || ch == '\'' || ch == '-' { cur.push(ch); continue; }
        push(&mut cur, &mut out, &mut open);
        if matches!(ch, '.' | '!' | '?' | ':' | ';' | '"') { open = true; }
    }
    push(&mut cur, &mut out, &mut open);
    out
}

/// Whether the padded words are nothing but a continuer: what is left, once filler and the listener's name are taken
/// away, is one of `CONTINUERS` (or nothing, when a continuer was there).
fn continuer(pad: &str, listener: &str) -> bool {
    let mut t = pad.to_string();
    for n in listener.split(' ').filter(|w| w.len() > 1) { t = t.replace(&format!(" {n} "), " "); }
    let longest = CONTINUERS.iter().filter(|c| t.contains(&format!(" {c} "))).max_by_key(|c| c.len());
    let Some(found) = longest else { return false };
    let rest = t.replacen(&format!(" {found} "), " ", 1);
    let left: Vec<&str> = rest.split(' ').filter(|w| !w.is_empty() && !FILLER.contains(w)).collect();
    left.is_empty() || CONTINUERS.contains(&left.join(" ").as_str())
}

/// Whether a question gives back the other's own last words: at least three words in a row of theirs, or nearly all
/// of a short question ("The pass above Araloth?").
fn echoes(pad: &str, last: &str) -> bool {
    let q: Vec<&str> = pad.split(' ').filter(|w| !w.is_empty()).collect();
    if q.is_empty() || q.len() > 12 { return false; }
    let run = |k: usize| q.windows(k).any(|w| last.contains(&format!(" {} ", w.join(" "))));
    let mine: usize = q.iter().filter(|w| last.contains(&format!(" {w} "))).count();
    (q.len() >= 3 && run(3)) || (q.len() <= 4 && mine * 10 >= q.len() * 8 && mine >= 2)
}

/// The capitalised run of words that follows a phrase in the text (a name): "I am Vaelith of Orn" after "i am" is
/// "Vaelith of Orn"; none if the next word has no capital.
fn name_after(text: &str, phrase: &str) -> Option<String> {
    let w = words_of(text);
    let ph: Vec<&str> = phrase.split(' ').collect();
    for i in 0..w.len().saturating_sub(ph.len()) {
        if (0..ph.len()).all(|k| w[i + k].0.to_lowercase() == ph[k]) {
            let mut j = i + ph.len();
            while j < w.len() && w[j].1 && TITLES.contains(&w[j].0.to_lowercase().as_str()) { j += 1; }
            let mut name: Vec<String> = vec![];
            while j < w.len() {
                let (ref t, cap, opening) = w[j];
                if opening && !name.is_empty() { break; }
                let low = t.to_lowercase();
                let joins = |s: &str| matches!(s, "of" | "the" | "upon" | "in");
                let named = cap && (!NOT_NAMES.contains(&low.as_str()) || !name.is_empty());
                let joined = !name.is_empty() && joins(&low)
                    && (w.get(j + 1).is_some_and(|n| n.1) || (w.get(j + 1).is_some_and(|n| joins(&n.0.to_lowercase())) && w.get(j + 2).is_some_and(|n| n.1)));
                if !(named || joined) { break; }
                name.push(t.clone());
                j += 1;
            }
            while name.last().is_some_and(|n| matches!(n.to_lowercase().as_str(), "of" | "the" | "upon" | "in")) { name.pop(); }
            if !name.is_empty() { return Some(name.join(" ")); }
        }
    }
    None
}

impl State {
    /// What person `o` hears in `words`, spoken to them by `c`.
    pub fn hear(&self, o: usize, c: usize, words: &str) -> Heard {
        let mut h = Heard::default();
        let words = words.trim();
        if words.is_empty() { return h; }
        let pad = padded(words);
        let ws = words_of(words);
        let low = |i: usize| ws.get(i).map(|w| w.0.to_lowercase()).unwrap_or_default();
        h.question = words.contains('?') || WH.contains(&low(0).as_str()) || (AUX.contains(&low(0).as_str()) && WHO.contains(&low(1).as_str()));
        // what the words do
        let mut acts: Vec<&'static str> = vec![];
        let says = |list: &[&str]| any(&pad, list);
        if says(GREET) { acts.push("greet"); }
        if says(FAREWELL) { acts.push("farewell"); }
        if says(THANKS) && !says(&["no thanks", "no, thanks", "thanks to"]) { acts.push("thanks"); }
        if says(CONDOLENCE) { acts.push("condolence"); } else if says(APOLOGY) { acts.push("apology"); }
        if INSULT.iter().any(|w| addressed(&pad, w) || pad.trim() == *w || pad.trim().split(' ').count() <= 2 && at(&pad, w).is_some()) { acts.push("insult"); }
        if says(THREAT) { acts.push("threat"); }
        if says(PRAISE) || PRAISE_OF.iter().any(|w| addressed(&pad, w) || at(&pad, &format!("{w} of you")).is_some() || at(&pad, &format!("how {w} you")).is_some()) { acts.push("praise"); }
        if says(FLIRT) { acts.push("flirt"); }
        if says(PROMISE) { acts.push("promise"); }
        if says(OFFER) { acts.push("offer"); }
        if says(WHOAMI) { acts.push("whoami"); }
        if says(HOWFARE) { acts.push("howfare"); }
        // their own name, where they come from, a deed claimed
        let cn = self.chars.get(c).map(|x| x.name.clone()).unwrap_or_default();
        for p in ["my name is", "i am called", "they call me", "call me", "name's", "i am", "i'm"] {
            if let Some(n) = name_after(words, p) {
                // "I am from Orn" is a place, "I am Lord of Orn" a title: only a name that is not a place
                if self.names_place(&n) { continue; }
                h.given = Some(n);
                acts.push("name");
                break;
            }
        }
        // their own name, said in few words ("Tamsin, at your service"), or with "I am"
        if h.given.is_none() && !cn.is_empty() && ws.iter().any(|w| w.0 == cn) && (says(&["i am", "i'm", "my name", "call me"]) || ws.len() <= 8) {
            h.given = Some(cn.clone());
            acts.push("name");
        }
        for p in ["i come from", "i'm from", "i am from", "i hail from", "i was born in", "i grew up in", "i've come from", "i have come from",
                  "i came from", "i travelled from", "i traveled from", "i'm of", "from the town of", "from the realm of"] {
            if let Some(n) = name_after(words, p) {
                let e = self.place_named_as(o, &n);
                h.from = Some((e, n));
                acts.push("origin");
                break;
            }
        }
        let boast = BOASTS.iter().find(|p| at(&pad, p).is_some()).copied();
        acts.sort_by_key(|a| ACTS.iter().position(|x| x == a).unwrap_or(99));
        acts.dedup();
        h.acts = acts;
        // tone
        let courteous = says(COURTEOUS) || h.acts.iter().any(|a| matches!(*a, "thanks" | "apology" | "condolence"));
        let rude = says(RUDE) || h.acts.iter().any(|a| matches!(*a, "insult" | "threat"));
        h.tone = if rude { -1 } else if courteous { 1 } else { 0 };
        // yes, no, or neither; and how the words lean
        let first_clause: String = words.split(['.', '!', '?', ';']).next().unwrap_or("").to_string();
        let fpad = padded(&first_clause);
        let start = |list: &[&str]| list.iter().filter(|p| fpad.starts_with(&format!(" {p} "))).map(|p| p.len()).max();
        h.yes = if any(&fpad, HEDGE) { None } else {
            match (start(YES_START), start(NO_START)) {
                (Some(a), Some(b)) => Some(a > b),
                (Some(_), None) => Some(true),
                (None, Some(_)) => Some(false),
                (None, None) => if any(&fpad, NEG) { Some(false) } else if any(&fpad, YES) { Some(true) } else { None },
            }
        };
        // how the words lean: a good word said with "not", "no" or "never" before it counts against
        let mut well = 0i32;
        for w in WELL {
            if at(&pad, w).is_none() { continue; }
            if ["not", "no", "never", "hardly"].iter().any(|n| at(&pad, &format!("{n} {w}")).is_some()) { well -= 1; } else { well += 1; }
        }
        let ill = ILL.iter().filter(|p| at(&pad, p).is_some()).count() as i32 + if h.acts.contains(&"insult") { 2 } else { 0 };
        h.lean = (well - ill).signum() as i8;
        // topics, by their words
        let mut scored: Vec<(f64, &'static str)> = TOPIC_WORDS.iter().filter_map(|(t, ws)| {
            let mut n = ws.iter().filter(|w| at(&pad, w).is_some()).count() as f64;
            if let Some(tt) = crate::talk::TOPICS.iter().find(|x| x.0 == *t) { n += tt.1.split('|').filter(|w| w.len() > 3 && at(&pad, w).is_some()).count() as f64 * 0.5; }
            (n > 0.0).then_some((n, *t))
        }).collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
        h.topic_weight = scored.first().map(|s| s.0).unwrap_or(0.0);
        h.topics = scored.into_iter().map(|s| s.1).collect();
        // the things of the world named
        self.names_in(o, c, words, &mut h);
        // a deed claimed: against the first thing named that a deed could be done to, weighed against the world
        if let Some(p) = boast {
            let target = h.named.iter().find(|n| matches!(n.0, Ent::Beast(_) | Ent::Ruin(_) | Ent::Realm(_) | Ent::Dead(_) | Ent::Person(_))).cloned();
            h.claim = match target {
                Some((e, said)) => Some((said, self.deed_claim(o, c, e))),
                None => name_after(words, p).map(|n| (n, "unknown")),
            };
            if h.claim.is_some() {
                h.acts.push("boast");
                h.acts.sort_by_key(|a| ACTS.iter().position(|x| x == a).unwrap_or(99));
            }
        }
        // a continuer: nothing but a call to go on, or the other's last words given back as a question
        let listener = self.chars.get(o).map(|x| x.name.to_lowercase()).unwrap_or_default();
        h.more = h.named.is_empty() && continuer(&pad, &listener) && !h.acts.iter().any(|a| matches!(*a, "insult" | "threat" | "farewell" | "name" | "origin"));
        if !h.more && h.question {
            if let Some(last) = self.sitting_of(c).filter(|s| s.with == o).map(|s| s.said.clone()).filter(|l| !l.is_empty()) {
                h.more = echoes(&pad, &padded(&last));
            }
        }
        // a question about someone or something not named: "where is it?", "who is he?"
        // (a question of its own, with the words of a topic, is about that topic: "what news is there?")
        // ("is it so?", "it is late, is it not?" open on "it" without pointing at anything)
        h.refers = h.question && h.named.is_empty() && !h.more && h.topic_weight < 1.0 && PRONOUNS.iter().any(|p| at(&pad, p).is_some())
            && !any(&pad, &["you", "your", "yourself"]) && !["is it ", "it is ", "it's "].iter().any(|p| pad.trim_start().starts_with(p));
        h.stranger = says(STRANGER);
        h.appeals = APPEALS.iter().filter(|(_, ws)| any(&pad, ws)).map(|(a, _)| *a).collect();
        h.claims = self.claims_in(&pad, &h.named);
        h
    }

    /// What the words assert of the things they name: a death, a life, a war, a peace, a ruler.
    fn claims_in(&self, pad: &str, named: &[(Ent, String)]) -> Vec<(Ent, &'static str)> {
        let mut out: Vec<(Ent, &'static str)> = vec![];
        for (e, said) in named {
            let name = padded(said);
            let name = name.trim();
            if name.is_empty() { continue; }
            let after = |list: &[&str]| list.iter().any(|p| pad.contains(&format!(" {name} {p} ")));
            let before = |list: &[&str]| list.iter().any(|p| pad.contains(&format!(" {p} {name} ")) || pad.contains(&format!(" {p} the {name} ")));
            let what: Option<&'static str> = match e {
                Ent::Person(_) | Ent::Dead(_) | Ent::Beast(_) => {
                    if after(DEAD_AFTER) { Some("dead") } else if after(ALIVE_AFTER) { Some("alive") }
                    else if matches!(e, Ent::Person(_) | Ent::Dead(_)) && after(RULER_AFTER) { Some("ruler") } else { None }
                }
                Ent::Realm(_) => if after(WAR_AFTER) || before(WAR_BEFORE) { Some("war") } else if after(PEACE_AFTER) || before(PEACE_BEFORE) { Some("peace") } else { None },
                _ => None,
            };
            if let Some(w) = what { if !out.iter().any(|x| x.0 == *e) { out.push((*e, w)); } }
        }
        out
    }

    /// Whether a name is a town or a realm (for "I am from Orn" against "I am Orn").
    fn names_place(&self, n: &str) -> bool {
        let n = n.to_lowercase();
        self.towns.iter().any(|t| t.alive && t.name.to_lowercase() == n) || self.realms.iter().any(|k| !k.extinct && k.name.to_lowercase() == n)
    }

    /// The town or realm a place name is, nearest to `o` first.
    pub(crate) fn place_named_as(&self, o: usize, n: &str) -> Option<Ent> {
        self.town_named(o, n).map(Ent::Town).or_else(|| {
            let low = n.to_lowercase();
            let low = low.trim_start_matches("the ");
            (0..self.realms.len()).find(|&k| self.active(k) && self.realms[k].name.to_lowercase().trim_start_matches("the ") == low).map(Ent::Realm)
        })
    }

    /// Whether a deed `c` claims against `e` is true, false, or more than `o` could know: a beast slain by their hand
    /// is true; one still living, or slain by another, is false to those who live near it or know it by its fame.
    pub(crate) fn deed_claim(&self, o: usize, c: usize, e: Ent) -> &'static str {
        let near = |pos: (usize, usize), reach: f64| self.place_of(o).is_some_and(|p| crate::monsters::mdist(pos, p) <= reach);
        match e {
            Ent::Beast(m) => {
                let mo = &self.monsters[m];
                if !mo.alive && mo.slain_by == c { return "true"; }
                if near(mo.pos, 60.0) || mo.kind == "calamity" || mo.power > 2000.0 { "false" } else { "unknown" }
            }
            Ent::Ruin(r) => {
                if self.ruins[r].conquests.iter().any(|x| x.1 == c) { return "true"; }
                if near(self.ruins[r].pos, 40.0) && self.ruins[r].conquered.is_none() { "false" } else { "unknown" }
            }
            Ent::Realm(k) => if self.realm_ruled_by(c) == Some(k) { "true" } else { "false" },
            Ent::Dead(p) => if self.chars[p].cause.as_deref().is_some_and(|w| w.contains(self.chars[c].name.as_str())) { "true" } else { "unknown" },
            Ent::Person(p) if self.chars[p].home == self.chars[o].home => "false",
            _ => "unknown",
        }
    }

    /// Every thing of the world named in `words` (with a capital, on word boundaries), and the first capitalised name
    /// that is none of them.
    pub(crate) fn names_in(&self, o: usize, c: usize, words: &str, h: &mut Heard) {
        let ws = words_of(words);
        let low = words.to_lowercase();
        let lpad = padded(words);
        let mut found: Vec<(usize, Ent, String, usize)> = vec![]; // (position, what, as said, words long)
        // the position of a name in the text, if it stands there with a capital
        let find = |name: &str| -> Option<usize> {
            let n = padded(name);
            let n = n.trim();
            if n.len() < 3 { return None; }
            let n = n.trim_start_matches("the ");
            let at_pad = lpad.find(&format!(" {n} "))?;
            // the matching words in the original, to see the capital: a one-word name must have it, a longer one in
            // some word ("the trolls of the Crow Weald")
            let k = lpad[..at_pad].split(' ').filter(|w| !w.is_empty()).count();
            let len = n.split(' ').filter(|w| !w.is_empty()).count();
            let cap = if len == 1 { ws.get(k).is_some_and(|w| w.1) } else { (k..k + len).any(|i| ws.get(i).is_some_and(|w| w.1)) };
            cap.then_some(k)
        };
        fn add(found: &mut Vec<(usize, Ent, String, usize)>, pos: usize, e: Ent, said: String) {
            let len = said.split_whitespace().count();
            if !found.iter().any(|f| f.1 == e) { found.push((pos, e, said, len)); }
        }
        let oc = &self.chars[o];
        // people, living: the one closest to the listener of each name
        let mut people: Vec<(usize, f64, usize)> = vec![];
        for &p in &self.living {
            if !self.chars.has(p) || !self.chars[p].alive { continue; }
            let Some(pos) = find(&self.chars[p].name) else { continue };
            let close = if p == o || p == c { 1000.0 } else { self.talk_closeness(o, p) };
            people.push((pos, close, p));
        }
        people.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        let mut seen_pos = vec![];
        for (pos, _, p) in people {
            if seen_pos.contains(&pos) { continue; }
            seen_pos.push(pos);
            add(&mut found, pos, Ent::Person(p), self.chars[p].name.clone());
        }
        // the lately dead the listener would know of
        let y = self.year;
        let ruler_of = |k: usize| -> Vec<usize> { self.realms.get(k).map(|r| r.reigns.iter().rev().take(3).map(|x| x.id).collect()).unwrap_or_default() };
        let theirs: Vec<usize> = [oc.spouse, oc.father, oc.mother].into_iter().chain(oc.children.iter().copied()).chain(oc.relations.iter().map(|r| r.0))
            .chain(oc.former.iter().copied()).chain(ruler_of(oc.realm)).collect();
        for p in 0..self.chars.len() {
            if !self.chars.has(p) || self.chars[p].alive || self.chars[p].died.is_none_or(|d| y - d > 60) { continue; }
            if !(theirs.contains(&p) || self.chars[p].renown > 300.0 || self.chars[p].home == oc.home) { continue; }
            if let Some(pos) = find(&self.chars[p].name) { if !seen_pos.contains(&pos) { seen_pos.push(pos); add(&mut found, pos, Ent::Dead(p), self.chars[p].name.clone()); } }
        }
        for t in self.towns.iter().filter(|t| t.alive) { if let Some(pos) = find(&t.name) { add(&mut found, pos, Ent::Town(t.id), t.name.clone()); } }
        for k in 0..self.realms.len() { if self.active(k) { if let Some(pos) = find(&self.realms[k].name) { add(&mut found, pos, Ent::Realm(k), self.realms[k].name.clone()); } } }
        // beasts: of several of one name (a band of trolls slain, another risen), the living before the slain, the
        // nearest of the living
        let here = self.place_of(o);
        let dist = |m: usize| here.map(|p| crate::monsters::mdist(self.monsters[m].pos, p)).unwrap_or(0.0);
        let mut beasts: Vec<usize> = (0..self.monsters.len()).collect();
        beasts.sort_by(|&a, &b| self.monsters[b].alive.cmp(&self.monsters[a].alive).then(dist(a).total_cmp(&dist(b))).then(a.cmp(&b)));
        let mut names_seen: Vec<String> = vec![];
        for m in beasts {
            let mo = &self.monsters[m];
            if names_seen.contains(&mo.name) { continue; }
            if let Some(pos) = find(&mo.name) { names_seen.push(mo.name.clone()); add(&mut found, pos, Ent::Beast(m), mo.name.clone()); }
        }
        // a beast by its kind ("the wyvern"), the nearest of that kind
        if let Some(p) = self.place_of(o) {
            for m in self.beasts.iter().copied() {
                let mo = &self.monsters[m];
                if !mo.alive || found.iter().any(|f| matches!(f.1, Ent::Beast(_))) { continue; }
                // "the beast" and the like are any creature's words, not one kind's: a trouble's dragon is "the beast"
                // at its town as well as any beast is
                if matches!(mo.kind.to_lowercase().as_str(), "beast" | "monster" | "creature") { continue; }
                if let Some(pos) = at(&lpad, &format!("the {}", mo.kind.to_lowercase())) {
                    let nearest = self.beasts.iter().copied().filter(|&n| self.monsters[n].alive && self.monsters[n].kind == mo.kind)
                        .min_by(|&a, &b| crate::monsters::mdist(self.monsters[a].pos, p).total_cmp(&crate::monsters::mdist(self.monsters[b].pos, p)));
                    if let Some(n) = nearest.filter(|&n| crate::monsters::mdist(self.monsters[n].pos, p) <= 60.0) {
                        let k = lpad[..pos].split(' ').filter(|w| !w.is_empty()).count();
                        add(&mut found, k, Ent::Beast(n), format!("the {}", mo.kind));
                    }
                }
            }
        }
        for r in self.ruins.ids() { if let Some(pos) = find(&self.ruins[r].name) { add(&mut found, pos, Ent::Ruin(r), self.ruins[r].name.clone()); } }
        for i in self.items.ids() {
            if self.items[i].rarity < 3 { continue; }
            if let Some(pos) = find(&self.items[i].name) { add(&mut found, pos, Ent::Thing(i), self.items[i].name.clone()); }
        }
        for (f, r) in self.religions.iter().enumerate() {
            if let Some(pos) = find(&r.name).or_else(|| find(&r.deity)) { add(&mut found, pos, Ent::Faith(f), r.name.clone()); }
        }
        for (w, wk) in self.works.iter().enumerate() {
            if wk.lost.is_some() || wk.title.len() < 6 { continue; }
            if let Some(pos) = find(&wk.title) { add(&mut found, pos, Ent::Work(w), wk.title.clone()); }
        }
        if any(&lpad, &["spell", "spells", "cast", "casting", "working", "incantation", "magic", "sorcery"]) {
            for s in crate::spells::catalogue() {
                if s.name.split_whitespace().count() < 2 && !low.contains(&format!("{} spell", s.name.to_lowercase())) { continue; }
                if let Some(pos) = find(&s.name) { add(&mut found, pos, Ent::Spell(s.id), s.name.clone()); }
            }
        }
        // a longer name standing where a shorter one was found is the one meant ("Oldmoor Crypt", not "Oldmoor")
        found.sort_by(|a, b| a.0.cmp(&b.0).then(b.3.cmp(&a.3)));
        let mut kept: Vec<(usize, Ent, String, usize)> = vec![];
        for f in found {
            if kept.iter().any(|k| f.0 >= k.0 && f.0 < k.0 + k.3) { continue; }
            kept.push(f);
        }
        // the listener's own name and the speaker's are not things asked about, unless that is all there is
        h.named = kept.iter().filter(|k| k.1 != Ent::Person(o) && k.1 != Ent::Person(c)).map(|k| (k.1, k.2.clone())).collect();
        // a name that is none of these: the first capitalised run that is not a known word, not a sentence's opening
        // word, and not either speaker's name
        let covered = |i: usize| kept.iter().any(|k| i >= k.0 && i < k.0 + k.3);
        let (on, cn) = (self.chars[o].name.to_lowercase(), self.chars[c].name.to_lowercase());
        let given = h.given.clone().unwrap_or_default().to_lowercase();
        let from = h.from.as_ref().map(|f| f.1.to_lowercase()).unwrap_or_default();
        let mut i = 0;
        while i < ws.len() {
            let (ref t, cap, opening) = ws[i];
            let l = t.to_lowercase();
            if cap && !opening && !covered(i) && !NOT_NAMES.contains(&l.as_str()) && l != on && l != cn && !given.contains(&l) && !from.contains(&l) && l.len() > 2 {
                let mut run = vec![t.clone()];
                let mut j = i + 1;
                while j < ws.len() && ws[j].1 && !covered(j) && !NOT_NAMES.contains(&ws[j].0.to_lowercase().as_str()) { run.push(ws[j].0.clone()); j += 1; }
                h.unknown = Some(run.join(" "));
                break;
            }
            i += 1;
        }
    }

    /// How close `o` stands to `p`, for telling apart two people of one name: kin and friends first, then their town,
    /// their realm's great, the renowned.
    fn talk_closeness(&self, o: usize, p: usize) -> f64 {
        let oc = &self.chars[o];
        let pc = &self.chars[p];
        let mut s = 0.0;
        if oc.spouse == p || [oc.father, oc.mother].contains(&p) || oc.children.contains(&p) { s += 100.0; }
        if oc.relations.iter().any(|r| r.0 == p) || oc.loves.iter().any(|l| l.0 == p) { s += 60.0; }
        if oc.home == pc.home && oc.home != NONE { s += 30.0; }
        if pc.realm == oc.realm { s += 10.0; }
        if self.realm_ruled_by(p).is_some() { s += 15.0; }
        s + pc.renown.min(2000.0) / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_padded_on_their_boundaries() {
        let p = padded("Hail, friend! I'm Vaelith.");
        assert_eq!(p, " hail friend i'm vaelith ");
        assert!(at(&p, "hail").is_some() && at(&p, "ail").is_none());
    }

    #[test]
    fn a_name_is_the_capitalised_run_after_its_phrase() {
        assert_eq!(name_after("Well, I am Vaelith of the Grey Tower, and you?", "i am").as_deref(), Some("Vaelith of the Grey Tower"));
        assert_eq!(name_after("I am Lord Vaelith.", "i am").as_deref(), Some("Vaelith"));
        assert_eq!(name_after("I am Tamsin. Who are you?", "i am").as_deref(), Some("Tamsin"));
        assert_eq!(name_after("I am sorry for your loss.", "i am"), None);
        assert_eq!(name_after("They call me Orn.", "they call me").as_deref(), Some("Orn"));
    }
}
