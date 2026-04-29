use ratatui::{crossterm, DefaultTerminal, Frame};

struct App {
    active: bool,
    data: String,
}

impl App {
    fn new() -> App {
        App {
            active: true,
            data: String::from("Hello, App data."),
        }
    }

    fn handle_event(&mut self, event: crossterm::event::Event) {
        if event.is_key_press() {
            self.active = false;
        }
    }
}

fn main() {
    ratatui::run(run);
}

fn run(terminal: &mut DefaultTerminal) {
    let mut app = App::new();

    while app.active {
        terminal.draw(|frame| render(frame, &app));

        if let Ok(event) = crossterm::event::read() {
            app.handle_event(event);
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
    frame.render_widget(app.data.as_str(), frame.area());
}
