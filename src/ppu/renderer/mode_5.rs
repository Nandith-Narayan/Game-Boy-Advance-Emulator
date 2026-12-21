use crate::pixel_to_argb;
use crate::ppu::renderer::Renderer;

impl Renderer{
    pub fn render_mode_5_scanline(&mut self){
        let base_idx = (self.vertical_count as usize)*240;
        let vram = self.vram.read().unwrap();
        let palette_ram = self.palette_ram.read().unwrap();
        let frame_buffer = &mut self.frame_buffer.lock().unwrap();

        if self.vertical_count >= 128{
            for i in base_idx..(base_idx+240) {
                frame_buffer[i] = 0xFF000000;
            }
            return;
        }


        let vram_base_idx = (self.vertical_count as usize)*160;
        let frame_offset = if self.frame_select {0xA000} else {0};


        for i in 0..160 {
            let p_low = vram[(vram_base_idx+i)*2 + frame_offset];
            let p_high = vram[(vram_base_idx+i)*2 + 1 + frame_offset];
            let p = ((p_high as u16)<<8) | (p_low as u16);

            let argb = pixel_to_argb!(p);
            frame_buffer[base_idx+i] = argb;
        }
        for i in (base_idx+160)..(base_idx+240) {
            frame_buffer[i] = 0xFF000000;
        }
    }
}