use std::collections::VecDeque;
use std::sync::{Arc, RwLock};
use crate::memory::background_control::BackgroundControl;
use crate::memory::dma_transfers::DMATransfer;
use crate::memory::window_control::WindowControl;

mod writes;
mod reads;
mod io_registers;
mod dma_transfers;
mod interrupts;
pub mod background_control;
pub mod blend_control;
pub mod window_control;

pub struct Memory{
    // General Memory
    bios: [u8; 1<<14],
    pub wram_on_board: Vec<u8>,
    pub wram_on_chip: [u8; 1<<15],

    // Display Memory
    pub palette_ram: Arc<RwLock<[u8; 1<<10]>>,
    pub vram: Arc<RwLock<[u8; 3*(1<<15)]>>,
    pub oam: Arc<RwLock<[u8; 1<<10]>>,

    // IO Control Registers
    // LCD Control (0x4000000)
    pub lcd_bg_mode: u8,
    pub frame_select: bool,
    pub sprite_mapping_mode: bool,
    pub bg_enabled: [bool; 4],
    pub sprites_enabled: bool,

    // LCD Status (0x4000004)
    pub v_blank: bool,
    pub h_blank: bool,
    pub v_count_trigger: u8,
    pub v_count_triggered: bool,
    pub enable_v_blank_irq: bool,
    pub enable_h_blank_irq: bool,
    pub enable_v_count_irq: bool,

    // Vertical Counter (0x4000006)
    pub vertical_count: u8,

    // Display Control Registers (0x4000008 to 0x400000F)
    pub bg_control: [BackgroundControl; 4],

    pub bg_scroll_regs: [u16; 8],

    // Window Control Registers
    pub win_control: WindowControl,

    pub dma_source_addr: [u32; 4],
    pub dma_destination_addr: [u32; 4],
    pub dma_control: [u32; 4],

    // Keypad Inputs
    pub keypad: u16,

    // Interrupt Control Registers
    pub interrupt_master_enable: bool,
    pub interrupt_enable: u16,
    pub interrupt_flags: u16,
    pub interrupt_ready: bool,

    // Game Pak
    pub rom: Vec<u8>,
    pub sram: [u8; 1<<16],

    // DMA configs
    pub dma_h_blank_list: VecDeque<DMATransfer>,
    pub dma_v_blank_list: VecDeque<DMATransfer>,
}

pub fn init() -> Memory{
    println!("Initializing Memory...");
    return Memory{
        // General Memory
        bios: [0; 1<<14],
        wram_on_board: vec![0; 1<<18],
        wram_on_chip: [0; 1<<15],

        // Display Memory
        palette_ram: Arc::new(RwLock::new([0; 1<<10])),
        vram: Arc::new(RwLock::new([0; 3*(1<<15)])),
        oam: Arc::new(RwLock::new([0; 1<<10])),

        lcd_bg_mode: 3,
        frame_select: false,
        sprite_mapping_mode: false,
        bg_enabled: [false; 4],
        sprites_enabled: false,

        vertical_count: 0,
        v_blank: false,
        h_blank: false,
        v_count_trigger: 0,
        v_count_triggered: false,
        enable_v_blank_irq: false,
        enable_h_blank_irq: false,
        enable_v_count_irq: false,

        bg_control: [BackgroundControl::new(),
                     BackgroundControl::new(),
                     BackgroundControl::new(),
                     BackgroundControl::new()],
        bg_scroll_regs: [0; 8],

        win_control: WindowControl::new(),

        dma_source_addr: [0; 4],
        dma_destination_addr: [0; 4],
        dma_control: [0; 4],

        keypad: 0xFFFF,

        interrupt_master_enable: false,
        interrupt_enable: 0,
        interrupt_flags: 0,
        interrupt_ready: false,

        // Game Pak Memory
        rom: vec![0; 3*(1<<25)],
        sram: [0; 1<<16],

        dma_h_blank_list: VecDeque::new(),
        dma_v_blank_list: VecDeque::new(),
    };
}

impl Memory{
    pub fn load_bios(&mut self, rom_file: String) {
        println!("Loading Open Source BIOS File [{}]", rom_file);
        let data = std::fs::read(rom_file).unwrap();
        for (i,val) in data.iter().enumerate(){
            self.bios[i] = *val;
        }
    }
    pub fn load_rom(&mut self, rom_file: String) {
        println!("Loading Rom File [{}]", rom_file);
        let data = std::fs::read(rom_file).unwrap();
        for (i,val) in data.iter().enumerate(){
            self.rom[i] = *val;
        }
    }
}