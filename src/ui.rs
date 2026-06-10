use ratatui::{
    crossterm::event,
    layout::{Alignment, Constraint, Flex, Layout},
    text::Line,
    widgets::{Block, Padding, Paragraph},
    DefaultTerminal,
    Frame,
};

use crate::app::App;

pub fn run(terminal: &mut DefaultTerminal, app: &mut App) {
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

    let [_top, middle, bottom] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(4),
        Constraint::Fill(1),
    ])
    .spacing(1)
    .areas(frame.area());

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

    if app.revealed && let Some(verb) = vocab.as_verb() {
        let tense = if verb.has_conjugation(app.tense) {
            format!(" {} ->", app.tense.label())
        } else {
            format!(" {}", app.tense.label())
        };
        frame.render_widget(Line::from(tense), tense_area);
    }

    let counter = Paragraph::new(format!("{}", app.count))
        .alignment(Alignment::Right)
        .block(Block::new().padding(Padding::right(1)));
    frame.render_widget(counter, counter_area);

    let [conjugation_vert] = Layout::vertical([
        Constraint::Length(5),
    ])
    .areas(bottom);
    let [conjugation_area] = Layout::horizontal([
        Constraint::Length(50),
    ])
    .flex(Flex::Center)
    .areas(conjugation_vert);

    let conjugation_block = Block::bordered();
    let conjugation_text = Paragraph::new("\n Verb Conjugations").block(conjugation_block);
    frame.render_widget(conjugation_text, conjugation_area);
}
