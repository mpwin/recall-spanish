use crate::vocab::{Ending, Tense};

pub fn conjugate(verb: &str, ending: Ending, tense: Tense) -> [String; 6] {
    let stem = stem(verb, ending);

    let (prefix, endings) = match (tense, ending) {
        (Tense::Future, Ending::Ar) => (verb, ["é", "ás", "á", "emos", "éis", "án"]),
        (Tense::Future, Ending::Er) => (verb, ["é", "ás", "á", "emos", "éis", "án"]),
        (Tense::Future, Ending::Ir) => (verb, ["é", "ás", "á", "emos", "éis", "án"]),

        (Tense::Imperfect, Ending::Ar) => (stem, ["aba", "abas", "aba", "ábamos", "abais", "aban"]),
        (Tense::Imperfect, Ending::Er) => (stem, ["ía", "ías", "ía", "íamos", "íais", "ían"]),
        (Tense::Imperfect, Ending::Ir) => (stem, ["ía", "ías", "ía", "íamos", "íais", "ían"]),

        (Tense::Present, Ending::Ar) => (stem, ["o", "as", "a", "amos", "áis", "an"]),
        (Tense::Present, Ending::Er) => (stem, ["o", "es", "e", "emos", "éis", "en"]),
        (Tense::Present, Ending::Ir) => (stem, ["o", "es", "e", "imos", "ís", "en"]),

        (Tense::Preterite, Ending::Ar) => (stem, ["é", "aste", "ó", "amos", "asteis", "aron"]),
        (Tense::Preterite, Ending::Er) => (stem, ["í", "iste", "ió", "imos", "isteis", "ieron"]),
        (Tense::Preterite, Ending::Ir) => (stem, ["í", "iste", "ió", "imos", "isteis", "ieron"]),
    };

    attach(prefix, endings)
}

fn attach(prefix: &str, endings: [&str; 6]) -> [String; 6] {
    endings.map(|ending| format!("{prefix}{ending}"))
}

fn stem(verb: &str, ending: Ending) -> &str {
    verb.strip_suffix(ending.suffix()).unwrap_or_else(||
        panic!("verb '{verb}' should end in '-{}'", ending.suffix())
    )
}
