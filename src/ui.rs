use ratatui::{
    crossterm::event::{self, KeyCode, KeyEvent},
    layout::{Alignment, Constraint, Flex, Layout},
    text::{Line, Text},
    widgets::{Block, Padding, Paragraph},
    DefaultTerminal,
    Frame,
};
use rand::Rng;

use crate::app::{App, Command, Step, TenseHint};

pub fn run(terminal: &mut DefaultTerminal, mut app: App, mut rng: impl Rng) {
    loop {
        let _ = terminal.draw(|frame| render(frame, &app));

        if let Ok(event) = event::read() {
            if let Some(command) = event.as_key_press_event().and_then(command_from_key) {
                match App::update(app, command, &mut rng) {
                    Step::Continue(next) => app = next,
                    Step::Quit => break,
                }
            }
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
    let vocab = app.current_vocab();
    let category = vocab.category();
    let word = vocab.word();

    let word_text = if app.revealed_translation() {
        format!("{} | {}", word.english(), word.spanish())
    } else {
        format!("{}", word.english())
    };

    let [left_column, main_column, _right_column] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(50),
        Constraint::Fill(1),
    ])
    .areas(frame.area());

    let [_top, middle, bottom] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(4),
        Constraint::Fill(1),
    ])
    .spacing(1)
    .areas(main_column);

    let [card_vert, card_bottom_vert] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .flex(Flex::Center)
    .areas(middle);

    let [card_area] = Layout::horizontal([
        Constraint::Length(50),
    ])
    .flex(Flex::Center)
    .areas(card_vert);

    let [tense_area, counter_area] = Layout::horizontal([
        Constraint::Length(25),
        Constraint::Length(25),
    ])
    .flex(Flex::Center)
    .areas(card_bottom_vert);

    let card_block = Block::bordered()
        .title(Line::from(format!(" {} ", category)).centered())
        .padding(Padding::left(1));
    let card_text = Paragraph::new(word_text).block(card_block);
    frame.render_widget(card_text, card_area);

    let tense_text = match app.tense_hint() {
        TenseHint::Hidden => None,
        TenseHint::Visible(tense) => Some(format!(" {} ", tense.label())),
        TenseHint::Conjugable(tense) => Some(format!(" {} ->", tense.label())),
    };
    if let Some(text) = tense_text {
        frame.render_widget(Line::from(text), tense_area);
    }

    let counter = Paragraph::new(format!("{}", app.count))
        .alignment(Alignment::Right)
        .block(Block::new().padding(Padding::right(1)));
    frame.render_widget(counter, counter_area);

    if let Some((tense, conj)) = app.revealed_conjugation() {
        let conj_forms: Vec<Line> = conj.iter().cloned().map(Line::from).collect();

        let [conj_vert] = Layout::vertical([
            Constraint::Length(8),
        ])
        .areas(bottom);
        let [conj_area] = Layout::horizontal([
            Constraint::Length(50),
        ])
        .flex(Flex::Center)
        .areas(conj_vert);

        let conj_block = Block::bordered()
            .title(Line::from(format!(" {} ", tense.label())).centered())
            .padding(Padding::left(1));
        let conj_text = Paragraph::new(Text::from(conj_forms)).block(conj_block);
        frame.render_widget(conj_text, conj_area);
    }

    let help_lines = if app.help_visible() {
        vec![
            Line::from("↓ : next word"),
            Line::from("→ : reveal translation/conjugation"),
            Line::from("q : quit"),
            Line::from("h : hide hotkeys"),
        ]
    } else {
        vec![
            Line::from("h : show hotkeys"),
        ]
    };

    let [_, help_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(help_lines.len() as u16),
    ])
    .areas(left_column);

    frame.render_widget(Text::from(help_lines), help_area);
}

pub fn command_from_key(key: KeyEvent) -> Option<Command> {
    match key.code {
        KeyCode::Down => Some(Command::NextCard),
        KeyCode::Right => Some(Command::Reveal),
        KeyCode::Char('h') => Some(Command::ToggleHelp),
        KeyCode::Char('q') => Some(Command::Quit),
        _ => None,
    }
}
