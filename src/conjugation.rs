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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conjugates_future_tense() {
        assert_eq!(
            conjugate("hablar", Ending::Ar, Tense::Future),
            ["hablaré", "hablarás", "hablará", "hablaremos", "hablaréis", "hablarán"]
        );
        assert_eq!(
            conjugate("comer", Ending::Er, Tense::Future),
            ["comeré", "comerás", "comerá", "comeremos", "comeréis", "comerán"]
        );
        assert_eq!(
            conjugate("vivir", Ending::Ir, Tense::Future),
            ["viviré", "vivirás", "vivirá", "viviremos", "viviréis", "vivirán"]
        );
    }

    #[test]
    fn conjugates_imperfect_tense() {
        assert_eq!(
            conjugate("hablar", Ending::Ar, Tense::Imperfect),
            ["hablaba", "hablabas", "hablaba", "hablábamos", "hablabais", "hablaban"]
        );
        assert_eq!(
            conjugate("comer", Ending::Er, Tense::Imperfect),
            ["comía", "comías", "comía", "comíamos", "comíais", "comían"]
        );
        assert_eq!(
            conjugate("vivir", Ending::Ir, Tense::Imperfect),
            ["vivía", "vivías", "vivía", "vivíamos", "vivíais", "vivían"]
        );
    }

    #[test]
    fn conjugates_present_tense() {
        assert_eq!(
            conjugate("hablar", Ending::Ar, Tense::Present),
            ["hablo", "hablas", "habla", "hablamos", "habláis", "hablan"]
        );
        assert_eq!(
            conjugate("comer", Ending::Er, Tense::Present),
            ["como", "comes", "come", "comemos", "coméis", "comen"]
        );
        assert_eq!(
            conjugate("vivir", Ending::Ir, Tense::Present),
            ["vivo", "vives", "vive", "vivimos", "vivís", "viven"]
        );
    }

    #[test]
    fn conjugates_preterite_tense() {
        assert_eq!(
            conjugate("hablar", Ending::Ar, Tense::Preterite),
            ["hablé", "hablaste", "habló", "hablamos", "hablasteis", "hablaron"]
        );
        assert_eq!(
            conjugate("comer", Ending::Er, Tense::Preterite),
            ["comí", "comiste", "comió", "comimos", "comisteis", "comieron"]
        );
        assert_eq!(
            conjugate("vivir", Ending::Ir, Tense::Preterite),
            ["viví", "viviste", "vivió", "vivimos", "vivisteis", "vivieron"]
        );
    }
}
