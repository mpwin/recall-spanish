use std::collections::HashMap;

#[derive(Clone, Copy)]
pub enum Ending {
    Ar,
    Er,
    Ir,
}

impl Ending {
    pub fn suffix(self) -> &'static str {
        match self {
            Ending::Ar => "ar",
            Ending::Er => "er",
            Ending::Ir => "ir",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Gender {
    Masculine,
    Feminine,
}

pub struct Noun {
    pub word: Word,
    pub gender: Gender,
}

pub enum Regularity {
    Regular,
    Orthographic,
    Irregular,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub enum Tense {
    Future,
    Imperfect,
    Present,
    Preterite,
}

impl Tense {
    pub const ALL: [Tense; 4] = [
        Tense::Future,
        Tense::Imperfect,
        Tense::Present,
        Tense::Preterite,
    ];

    pub fn label(&self) -> &str {
        match self {
            Tense::Future => "Future",
            Tense::Imperfect => "Imperfect",
            Tense::Present => "Present",
            Tense::Preterite => "Preterite",
        }
    }
}

pub struct Verb {
    pub word: Word,
    pub ending: Ending,
    pub regularity: Regularity,
    pub conjugations: HashMap<Tense, [String; 6]>,
}

impl Verb {
    pub fn has_conjugation(&self, tense: Tense) -> bool {
        self.conjugation(tense).is_some()
    }

    pub fn conjugation(&self, tense: Tense) -> Option<[String; 6]> {
        self.conjugations.get(&tense).cloned().or_else(||
            matches!(self.regularity, Regularity::Regular).then(||
                Verb::conjugate(&self.word.spanish, self.ending, tense)
            )
        )
    }

    fn conjugate(word: &str, ending: Ending, tense: Tense) -> [String; 6] {
        let stem = Verb::stem(word, ending);
        let (prefix, endings) = match (tense, ending) {
            (Tense::Future, Ending::Ar) => {
                (word, ["é", "ás", "á", "emos", "éis", "án"])
            }
            (Tense::Future, Ending::Er) => {
                (word, ["é", "ás", "á", "emos", "éis", "án"])
            }
            (Tense::Future, Ending::Ir) => {
                (word, ["é", "ás", "á", "emos", "éis", "án"])
            }
            (Tense::Imperfect, Ending::Ar) => {
                (stem, ["aba", "abas", "aba", "ábamos", "abais", "aban"])
            }
            (Tense::Imperfect, Ending::Er) => {
                (stem, ["ía", "ías", "ía", "íamos", "íais", "ían"])
            }
            (Tense::Imperfect, Ending::Ir) => {
                (stem, ["ía", "ías", "ía", "íamos", "íais", "ían"])
            }
            (Tense::Present, Ending::Ar) => {
                (stem, ["o", "as", "a", "amos", "áis", "an"])
            }
            (Tense::Present, Ending::Er) => {
                (stem, ["o", "es", "e", "emos", "éis", "en"])
            }
            (Tense::Present, Ending::Ir) => {
                (stem, ["o", "es", "e", "imos", "ís", "en"])
            }
            (Tense::Preterite, Ending::Ar) => {
                (stem, ["é", "aste", "ó", "amos", "asteis", "aron"])
            }
            (Tense::Preterite, Ending::Er) => {
                (stem, ["í", "iste", "ió", "imos", "isteis", "ieron"])
            }
            (Tense::Preterite, Ending::Ir) => {
                (stem, ["í", "iste", "ió", "imos", "isteis", "ieron"])
            }
        };

        Verb::attach(prefix, endings)
    }

    fn attach(prefix: &str, endings: [&str; 6]) -> [String; 6] {
        endings.map(|ending| format!("{prefix}{ending}"))
    }

    fn stem(word: &str, ending: Ending) -> &str {
        word.strip_suffix(ending.suffix()).unwrap_or_else(||
            panic!("verb '{word}' should end in '-{}'", ending.suffix())
        )
    }
}

pub enum Vocab {
    Adjective(Word),
    Noun(Noun),
    Verb(Verb),
}

impl Vocab {
    pub fn category(&self) -> &str {
        match self {
            Vocab::Adjective(_) => "Adjective",
            Vocab::Noun(_) => "Noun",
            Vocab::Verb(_) => "Verb",
        }
    }

    pub fn word(&self) -> &Word {
        match self {
            Vocab::Adjective(word) => word,
            Vocab::Noun(noun) => &noun.word,
            Vocab::Verb(verb) => &verb.word,
        }
    }

    pub fn as_verb(&self) -> Option<&Verb> {
        match self {
            Vocab::Verb(verb) => Some(verb),
            _ => None,
        }
    }

    pub fn is_verb(&self) -> bool {
        matches!(self, Vocab::Verb(_))
    }
}

pub struct Word {
    spanish: String,
    english: String,
}

impl Word {
    pub fn new(spanish: String, english: String) -> Word {
        Word { spanish, english }
    }

    pub fn spanish(&self) -> &str {
        &self.spanish
    }

    pub fn english(&self) -> &str {
        &self.english
    }
}
