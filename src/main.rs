mod app;
mod conjugation;
mod loader;
mod stats;
mod ui;
mod vocab;

use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).expect("path argument is required");
    let vocabulary = loader::load_vocab_from_yaml(Path::new(&path));

    let mut rng = rand::rng();
    let app = app::App::new(vocabulary, &mut rng);

    ratatui::run(|terminal| ui::run(terminal, app, rng));
}
