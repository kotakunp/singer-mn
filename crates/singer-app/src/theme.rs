use gpui::{Rgba, rgb};

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg_base: Rgba,
    pub bg_panel: Rgba,
    pub bg_raised: Rgba,
    pub border: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    #[allow(dead_code)]
    pub accent: Rgba,
    #[allow(dead_code)]
    pub note_fill: Rgba,
    #[allow(dead_code)]
    pub lyric_fill: Rgba,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg_base: rgb(0x1B1D21),
            bg_panel: rgb(0x22252B),
            bg_raised: rgb(0x2A2E36),
            border: rgb(0x3A3F49),
            text: rgb(0xD6D8DE),
            text_muted: rgb(0x8B909A),
            accent: rgb(0x3DC7C7),
            note_fill: rgb(0x4A5568),
            lyric_fill: rgb(0x2F3B48),
        }
    }
}
