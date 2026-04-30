use ratatui::{crossterm, DefaultTerminal, Frame};

struct App {
    active: bool,
    vocabulary: Vec<Vocab>,
}

impl App {
    fn new(vocabulary: Vec<Vocab>) -> App {
        App {
            active: true,
            vocabulary,
        }
    }

    fn handle_event(&mut self, event: crossterm::event::Event) {
        if event.is_key_press() {
            self.active = false;
        }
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

fn run(terminal: &mut DefaultTerminal) {
    let vocabulary = vec![
        Vocab::Adjective(Word { text: "adj".into(), translation: "adj trans".into() }),
        Vocab::Noun(Word { text: "noun".into(), translation: "noun trans".into() }),
        Vocab::Verb(Word { text: "verb".into(), translation: "verb trans".into() }),
    ];

    let mut app = App::new(vocabulary);

    while app.active {
        terminal.draw(|frame| render(frame, &app));

        if let Ok(event) = crossterm::event::read() {
            app.handle_event(event);
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
    let layout = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints(vec![
            ratatui::layout::Constraint::Length(1),
            ratatui::layout::Constraint::Length(1),
            ratatui::layout::Constraint::Length(1),
        ])
        .split(frame.area());

    frame.render_widget(app.vocabulary[0].word().text.as_str(), layout[0]);
    frame.render_widget(app.vocabulary[1].word().text.as_str(), layout[1]);
    frame.render_widget(app.vocabulary[2].word().text.as_str(), layout[2]);
}
