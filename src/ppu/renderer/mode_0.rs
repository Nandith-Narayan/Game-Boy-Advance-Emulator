use crate::pixel_to_argb;
use crate::ppu::renderer::Renderer;



impl Renderer{
    pub fn render_mode_0_scanline(&mut self){
        let base_idx = (self.vertical_count as usize)*240;

        let mut bg_order = [(0usize, self.bg_control[0].priority),
                                         (1, self.bg_control[1].priority),
                                         (2, self.bg_control[2].priority),
                                         (3, self.bg_control[3].priority)];
        bg_order.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

        let order = bg_order.map(|x| x.0);

        let vram = self.vram.read().unwrap();
        let palette_ram = self.palette_ram.read().unwrap();
        let frame_buffer = &mut self.frame_buffer.lock().unwrap();

        let default_p =  (palette_ram[0] as u16) | ((palette_ram[1] as u16) << 8);
        let default_argb = pixel_to_argb!(default_p);

        for x in 0usize..240 {
            frame_buffer[x + base_idx] = default_argb;

            for bg_idx in order{
                if self.sprites_enabled && self.sprite_priority_buffer[x] <= self.bg_control[bg_idx].priority{
                    if self.sprite_pixel_buffer[x] != 0{
                        frame_buffer[x+base_idx] = self.sprite_pixel_buffer[x];
                        break;
                    }

                }

                if !self.bg_enabled[bg_idx]{
                    continue;
                }
                let map_block_width;
                let map_block_height;
                // look up map block size in tiles, based on bg control register
                match self.bg_control[bg_idx].map_size{
                    0 => {
                        map_block_width = 32;
                        map_block_height = 32;
                    },
                    1 => {
                        map_block_width = 64;
                        map_block_height = 32;
                    },
                    2 => {
                        map_block_width = 32;
                        map_block_height = 64;
                    },
                    3 => {
                        map_block_width = 64;
                        map_block_height = 64;
                    },
                    _ => {
                        map_block_width = 32;
                        map_block_height = 32;
                    }
                }
                let x_scroll =  self.bg_scroll_regs[bg_idx*2] as usize;
                let y_scroll = self.bg_scroll_regs[bg_idx*2 + 1] as usize;
                let map_x = (x + x_scroll) % (map_block_width*8);
                let map_y = (self.vertical_count as usize + y_scroll) % (map_block_height*8);

                let tile_x = map_x / 8;
                let tile_y = map_y / 8;

                let block = self.bg_control[bg_idx].map_block + (tile_y/32)*(map_block_width/32) + (tile_x/32);
                let offset = 2 * ((32 * (tile_y % 32)) + (tile_x %32));

                let map_entry_addr = 0x800*block + offset;

                let map_entry = (vram[map_entry_addr] as u16) | ((vram[map_entry_addr+1] as u16) << 8);
                let tile_number =  (map_entry & 0b11_1111_1111) as usize;
                let flip_x = (map_entry & (1 << 10)) != 0;
                let flip_y = (map_entry & (1 << 11)) != 0;
                let palette_bank = ((map_entry >> 12) & 0xF) as usize;



                let px;
                if flip_x{
                    px = 7 - ((x + x_scroll) % 8);
                }else{
                    px = (x + x_scroll) % 8;
                }

                let py;
                if flip_y {
                    py = 7 - ((self.vertical_count as usize + y_scroll) % 8);
                } else{
                    py = (self.vertical_count as usize + y_scroll) % 8;
                }

                let tile_base_addr = 0x4000*self.bg_control[bg_idx].tile_block;


                let p_low;
                let p_high;

                if self.bg_control[bg_idx].use_8_bits_per_pixel{
                    let byte_addr = tile_base_addr + (64*tile_number) + 8*py + px;
                    let data = vram[byte_addr];

                    if data == 0{
                        continue;
                    }

                    p_low = palette_ram[data as usize*2];
                    p_high = palette_ram[data as usize*2 + 1];
                }else{
                    let byte_addr = tile_base_addr + (32*tile_number) + 4*py + px/2;
                    let mut data = vram[byte_addr];

                    if px % 2 == 1{
                        data >>= 4;
                    }
                    data = data & 0xF;

                    if data == 0{
                        continue;
                    }

                    p_low = palette_ram[palette_bank*32 + data as usize*2];
                    p_high = palette_ram[palette_bank*32 + data as usize*2 + 1];
                }


                let p = ((p_high as u16)<<8) | (p_low as u16);
                let argb = pixel_to_argb!(p);

                frame_buffer[x + base_idx] = argb;

                break;
            }

            /*let p_low = mem.vram[i*2];
            let p_high = mem.vram[i*2 +1];

            let p = ((p_high as u16)<<8) | (p_low as u16);
            self.r[i] = ((p & 0b011111) as u8) << 3;
            self.g[i] = (((p>>5) & 0b011111) as u8) << 3;
            self.b[i] = (((p>>10) & 0b011111) as u8) << 3;*/
        }
    }
}
