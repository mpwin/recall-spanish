use rand::{rngs::ThreadRng, RngExt};
use ratatui::crossterm::event;

use crate::vocab::{Tense, Vocab};

pub struct App {
    pub active: bool,
    vocabulary: Vec<Vocab>,
    current: usize,
    pub tense: Tense,
    pub revealed: bool,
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
            revealed: false,
            count: 1,
            rng,
        }
    }

    pub fn handle_event(&mut self, event: event::Event) {
        let Some(key) = event.as_key_press_event() else { return; };

        match key.code {
            event::KeyCode::Char('q') => self.active = false,
            event::KeyCode::Down => self.next_vocab(),
            event::KeyCode::Right => self.revealed = true,
            _ => {}
        }
    }

    pub fn current_vocab(&self) -> &Vocab {
        &self.vocabulary[self.current]
    }

    fn next_vocab(&mut self) {
        let next = self.rng.random_range(0..self.vocabulary.len() - 1);
        self.current = if next >= self.current { next + 1 } else { next };
        self.revealed = false;
        self.count += 1;

        if self.current_vocab().category() == "Verb" {
            self.tense = Tense::ALL[self.rng.random_range(0..Tense::ALL.len())];
        }
    }
}
