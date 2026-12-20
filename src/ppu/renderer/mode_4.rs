use crate::ppu::renderer::Renderer;

impl Renderer{
    pub fn render_mode_4_scanline(&mut self){
        let base_idx = (self.vertical_count as usize)*240;
        let vram = self.vram.read().unwrap();
        let palette_ram = self.palette_ram.read().unwrap();
        let frame_buffer = &mut self.frame_buffer.lock().unwrap();
        for i in base_idx..(base_idx+240) {
            let pixel_palette_idx = if self.frame_select {vram[i + 0xA000]} else {vram[i]};
            let p_low = palette_ram[(pixel_palette_idx as usize) * 2];
            let p_high = palette_ram[(pixel_palette_idx as usize) * 2 + 1];


            let p = ((p_high as u16)<<8) | (p_low as u16);
            let argb = (((p & 0b011111) as u32) << 19)
                | ((((p>>5) & 0b011111) as u32) << 11)
                | ((((p>>10) & 0b011111) as u32) << 3)
                | 0xFF000000;
            frame_buffer[i] = argb;
        }
    }
}