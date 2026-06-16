use rand::{rngs::ThreadRng, RngExt};
use ratatui::crossterm::event;

use crate::vocab::{Tense, Vocab};

pub struct App {
    pub active: bool,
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
            active: true,
            vocabulary,
            current,
            tense,
            reveal: Reveal::Nothing,
            count: 1,
            rng,
        }
    }

    pub fn handle_event(&mut self, event: event::Event) {
        let Some(key) = event.as_key_press_event() else { return; };

        match key.code {
            event::KeyCode::Char('q') => self.active = false,
            event::KeyCode::Down => self.next_vocab(),
            event::KeyCode::Right => self.next_reveal(),
            _ => {}
        }
    }

    pub fn current_vocab(&self) -> &Vocab {
        &self.vocabulary[self.current]
    }

    fn vocab_has_current_conjugation(&self) -> bool {
        self.current_vocab()
            .as_verb()
            .is_some_and(|verb| verb.has_conjugation(self.tense))
    }

    fn next_reveal(&mut self) {
        self.reveal = match self.reveal {
            Reveal::Nothing => Reveal::Translation,
            Reveal::Translation => {
                if self.vocab_has_current_conjugation() {
                    Reveal::Conjugation
                } else {
                    Reveal::Translation
                }
            },
            Reveal::Conjugation => Reveal::Conjugation,
        };
    }

    fn next_vocab(&mut self) {
        let next = self.rng.random_range(0..self.vocabulary.len() - 1);
        self.current = if next >= self.current { next + 1 } else { next };
        self.reveal = Reveal::Nothing;
        self.count += 1;

        if self.current_vocab().is_verb() {
            self.tense = Tense::ALL[self.rng.random_range(0..Tense::ALL.len())];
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

enum Reveal {
    Nothing,
    Translation,
    Conjugation,
}

pub enum TenseHint {
    Hidden,
    Visible,
    Conjugable,
}
