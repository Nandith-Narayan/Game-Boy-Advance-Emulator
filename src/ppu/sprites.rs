use crate::memory::Memory;
use crate::ppu::Ppu;

impl Ppu{

    pub fn render_sprites(&mut self, mem: &Memory){
        let current_y = mem.vertical_count as usize;
        let sprite_size_chart = [(8, 8), (16, 16), (32, 32), (64, 64),
                                         (16, 8), (32, 8), (32, 16), (64, 32),
                                         (8, 16), (8, 32), (16, 32), (32, 64)];
        // find all sprites that overlap the current scanline
        let mut sprites = vec![];
        for i in 0..128{
            let attribute_0 = (mem.oam[i*8] as u16) | ((mem.oam[i*8 + 1] as u16) << 8);
            let attribute_1 = (mem.oam[i*8 + 2] as u16) | ((mem.oam[i*8 + 3] as u16) << 8);
            let attribute_2 = (mem.oam[i*8 + 4] as u16) | ((mem.oam[i*8 + 5] as u16) << 8);
            let y_pos = (attribute_0 & 0xFF) as usize;
            let object_mode = ((attribute_0 >> 8) & 0b11) as u8;
            let shape = ((attribute_0 >> 14) & 0b11) as u8;
            let size = ((attribute_1 >> 14) & 0b11) as u8;

            let (size_x, size_y) = sprite_size_chart[(size | (shape << 2)) as usize];
            // Check if the current scanline is within the sprite bounds
            if current_y >= y_pos && current_y <= (y_pos + size_y) && object_mode==0{

                let gfx_mode = ((attribute_0 >> 10) & 0b11) as u8;
                let mosaic = (attribute_0 & (1<<12)) != 0;
                let use_8_bit_color = (attribute_0 & (1<<13)) != 0;
                let x_pos = (attribute_1 & 0x1FF) as usize;

                let tile_index = (attribute_2 & 0x3F) as usize;
                let palette_bank = ((attribute_2 >> 12) & 0xF) as usize;

                let sprite = Sprite{
                    size_x,
                    size_y,
                    y_pos: y_pos as usize,
                    object_mode,
                    gfx_mode,
                    mosaic,
                    use_8_bit_color,
                    shape,
                    x_pos,
                    affine_index: 0,
                    flip_x: false,
                    flip_y: false,
                    size,
                    tile_index,
                    priority: 0,
                    palette_bank,
                };
                sprites.push(sprite);
            }
        }


        for x in 0..240{
            self.sprite_pixel_buffer[x] = 0;
            for sprite in &sprites{
                if x < sprite.x_pos || x > (sprite.x_pos + sprite.size_x){
                    continue;
                }
                let tile_x = (x-sprite.x_pos)/8;
                let tile_y = (current_y-sprite.y_pos)/8;

                let tile_base_address;
                if mem.sprite_mapping_mode{
                    // 1D mapping
                    tile_base_address = 0x10000 + 32*(sprite.tile_index + tile_y*(sprite.size_x/8) + tile_x);
                }else{
                    // 2D mapping
                    tile_base_address = 0x10000 + 32*(sprite.tile_index + tile_y*32 + tile_x);
                }
                let px = (x-sprite.x_pos)%8;
                let py = (current_y-sprite.y_pos)%8;

                let tile = mem.vram[tile_base_address + 4*py + px/2];

                let data;
                if x % 2 == 0{
                    data = tile & 0xF;
                }else{
                    data = (tile >> 4) & 0xF;
                }
                if data == 0{
                    continue;
                }

                let p_low = mem.palette_ram[0x200 + sprite.palette_bank*32 + data as usize*2];
                let p_high = mem.palette_ram[0x200 + sprite.palette_bank*32 + data as usize*2 +1];

                let p = ((p_high as u16)<<8) | (p_low as u16);
                let argb = (((p & 0b011111) as u32) << 19)
                              | ((((p>>5) & 0b011111) as u32) << 11)
                              | ((((p>>10) & 0b011111) as u32) << 3)
                              | 0xFF000000;
                self.sprite_pixel_buffer[x] = argb;
                self.sprite_priority_buffer[x] = sprite.priority;

            }
        }




    }


}

struct Sprite{
    size_x: usize,
    size_y: usize,

    // Attribute 0
    y_pos: usize,
    object_mode: u8,
    gfx_mode: u8,
    mosaic: bool,
    use_8_bit_color: bool,
    shape: u8,

    // Attribute 1
    x_pos: usize,
    affine_index: usize,
    flip_x: bool,
    flip_y: bool,
    size: u8,

    // Attribute 2
    tile_index: usize,
    priority: usize,
    palette_bank: usize,

}
