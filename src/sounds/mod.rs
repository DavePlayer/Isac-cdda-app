use color_eyre::Result;
use std::sync::OnceLock;

mod init;
mod play;
pub mod sounds_bytes;

static RADIO: OnceLock<SoundsHandler> = OnceLock::new();

pub fn init_radio() -> Result<()> {
    let handler = SoundsHandler::default()?; // patrz niżej: zmień nazwę metody
    let _ = RADIO.set(handler); // ignoruj jeśli już ustawione
    Ok(())
}

pub fn radio() -> &'static SoundsHandler {
    RADIO
        .get()
        .expect("RADIO not initialized. Call init_radio() in main.")
}

pub struct SoundsHandler {
    out_stream: rodio::OutputStream,
}
