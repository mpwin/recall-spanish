use crate::vocab::Vocab;

#[derive(Default)]
pub struct Stats {
    pub adjectives: usize,
    pub nouns: usize,
    pub verbs: usize,
}

impl Stats {
    pub fn from_vocabulary(vocabulary: &[Vocab]) -> Stats {
        let mut stats = Stats::default();

        for vocab in vocabulary {
            match vocab {
                Vocab::Adjective(_) => stats.adjectives += 1,
                Vocab::Noun(_) => stats.nouns += 1,
                Vocab::Verb(_) => stats.verbs += 1,
            }
        }
        stats
    }
}
