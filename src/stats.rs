use crate::vocab::{Ending, Gender, Regularity, Vocab};

#[derive(Default)]
pub struct Stats {
    pub adjectives: usize,
    pub nouns: NounCounts,
    pub verbs: VerbCounts,
}

impl Stats {
    pub fn from_vocabulary(vocabulary: &[Vocab]) -> Stats {
        let mut stats = Stats::default();

        for vocab in vocabulary {
            match vocab {
                Vocab::Adjective(_) => stats.adjectives += 1,
                Vocab::Noun(noun) => {
                    match noun.gender {
                        Gender::Masculine => stats.nouns.masculine += 1,
                        Gender::Feminine => stats.nouns.feminine += 1,
                    }
                }
                Vocab::Verb(verb) => {
                    match verb.ending {
                        Ending::Ar => stats.verbs.ar += 1,
                        Ending::Er => stats.verbs.er += 1,
                        Ending::Ir => stats.verbs.ir += 1,
                    }
                    match verb.regularity {
                        Regularity::Regular => stats.verbs.regular += 1,
                        Regularity::Orthographic => stats.verbs.orthographic += 1,
                        Regularity::Irregular => stats.verbs.irregular += 1,
                    }
                }
            }
        }
        stats
    }
}

#[derive(Default)]
pub struct NounCounts {
    pub masculine: usize,
    pub feminine: usize,
}

impl NounCounts {
    pub fn total(&self) -> usize {
        self.masculine + self.feminine
    }
}

#[derive(Default)]
pub struct VerbCounts {
    pub ar: usize,
    pub er: usize,
    pub ir: usize,
    pub regular: usize,
    pub orthographic: usize,
    pub irregular: usize,
}

impl VerbCounts {
    pub fn total(&self) -> usize {
        self.ar + self.er + self.ir
    }
}
