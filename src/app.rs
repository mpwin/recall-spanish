use rand::{Rng, RngExt};

use crate::vocab::{Tense, Vocab};

pub struct App {
    vocabulary: Vec<Vocab>,
    current: Card,
    reveal: Reveal,
    pub count: usize,
}

impl App {
    pub fn new(vocabulary: Vec<Vocab>, rng: &mut impl Rng) -> App {
        let index = App::random_index(vocabulary.len(), None, rng);
        let tense = App::random_tense(rng);
        let current = Card::select(&vocabulary, index, tense);

        App {
            vocabulary,
            current,
            reveal: Reveal::Nothing,
            count: 1,
        }
    }

    pub fn update(mut app: App, command: Command, rng: &mut impl Rng) -> Step {
        match command {
            Command::NextVocab => {
                let index = App::random_index(app.vocabulary.len(), Some(app.current.index()), rng);
                let tense = App::random_tense(rng);
                app = App::next_vocab(app, index, tense);
                Step::Continue(app)
            }
            Command::Reveal => {
                app.reveal = App::next_reveal(app.reveal, app.has_current_conjugation());
                Step::Continue(app)
            }
            Command::Quit => Step::Quit,
        }
    }

    pub fn current_vocab(&self) -> &Vocab {
        &self.vocabulary[self.current.index()]
    }

    fn has_current_conjugation(&self) -> bool {
        match self.current {
            Card::Tensed { index, tense } => {
                self.vocabulary[index]
                    .as_verb()
                    .is_some_and(|verb| verb.has_conjugation(tense))
            }
            Card::Untensed { .. } => false,
        }
    }

    fn next_vocab(mut app: App, index: usize, tense: Tense) -> App {
        app.current = Card::select(&app.vocabulary, index, tense);
        app.reveal = Reveal::Nothing;
        app.count += 1;
        app
    }

    fn next_reveal(reveal: Reveal, has_conjugation: bool) -> Reveal {
        match reveal {
            Reveal::Nothing => Reveal::Translation,
            Reveal::Translation => {
                if has_conjugation {
                    Reveal::Conjugation
                } else {
                    Reveal::Translation
                }
            }
            Reveal::Conjugation => Reveal::Conjugation,
        }
    }

    pub fn revealed_translation(&self) -> bool {
        match self.reveal {
            Reveal::Nothing => false,
            Reveal::Translation => true,
            Reveal::Conjugation => true,
        }
    }

    pub fn revealed_conjugation(&self) -> Option<(Tense, &[String; 6])> {
        if matches!(self.reveal, Reveal::Conjugation) {
            match self.current {
                Card::Tensed { index, tense } => {
                    let forms = self.vocabulary[index].as_verb()?.conjugation(tense)?;
                    Some((tense, forms))
                }
                Card::Untensed { .. } => None,
            }
        } else {
            None
        }
    }

    pub fn tense_hint(&self) -> TenseHint {
        if matches!(self.reveal, Reveal::Translation) {
            match self.current {
                Card::Tensed { index, tense } => {
                    if self.vocabulary[index]
                        .as_verb()
                        .is_some_and(|verb| verb.has_conjugation(tense))
                    {
                        TenseHint::Conjugable(tense)
                    } else {
                        TenseHint::Visible(tense)
                    }
                }
                Card::Untensed { .. } => TenseHint::Hidden,
            }
        } else {
            TenseHint::Hidden
        }
    }

    fn random_index(len: usize, exclude: Option<usize>, rng: &mut impl Rng) -> usize {
        match exclude {
            Some(exclude) => {
                let index = rng.random_range(..len - 1);
                if index >= exclude { index + 1 } else { index }
            }
            None => {
                rng.random_range(..len)
            }
        }
    }

    fn random_tense(rng: &mut impl Rng) -> Tense {
        Tense::ALL[rng.random_range(..Tense::ALL.len())]
    }
}

enum Card {
    Tensed { index: usize, tense: Tense },
    Untensed { index: usize },
}

impl Card {
    fn index(&self) -> usize {
        match *self {
            Card::Tensed { index, .. } | Card::Untensed { index } => index,
        }
    }

    fn select(vocabulary: &[Vocab], index: usize, tense: Tense) -> Card {
        if vocabulary[index].is_verb() {
            Card::Tensed { index, tense }
        } else {
            Card::Untensed { index }
        }
    }
}

pub enum Command {
    NextVocab,
    Reveal,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reveal {
    Nothing,
    Translation,
    Conjugation,
}

pub enum Step {
    Continue(App),
    Quit,
}

pub enum TenseHint {
    Hidden,
    Visible(Tense),
    Conjugable(Tense),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_reveal_shows_the_translation() {
        assert_eq!(App::next_reveal(Reveal::Nothing, true), Reveal::Translation);
        assert_eq!(App::next_reveal(Reveal::Nothing, false), Reveal::Translation);
    }

    #[test]
    fn second_reveal_shows_the_conjugation_if_present() {
        assert_eq!(App::next_reveal(Reveal::Translation, true), Reveal::Conjugation);
        assert_eq!(App::next_reveal(Reveal::Translation, false), Reveal::Translation);
    }
}
