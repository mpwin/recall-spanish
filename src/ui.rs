use ratatui::{
    crossterm::event::{self, KeyCode, KeyEvent},
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    text::{Line, Text},
    widgets::{Block, Cell, Padding, Paragraph, Row, Table},
    DefaultTerminal,
    Frame,
};
use rand::Rng;

use crate::app::{App, Command, Mode, Step, TenseHint};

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

fn command_from_key(key: KeyEvent) -> Option<Command> {
    match key.code {
        KeyCode::Down => Some(Command::NextCard),
        KeyCode::Right => Some(Command::Reveal),
        KeyCode::Char('h') => Some(Command::ToggleHelp),
        KeyCode::Char('s') => Some(Command::ToggleMode),
        KeyCode::Char('q') => Some(Command::Quit),
        _ => None,
    }
}

fn render(frame: &mut Frame, app: &App) {
    let root = canvas(frame.area());

    match app.mode {
        Mode::Recall => render_recall_mode(frame, app, root),
        Mode::Stats => render_stats_mode(frame, app, root),
    }
}

fn canvas(area: Rect) -> Rect {
    let [area] = Layout::horizontal([Constraint::Length(80)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(24)])
        .flex(Flex::Center)
        .areas(area);
    area
}

fn render_recall_mode(frame: &mut Frame, app: &App, root: Rect) {
    let [_, card, card_footer, conjugation, help] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Length(5),
        Constraint::Length(5),
    ])
    .areas(root);

    render_card(frame, app, card);
    render_card_footer(frame, app, card_footer);
    render_conjugation(frame, app, conjugation);
    render_help(frame, app, help);
}

fn render_card(frame: &mut Frame, app: &App, area: Rect) {
    let vocab = app.current_vocab();
    let category = vocab.category();
    let word = vocab.word();

    let card_text = if app.revealed_translation() {
        format!("{} | {}", word.english(), word.spanish())
    } else {
        word.english().to_string()
    };

    let [card_area] = Layout::horizontal([
        Constraint::Length(50),
    ])
    .flex(Flex::Center)
    .areas(area);

    let block = Block::bordered()
        .title(Line::from(format!(" {} ", category)).centered())
        .padding(Padding::left(1));
    let paragraph = Paragraph::new(card_text).block(block);
    frame.render_widget(paragraph, card_area);
}

fn render_card_footer(frame: &mut Frame, app: &App, area: Rect) {
    let [tense_area, count_area] = Layout::horizontal([
        Constraint::Length(25),
        Constraint::Length(25),
    ])
    .flex(Flex::Center)
    .areas(area);

    let tense_text = match app.tense_hint() {
        TenseHint::Hidden => None,
        TenseHint::Visible(tense) => Some(format!(" {} ", tense.label())),
        TenseHint::Conjugable(tense) => Some(format!(" {} →", tense.label())),
    };
    if let Some(text) = tense_text {
        frame.render_widget(Line::from(text), tense_area);
    }

    let count = Paragraph::new(format!("{} ", app.count))
        .alignment(Alignment::Right);
    frame.render_widget(count, count_area);
}

fn render_conjugation(frame: &mut Frame, app: &App, area: Rect) {
    if let Some((tense, conj)) = app.revealed_conjugation() {
        let [conj_area] = Layout::horizontal([Constraint::Length(50)])
            .flex(Flex::Center)
            .areas(area);

        let block = Block::bordered()
            .title(Line::from(format!(" {} ", tense.label())).centered());
        let inner = block.inner(conj_area);
        frame.render_widget(block, conj_area);

        let [left, right] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Fill(1),
        ])
        .areas(inner);

        let left_forms: Vec<Line> = conj[..3].iter().cloned().map(Line::from).collect();
        let right_forms: Vec<Line> = conj[3..].iter().cloned().map(Line::from).collect();

        let left_padding = Block::new().padding(Padding::left(1));
        frame.render_widget(Paragraph::new(Text::from(left_forms)).block(left_padding), left);
        frame.render_widget(Paragraph::new(Text::from(right_forms)), right);
    }
}

fn render_help(frame: &mut Frame, app: &App, area: Rect) {
    let help_lines = if app.help_visible() {
        vec![
            Line::from("↓ : next word"),
            Line::from("→ : reveal translation/conjugation"),
            Line::from("s : show stats"),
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
    .areas(area);
    frame.render_widget(Text::from(help_lines), help_area);
}

fn render_stats_mode(frame: &mut Frame, app: &App, area: Rect) {
    let [area] = Layout::horizontal([Constraint::Length(30)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(15)])
        .flex(Flex::Center)
        .areas(area);

    let rows = vec![
        stat_row("Adjectives", app.stats.adjectives),
        stat_row("Nouns", app.stats.nouns.total()).top_margin(1),
        stat_row("  Masculine", app.stats.nouns.masculine),
        stat_row("  Feminine", app.stats.nouns.feminine),
        stat_row("Verbs", app.stats.verbs.total()).top_margin(1),
        stat_row("  -ar", app.stats.verbs.ar),
        stat_row("  -er", app.stats.verbs.er),
        stat_row("  -ir", app.stats.verbs.ir),
        stat_row("  Regular", app.stats.verbs.regular),
        stat_row("  Orthographic", app.stats.verbs.orthographic),
        stat_row("  Irregular", app.stats.verbs.irregular),
    ];
    let widths = [Constraint::Fill(1), Constraint::Length(5)];
    let block = Block::bordered()
        .title(Line::from(" Vocabulary ").centered())
        .padding(Padding::horizontal(1));

    frame.render_widget(Table::new(rows, widths).block(block), area);
}

fn stat_row(label: &'static str, count: usize) -> Row<'static> {
    Row::new([
        Cell::from(label),
        Cell::from(Line::from(count.to_string()).alignment(Alignment::Right)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::crossterm::event::KeyModifiers;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn keys_are_mapped_to_commands() {
        assert_eq!(command_from_key(key(KeyCode::Down)), Some(Command::NextCard));
        assert_eq!(command_from_key(key(KeyCode::Right)), Some(Command::Reveal));
        assert_eq!(command_from_key(key(KeyCode::Char('h'))), Some(Command::ToggleHelp));
        assert_eq!(command_from_key(key(KeyCode::Char('q'))), Some(Command::Quit));
    }
}
