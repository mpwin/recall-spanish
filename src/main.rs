use ratatui::{crossterm, DefaultTerminal, Frame};

fn main() {
    ratatui::run(run);
}

fn run(terminal: &mut DefaultTerminal) {
    loop {
        terminal.draw(render);
        if let Ok(event) = crossterm::event::read() {
            if event.is_key_press() {
                break;
            }
        }
    }
}

fn render(frame: &mut Frame) {
    frame.render_widget("Hello, Ratatui.", frame.area());
}
