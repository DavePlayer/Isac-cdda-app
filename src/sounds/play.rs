use std::io::Cursor;

use color_eyre::Result;
use rodio::Decoder;

impl super::SoundsHandler {
    pub fn play(&self, sound: &'static [u8]) -> Result<()> {
        let sink = rodio::Sink::connect_new(&self.out_stream.mixer());
        let cursor = Cursor::new(sound);
        let source = Decoder::try_from(cursor)?;

        sink.append(source);

        // modify sound and play it
        sink.set_volume(1.2);
        sink.play();
        sink.detach();

        Ok(())
    }
}
