use std::sync::{mpsc, Arc, Mutex};
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};
use crate::cpu::enums::InterruptType;
use crate::memory::Memory;
use crate::ppu::renderer::Renderer;

pub mod renderer;

pub struct Ppu{

    renderer: Arc<Mutex<Renderer>>,
    tx: Sender<u8>,
    rx_done: Receiver<u8>,

    x: usize,
    sprite_pixel_buffer: Vec<u32>,
    sprite_priority_buffer: Vec<usize>,

    pub frame_buffer: Arc<Mutex<Vec<u32>>>,
    pub frame_done: bool,

    render_times: Vec<Duration>,
}

pub fn init(mem: &mut Memory) -> Ppu{
    let frame_buffer = Arc::new(Mutex::new(vec![0; 240*160]));

    let renderer = Arc::new(
                                       Mutex::new(
                                       Renderer::init(Arc::clone(&mem.vram),
                                                      Arc::clone(&mem.palette_ram),
                                                      Arc::clone(&mem.oam),
                                                      Arc::clone(&frame_buffer))));
    let renderer_handle = Arc::clone(&renderer);

    let (tx, rx) = mpsc::channel::<u8>();
    let (tx_done, rx_done) = mpsc::channel::<u8>();

    thread::spawn(move || {
        loop{
            let val = rx.recv();
            renderer_handle.lock().unwrap().render();
            tx_done.send(10).unwrap();
            //println!("{:?}", val);
        }
    });
    tx.send(10).unwrap();
    return Ppu{
        renderer,
        tx,
        rx_done,

        x: 0,
        sprite_pixel_buffer: vec![0; 240],
        sprite_priority_buffer: vec![0; 240],

        frame_buffer,
        frame_done: false,

        render_times: vec![],
    }
}

impl Ppu {
    pub fn tick_cycle(&mut self, mem: &mut Memory){
        // Scanline start
        if self.x == 0 && mem.vertical_count < 160{
            let start = Instant::now();
            self.rx_done.recv().unwrap();

            // explicit scope for mutex lock
            {
                let renderer = &mut self.renderer.lock().unwrap();
                renderer.update(
                    mem.lcd_bg_mode,
                    mem.frame_select,
                    mem.sprite_mapping_mode,
                    mem.bg_enabled,
                    mem.sprites_enabled,
                    mem.vertical_count,
                    mem.bg_control,
                    mem.bg_scroll_regs,
                );
            }

            self.tx.send(10).unwrap();
            if mem.sprites_enabled {
                //self.render_sprites(mem);
            }
            /*match mem.lcd_bg_mode{
                0 => {self.render_mode_0_scanline(mem);},

                3 => {self.render_mode_3_scanline(mem);},
                4 => {self.render_mode_4_scanline(mem);},
                5 => {self.render_mode_5_scanline(mem);},
                _ => {}
            }*/
            let duration = start.elapsed();
            self.render_times.push(duration);
        }

        // Enter H-Blank
        if self.x == 240{
            mem.h_blank = true;
            if mem.enable_h_blank_irq {
                mem.request_interrupt(InterruptType::HBLANK);
            }
            if mem.dma_h_blank_list.len() > 0{
                let dma_transfer = mem.dma_h_blank_list.pop_front().unwrap();
                dma_transfer.start(mem);
            }
            self.x += 1;
            return;
        }
        // Exit H-Blank
        if self.x >= (240+68){
            mem.h_blank = false;
            self.x = 0;
            mem.vertical_count += 1;
            mem.v_count_triggered = mem.vertical_count == mem.v_count_trigger;
            // Check if VCOUNT interrupt should occur
            if mem.enable_v_count_irq && mem.vertical_count == mem.v_count_trigger{
                mem.request_interrupt(InterruptType::VCOUNT);
            }

            // Enter V-Blank
            if mem.vertical_count == 160{
                let mut total_time = 0;
                for time in &self.render_times{
                    total_time += time.as_nanos();
                }
                //println!("Total Render Time: {} us", (total_time as f64)/1_000.0);
                //println!("{:?}", self.render_times);

                self.render_times = vec![];
                mem.v_blank = true;
                if mem.enable_v_blank_irq {
                    mem.request_interrupt(InterruptType::VBLANK);
                }
                if mem.dma_v_blank_list.len() > 0{
                    let dma_transfer = mem.dma_v_blank_list.pop_front().unwrap();
                    dma_transfer.start(mem);
                }
                //println!("DISPSTAT: {:x}, IF: {:x}", mem.read_16(0x04000004), mem.read_16(0x04000202));
            }

            // Exit V-Blank
            if mem.vertical_count >= (160+68){
                mem.v_blank = false;
                mem.vertical_count = 0;
                self.frame_done = true;
            }

            return;
        }

        self.x += 1;
    }
}