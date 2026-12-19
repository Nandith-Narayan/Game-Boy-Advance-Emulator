use crate::memory::Memory;
use crate::ppu::Ppu;

impl Ppu{
    pub fn render_mode_5_scanline(&mut self, mem: &Memory){
        let base_idx = (mem.vertical_count as usize)*240;

        if mem.vertical_count >= 128{
            for i in base_idx..(base_idx+240) {
                
                self.frame_buffer[i] = 0xFF000000;
            }
            return;
        }


        let vram_base_idx = (mem.vertical_count as usize)*160;
        let frame_offset = if mem.frame_select {0xA000} else {0};


        for i in 0..160 {
            let p_low = mem.vram[(vram_base_idx+i)*2 + frame_offset];
            let p_high = mem.vram[(vram_base_idx+i)*2 + 1 + frame_offset];
            let p = ((p_high as u16)<<8) | (p_low as u16);

            let argb = (((p & 0b011111) as u32) << 19)
                | ((((p>>5) & 0b011111) as u32) << 11)
                | ((((p>>10) & 0b011111) as u32) << 3)
                | 0xFF000000;
            self.frame_buffer[base_idx+i] = argb;
        }
        for i in (base_idx+160)..(base_idx+240) {
            self.frame_buffer[i] = 0xFF000000;
        }
    }
}