use color_eyre::Result;

impl super::SoundsHandler {
    pub fn default() -> Result<Self> {
        let stream_handle = rodio::OutputStreamBuilder::open_default_stream()?;

        Ok(Self {
            out_stream: stream_handle,
        })
    }
}
