use rand::{Rng, RngExt};

use crate::stats::Stats;
use crate::vocab::{Tense, Vocab};

pub struct App {
    vocabulary: Vec<Vocab>,
    current: Card,
    reveal: Reveal,
    pub count: usize,
    help: Help,
    pub stats: Stats,
    pub mode: Mode,
}

impl App {
    pub fn new(vocabulary: Vec<Vocab>, rng: &mut impl Rng) -> App {
        let index = App::random_index(vocabulary.len(), None, rng);
        let tense = App::random_tense(rng);
        let current = Card::select(&vocabulary, index, tense);
        let stats = Stats::from_vocabulary(&vocabulary);

        App {
            vocabulary,
            current,
            reveal: Reveal::Nothing,
            count: 1,
            help: Help::Hidden,
            stats,
            mode: Mode::Recall,
        }
    }

    pub fn update(mut app: App, command: Command, rng: &mut impl Rng) -> Step {
        match command {
            Command::NextCard => {
                let index = App::random_index(app.vocabulary.len(), Some(app.current.index()), rng);
                let tense = App::random_tense(rng);
                app = App::next_card(app, index, tense);
                Step::Continue(app)
            }
            Command::Reveal => {
                app.reveal = App::next_reveal(app.reveal, app.has_current_conjugation());
                Step::Continue(app)
            }
            Command::ToggleHelp => {
                app.help = App::toggle_help(app.help);
                Step::Continue(app)
            }
            Command::ToggleMode => {
                app.mode = App::toggle_mode(app.mode);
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

    fn next_card(mut app: App, index: usize, tense: Tense) -> App {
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

    fn toggle_help(help: Help) -> Help {
        match help {
            Help::Hidden => Help::Visible,
            Help::Visible => Help::Hidden,
        }
    }

    fn toggle_mode(mode: Mode) -> Mode {
        match mode {
            Mode::Recall => Mode::Stats,
            Mode::Stats => Mode::Recall,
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

    pub fn help_visible(&self) -> bool {
        matches!(self.help, Help::Visible)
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

#[derive(Debug, PartialEq)]
pub enum Command {
    NextCard,
    Reveal,
    ToggleHelp,
    ToggleMode,
    Quit,
}

#[derive(Debug, PartialEq)]
enum Help {
    Hidden,
    Visible,
}

#[derive(Debug, PartialEq)]
pub enum Mode {
    Recall,
    Stats,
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

    #[test]
    fn toggle_help_flips_between_hidden_and_visible() {
        assert_eq!(App::toggle_help(Help::Hidden), Help::Visible);
        assert_eq!(App::toggle_help(Help::Visible), Help::Hidden);
    }

    #[test]
    fn toggle_mode_flips_between_recall_and_stats() {
        assert_eq!(App::toggle_mode(Mode::Recall), Mode::Stats);
        assert_eq!(App::toggle_mode(Mode::Stats), Mode::Recall);
    }
}
