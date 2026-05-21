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
    revealed: bool,
    count: usize,
    rng: ThreadRng,
}

impl App {
    fn new(vocabulary: Vec<Vocab>) -> App {
        let mut rng = rand::rng();
        let current = rng.random_range(0..vocabulary.len());

        App {
            active: true,
            vocabulary,
            current,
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
            event::KeyCode::Right => self.reveal(),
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
    }

    fn reveal(&mut self) {
        self.revealed = true;
    }
}

struct Word {
    text: String,
    translation: String,
}

enum Vocab {
    Adjective(Word),
    Noun(Word),
    Verb(Word),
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
            Vocab::Noun(word) => word,
            Vocab::Verb(word) => word,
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

            for entry in entries.as_vec().unwrap() {
                let word = Word {
                    text: entry["es"].as_str().unwrap().to_string(),
                    translation: entry["en"].as_str().unwrap().to_string(),
                };

                match category {
                    "Adjectives" => vocab.push(Vocab::Adjective(word)),
                    "Nouns" => vocab.push(Vocab::Noun(word)),
                    "Verbs" => vocab.push(Vocab::Verb(word)),
                    _ => {}
                }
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
        format!("{} | {}", word.translation, word.text)
    } else {
        word.translation.clone()
    };

    let [card_vert, counter_vert] = Layout::vertical([Constraint::Length(3), Constraint::Length(1)])
        .flex(Flex::Center)
        .areas(frame.area());
    let [card_area] = Layout::horizontal([Constraint::Length(50)])
        .flex(Flex::Center)
        .areas(card_vert);
    let [counter_area] = Layout::horizontal([Constraint::Length(50)])
        .flex(Flex::Center)
        .areas(counter_vert);

    let card_block = Block::bordered()
        .title(Line::from(format!(" {} ", category)).centered())
        .padding(Padding::left(1));
    let card_text = Paragraph::new(word_text).block(card_block);
    frame.render_widget(card_text, card_area);

    let counter = Paragraph::new(format!("{}", app.count))
        .alignment(Alignment::Right)
        .block(Block::new().padding(Padding::right(1)));
    frame.render_widget(counter, counter_area);
}
