#[derive(Copy, Clone)]
pub struct BlendControl {
    pub bg_source_enabled: [bool; 4],
    pub sprite_source_enabled: bool,
    pub backdrop_source_enabled: bool,
    pub blend_mode: BlendMode,
    pub bg_target_enabled: [bool; 4],
    pub sprite_target_enabled: bool,
    pub backdrop_target_enabled: bool,
}

impl BlendControl{
    pub fn new() -> BlendControl{
        BlendControl{
            bg_source_enabled: [false; 4],
            sprite_source_enabled: false,
            backdrop_source_enabled: false,
            blend_mode: BlendMode::None,
            bg_target_enabled: [false; 4],
            sprite_target_enabled: false,
            backdrop_target_enabled: false,
        }
    }
}

#[derive(Copy, Clone)]
pub enum BlendMode{
    None,
    AlphaBlend,
    Lighten,
    Darken,
}