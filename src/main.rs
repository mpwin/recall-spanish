use std::fs;
use std::path::Path;

use rand::{rngs::ThreadRng, RngExt};
use ratatui::{crossterm, DefaultTerminal, Frame};
use saphyr::{LoadableYamlNode, Yaml};

struct App {
    active: bool,
    vocabulary: Vec<Vocab>,
    current: usize,
    revealed: bool,
    rng: ThreadRng,
}

impl App {
    fn new(vocabulary: Vec<Vocab>) -> App {
        App {
            active: true,
            vocabulary,
            current: 0,
            revealed: false,
            rng: rand::rng(),
        }
    }

    fn handle_event(&mut self, event: crossterm::event::Event) {
        let Some(key) = event.as_key_press_event() else { return; };

        match key.code {
            crossterm::event::KeyCode::Char('q') => self.active = false,
            crossterm::event::KeyCode::Down => self.next_vocab(),
            crossterm::event::KeyCode::Right => self.reveal(),
            _ => {}
        }
    }

    fn current_vocab(&self) -> &Vocab {
        &self.vocabulary[self.current]
    }

    fn next_vocab(&mut self) {
        self.current = self.rng.random_range(0..self.vocabulary.len());
        self.revealed = false;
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
    fn word(&self) -> &Word {
        match self {
            Vocab::Adjective(word) => word,
            Vocab::Noun(word) => word,
            Vocab::Verb(word) => word,
        }
    }
}

fn main() {
    ratatui::run(run);
}

fn load_vocab_from_yaml(path: &Path) -> Vec<Vocab> {
    let source = fs::read_to_string(path).unwrap();
    let yaml_docs = Yaml::load_from_str(&source).unwrap();

    let doc = &yaml_docs[0];
    // let adjectives = &doc[0]["Adjectives"];
    let nouns = &doc[0]["Nouns"];
    let verbs = &doc[1]["Verbs"];

    let mut vocab = Vec::new();

    // for entry in adjectives.as_vec().unwrap() {
    //     let es = entry["es"].as_str().unwrap();
    //     let en = entry["en"].as_str().unwrap();
    //     vocab.push(Vocab::Adjective(Word { text: es.to_string(), translation: en.to_string() }));
    // }
    for entry in nouns.as_vec().unwrap() {
        let es = entry["es"].as_str().unwrap();
        let en = entry["en"].as_str().unwrap();
        vocab.push(Vocab::Noun(Word { text: es.to_string(), translation: en.to_string() }));
    }
    for entry in verbs.as_vec().unwrap() {
        let es = entry["es"].as_str().unwrap();
        let en = entry["en"].as_str().unwrap();
        vocab.push(Vocab::Verb(Word { text: es.to_string(), translation: en.to_string() }));
    }

    vocab
}

fn run(terminal: &mut DefaultTerminal) {
    let vocabulary = load_vocab_from_yaml(Path::new("Spanish.yaml"));
    let mut app = App::new(vocabulary);

    while app.active {
        terminal.draw(|frame| render(frame, &app));

        if let Ok(event) = crossterm::event::read() {
            app.handle_event(event);
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
    let word = app.current_vocab().word();
    let text = if app.revealed {
        format!("{} | {}", word.translation, word.text)
    } else {
        word.translation.clone()
    };

    let [vertical] = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Length(3)])
        .flex(ratatui::layout::Flex::Center)
        .areas(frame.area());
    let [box_area] = ratatui::layout::Layout::horizontal([ratatui::layout::Constraint::Length(50)])
        .flex(ratatui::layout::Flex::Center)
        .areas(vertical);

    let paragraph = ratatui::widgets::Paragraph::new(text)
        .block(ratatui::widgets::Block::bordered().padding(ratatui::widgets::Padding::left(1)));

    frame.render_widget(paragraph, box_area);
}
