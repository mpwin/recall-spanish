use std::fs;
use std::path::Path;

use rand::{rngs::ThreadRng, RngExt};
use ratatui::{
    crossterm::event,
    layout::{Alignment, Constraint, Flex, Layout},
    text::{Line},
    widgets::{Block, Padding, Paragraph},
    DefaultTerminal,
    Frame,
};
use saphyr::{LoadableYamlNode, Yaml};

struct App {
    active: bool,
    vocabulary: Vec<Vocab>,
    current: usize,
    tense: Tense,
    revealed: bool,
    count: usize,
    rng: ThreadRng,
}

impl App {
    fn new(vocabulary: Vec<Vocab>) -> App {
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

    fn handle_event(&mut self, event: event::Event) {
        let Some(key) = event.as_key_press_event() else { return; };

        match key.code {
            event::KeyCode::Char('q') => self.active = false,
            event::KeyCode::Down => self.next_vocab(),
            event::KeyCode::Right => self.revealed = true,
            _ => {}
        }
    }

    fn current_vocab(&self) -> &Vocab {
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

struct Word {
    spanish: String,
    english: String,
}

impl Word {
    fn from_yaml(entry: &Yaml) -> Word {
        Word {
            spanish: entry["es"].as_str().unwrap().to_string(),
            english: entry["en"].as_str().unwrap().to_string(),
        }
    }
}

#[derive(Clone, Copy)]
enum Ending {
    Ar,
    Er,
    Ir,
}

#[derive(Clone, Copy)]
enum Gender {
    Masculine,
    Feminine,
}

enum Regularity {
    Regular,
    Orthographic,
    Irregular,
}

#[derive(Clone, Copy)]
enum Tense {
    Future,
    Imperfect,
    Present,
    Preterite,
}

impl Tense {
    const ALL: [Tense; 4] = [
        Tense::Future,
        Tense::Imperfect,
        Tense::Present,
        Tense::Preterite,
    ];

    fn label(&self) -> &str {
        match self {
            Tense::Future => "Future",
            Tense::Imperfect => "Imperfect",
            Tense::Present => "Present",
            Tense::Preterite => "Preterite",
        }
    }
}

struct Noun {
    word: Word,
    gender: Gender,
}

struct Verb {
    word: Word,
    ending: Ending,
    regularity: Regularity,
}

enum Vocab {
    Adjective(Word),
    Noun(Noun),
    Verb(Verb),
}

impl Vocab {
    fn category(&self) -> &str {
        match self {
            Vocab::Adjective(_) => "Adjective",
            Vocab::Noun(_) => "Noun",
            Vocab::Verb(_) => "Verb",
        }
    }

    fn word(&self) -> &Word {
        match self {
            Vocab::Adjective(word) => word,
            Vocab::Noun(noun) => &noun.word,
            Vocab::Verb(verb) => &verb.word,
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("path argument is required");
    let vocabulary = load_vocab_from_yaml(Path::new(&path));
    let mut app = App::new(vocabulary);

    ratatui::run(|terminal| run(terminal, &mut app));
}

fn load_vocab_from_yaml(path: &Path) -> Vec<Vocab> {
    let source = fs::read_to_string(path).unwrap();
    let yaml_docs = Yaml::load_from_str(&source).unwrap();
    let doc = &yaml_docs[0];
    let mut vocab = Vec::new();

    for section in doc.as_vec().unwrap() {
        for (key, entries) in section.as_mapping().unwrap() {
            let category = key.as_str().unwrap();

            match category {
                "Adjectives" => {
                    for entry in entries.as_vec().unwrap() {
                        vocab.push(Vocab::Adjective(Word::from_yaml(entry)));
                    }
                }
                "Nouns" => {
                    for gender_group in entries.as_vec().unwrap() {
                        for (gender_key, gender_entries) in gender_group.as_mapping().unwrap() {
                            let gender = match gender_key.as_str().unwrap() {
                                "Masculine" => Gender::Masculine,
                                "Feminine" => Gender::Feminine,
                                _ => continue,
                            };
                            for entry in gender_entries.as_vec().unwrap() {
                                vocab.push(Vocab::Noun(Noun {
                                    word: Word::from_yaml(entry),
                                    gender
                                }));
                            }
                        }
                    }
                }
                "Verbs" => {
                    for ending_group in entries.as_vec().unwrap() {
                        for (ending_key, ending_entries) in ending_group.as_mapping().unwrap() {
                            let ending = match ending_key.as_str().unwrap() {
                                "ar" => Ending::Ar,
                                "er" => Ending::Er,
                                "ir" => Ending::Ir,
                                _ => continue,
                            };
                            for entry in ending_entries.as_vec().unwrap() {
                                let regularity = match entry.as_mapping_get("reg").and_then(Yaml::as_str) {
                                    Some("orthographic") => Regularity::Orthographic,
                                    Some("irregular") => Regularity::Irregular,
                                    _ => Regularity::Regular,
                                };
                                vocab.push(Vocab::Verb(Verb {
                                    word: Word::from_yaml(entry),
                                    ending,
                                    regularity,
                                }));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    vocab
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) {
    while app.active {
        let _ = terminal.draw(|frame| render(frame, app));

        if let Ok(event) = event::read() {
            app.handle_event(event);
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
    let vocab = app.current_vocab();
    let category = vocab.category();
    let word = vocab.word();

    let word_text = if app.revealed {
        format!("{} | {}", word.english, word.spanish)
    } else {
        word.english.clone()
    };

    let [card_vert, bottom_vert] = Layout::vertical([Constraint::Length(3), Constraint::Length(1)])
        .flex(Flex::Center)
        .areas(frame.area());
    let [card_area] = Layout::horizontal([Constraint::Length(50)])
        .flex(Flex::Center)
        .areas(card_vert);
    let [tense_area, counter_area] = Layout::horizontal([Constraint::Length(25), Constraint::Length(25)])
        .flex(Flex::Center)
        .areas(bottom_vert);

    let card_block = Block::bordered()
        .title(Line::from(format!(" {} ", category)).centered())
        .padding(Padding::left(1));
    let card_text = Paragraph::new(word_text).block(card_block);
    frame.render_widget(card_text, card_area);

    if category == "Verb" && app.revealed {
        let tense = Paragraph::new(format!(" {}", app.tense.label()));
        frame.render_widget(tense, tense_area);
    }

    let counter = Paragraph::new(format!("{}", app.count))
        .alignment(Alignment::Right)
        .block(Block::new().padding(Padding::right(1)));
    frame.render_widget(counter, counter_area);
}
