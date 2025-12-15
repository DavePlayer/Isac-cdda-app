mod app;
mod sounds;

use color_eyre::Result;

fn main() -> Result<()> {
    color_eyre::install()?;
    sounds::init_radio()?;
    let mut terminal = ratatui::init();
    let result = app::app::App::default().run(&mut terminal);
    ratatui::restore();
    Ok(result?)
}
