use rand::{rngs::ThreadRng, RngExt};

use crate::vocab::{Tense, Vocab};

pub struct App {
    vocabulary: Vec<Vocab>,
    current: usize,
    pub tense: Tense,
    reveal: Reveal,
    pub count: usize,
    rng: ThreadRng,
}

impl App {
    pub fn new(vocabulary: Vec<Vocab>) -> App {
        let mut rng = rand::rng();
        let current = rng.random_range(0..vocabulary.len());
        let tense = Tense::ALL[rng.random_range(0..Tense::ALL.len())];

        App {
            vocabulary,
            current,
            tense,
            reveal: Reveal::Nothing,
            count: 1,
            rng,
        }
    }

    pub fn update(mut app: App, command: Command) -> Step {
        match command {
            Command::NextVocab => {
                let next = app.rng.random_range(0..app.vocabulary.len() - 1);
                let tense = Tense::ALL[app.rng.random_range(0..Tense::ALL.len())];
                app = App::next_vocab(app, next, tense);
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
        &self.vocabulary[self.current]
    }

    fn has_current_conjugation(&self) -> bool {
        self.current_vocab()
            .as_verb()
            .is_some_and(|verb| verb.has_conjugation(self.tense))
    }

    fn next_vocab(mut app: App, next: usize, tense: Tense) -> App {
        app.current = if next >= app.current { next + 1 } else { next };
        app.reveal = Reveal::Nothing;
        app.count += 1;
        if app.current_vocab().is_verb() {
            app.tense = tense;
        }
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

    pub fn revealed_conjugation(&self) -> Option<&[String; 6]> {
        if matches!(self.reveal, Reveal::Conjugation) {
            let verb = self.current_vocab().as_verb()?;
            verb.conjugation(self.tense)
        } else {
            None
        }
    }

    pub fn tense_hint(&self) -> TenseHint {
        if matches!(self.reveal, Reveal::Translation) {
            match self.current_vocab().as_verb() {
                Some(verb) if verb.has_conjugation(self.tense) => TenseHint::Conjugable,
                Some(_) => TenseHint::Visible,
                None => TenseHint::Hidden,
            }
        } else {
            TenseHint::Hidden
        }
    }
}

pub enum Command {
    NextVocab,
    Reveal,
    Quit,
}

#[derive(Clone, Copy)]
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
    Visible,
    Conjugable,
}
