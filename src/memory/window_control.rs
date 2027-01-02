#[derive(Copy, Clone, Debug)]
pub struct WindowControl {
    pub win0_enabled: bool,
    pub win1_enabled: bool,

    pub win0_mask: u8,
    pub win1_mask: u8,
    pub win_out_mask: u8,
    pub win_sprite_mask: u8,
    pub win0_left: u8,
    pub win0_right: u8,
    pub win0_bottom: u8,
    pub win0_top: u8,
    pub win1_left: u8,
    pub win1_right: u8,
    pub win1_bottom: u8,
    pub win1_top: u8,
}

impl WindowControl{
    pub fn new() -> WindowControl{
        WindowControl{
            win0_enabled: false,
            win1_enabled: false,
            win0_mask: 0,
            win1_mask: 0,
            win_out_mask: 0xFF,
            win_sprite_mask: 0,
            win0_left: 0,
            win0_right: 0,
            win0_bottom: 0,
            win0_top: 0,
            win1_left: 0,
            win1_right: 0,
            win1_bottom: 0,
            win1_top: 0,
        }
    }
}