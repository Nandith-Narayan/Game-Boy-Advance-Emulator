mod mode_4;
mod mode_5;
mod mode_3;
mod sprites;
mod mode_0;

use std::sync::{Arc, Mutex, RwLock};
use crate::memory::background_control::BackgroundControl;
use crate::memory::window_control::WindowControl;

pub struct Renderer{

    // Shared memory references
    vram: Arc<RwLock<[u8; 3*(1<<15)]>>,
    palette_ram: Arc<RwLock<[u8; 1<<10]>>,
    oam: Arc<RwLock<[u8; 1<<10]>>,
    frame_buffer: Arc<Mutex<Vec<u32>>>,


    // IO regs
    lcd_bg_mode: u8,
    frame_select: bool,
    sprite_mapping_mode: bool,
    bg_enabled: [bool; 4],
    sprites_enabled: bool,

    vertical_count: u8,

    bg_control: [crate::memory::background_control::BackgroundControl; 4],
    bg_scroll_regs: [u16; 8],

    win_control: WindowControl,

    // Internal buffers
    sprite_pixel_buffer: Vec<u32>,
    sprite_priority_buffer: Vec<usize>
}

impl Renderer {
    pub fn init(vram: Arc<RwLock<[u8; 3*(1<<15)]>>, palette_ram: Arc<RwLock<[u8; 1<<10]>>, oam: Arc<RwLock<[u8; 1<<10]>>, frame_buffer: Arc<Mutex<Vec<u32>>>) -> Renderer{

        Renderer{
            vram,
            palette_ram,
            oam,
            frame_buffer,

            lcd_bg_mode: 0,
            frame_select: false,
            sprite_mapping_mode: false,
            bg_enabled: [false; 4],
            sprites_enabled: false,

            vertical_count: 0,

            bg_control: [BackgroundControl::new(),
                BackgroundControl::new(),
                BackgroundControl::new(),
                BackgroundControl::new()],
            bg_scroll_regs: [0; 8],

            win_control: WindowControl::new(),

            sprite_pixel_buffer: vec![0; 240],
            sprite_priority_buffer: vec![0; 240],
        }
    }

    pub fn render(&mut self){
        if self.sprites_enabled{
            self.render_sprites();
        }

        match self.lcd_bg_mode{
            0 => {self.render_mode_0_scanline_new();},
            1 => {self.render_mode_0_scanline();},

            3 => {self.render_mode_3_scanline();},
            4 => {self.render_mode_4_scanline();},
            5 => {self.render_mode_5_scanline();},
            _ => {}
        }
    }

    pub fn update(&mut self,
                  lcd_bg_mode: u8,
                  frame_select: bool,
                  sprite_mapping_mode: bool,
                  bg_enabled: [bool; 4],
                  sprites_enabled: bool,
                  vertical_count: u8,
                  bg_control: [BackgroundControl; 4],
                  bg_scroll_regs: [u16; 8],
                  win_control: WindowControl){

        self.lcd_bg_mode = lcd_bg_mode;
        self.frame_select = frame_select;
        self.sprite_mapping_mode = sprite_mapping_mode;
        self.bg_enabled = bg_enabled;
        self.sprites_enabled = sprites_enabled;
        self.vertical_count = vertical_count;
        self.bg_control = bg_control.clone();
        self.bg_scroll_regs = bg_scroll_regs;
        self.win_control = win_control;
    }
}


#[macro_export] macro_rules! pixel_to_argb {
    ($p:ident) => {
        ((($p & 0b011111) as u32) << 19)
        | (((($p>>5) & 0b011111) as u32) << 11)
        | (((($p>>10) & 0b011111) as u32) << 3)
        | 0xFF000000
    };
}