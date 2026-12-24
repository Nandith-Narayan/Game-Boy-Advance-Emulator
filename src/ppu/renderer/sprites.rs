use std::time::Instant;
use crate::pixel_to_argb;
use crate::ppu::renderer::Renderer;

impl Renderer{

    pub fn render_sprites(&mut self){
        let current_y = self.vertical_count as usize;
        let sprite_size_chart = [(8, 8), (16, 16), (32, 32), (64, 64),
                                         (16, 8), (32, 8), (32, 16), (64, 32),
                                         (8, 16), (8, 32), (16, 32), (32, 64)];
        let vram = self.vram.read().unwrap();
        let palette_ram = self.palette_ram.read().unwrap();
        let oam = self.oam.read().unwrap();

        let mut affine_matrix_values = [0u16; 32*4];
        let start = Instant::now();

        // Find all sprites that overlap the current scanline
        let mut sprites = vec![];
        for i in (0..128).rev(){
            let attribute_0 = (oam[i*8] as u16) | ((oam[i*8 + 1] as u16) << 8);
            let attribute_1 = (oam[i*8 + 2] as u16) | ((oam[i*8 + 3] as u16) << 8);
            let attribute_2 = (oam[i*8 + 4] as u16) | ((oam[i*8 + 5] as u16) << 8);
            affine_matrix_values[i] = (oam[i*8 + 6] as u16) | ((oam[i*8 + 7] as u16) << 8);

            let y_pos = (attribute_0 & 0xFF) as usize;
            let object_mode = ((attribute_0 >> 8) & 0b11) as u8;
            let shape = ((attribute_0 >> 14) & 0b11) as u8;
            let size = ((attribute_1 >> 14) & 0b11) as u8;

            let (size_x, size_y) = sprite_size_chart[(size | (shape << 2)) as usize];
            // Double size affine sprite has 2x the bounding box
            let bounding_box_height = if object_mode == 0b11 {2*size_y} else {size_y};

            // Check if the current scanline is within the sprite bounds
            if ((current_y as u8).wrapping_sub(y_pos as u8) as usize) < bounding_box_height && (object_mode!=0b10){
                let gfx_mode = ((attribute_0 >> 10) & 0b11) as u8;
                let mosaic = (attribute_0 & (1<<12)) != 0;
                let use_8_bit_color = (attribute_0 & (1<<13)) != 0;
                let x_pos = (attribute_1 & 0x1FF) as usize;
                let affine_index = ((attribute_1 >> 9) & 0x1F) as usize;
                let flip_x = (attribute_1 & (1<<12)) != 0;
                let flip_y = (attribute_1 & (1<<13)) != 0;

                let tile_index = (attribute_2 & 0x3FF) as usize;
                let priority = ((attribute_2 >> 10) & 0b11) as usize;
                let palette_bank = ((attribute_2 >> 12) & 0xF) as usize;

                let sprite = Sprite{
                    size_x,
                    size_y,
                    y_pos,
                    object_mode,
                    gfx_mode,
                    mosaic,
                    use_8_bit_color,
                    shape,
                    x_pos,
                    affine_index,
                    flip_x,
                    flip_y,
                    size,
                    tile_index,
                    priority,
                    palette_bank,
                };
                sprites.push(sprite);
            }
        }




        for x in 0..240{
            self.sprite_pixel_buffer[x] = 0;
            self.sprite_priority_buffer[x] = 10;
            for sprite in &sprites{
                let bounding_box_w = if sprite.object_mode == 0b11 {2*sprite.size_x} else {sprite.size_x};
                let bounding_box_h = if sprite.object_mode == 0b11 {2*sprite.size_y} else {sprite.size_y};
                //println!("x: {}, x_pos: {}", x, sprite.x_pos);
                if (x.wrapping_sub(sprite.x_pos) & 0x1FF) >= bounding_box_w{
                    continue;
                }
                if sprite.priority > self.sprite_priority_buffer[x]{
                    continue;
                }

                let mut texture_x;
                let mut texture_y;
                // Regular sprite
                if sprite.object_mode == 0 {
                    texture_x = x.wrapping_sub(sprite.x_pos) & 0x1FF;
                    if sprite.flip_x {
                        texture_x = sprite.size_x - 1 - texture_x;
                    }
                    texture_y = (current_y as u8).wrapping_sub(sprite.y_pos as u8) as usize;
                    if sprite.flip_y {
                        texture_y = sprite.size_y - 1 - texture_y;
                    }
                // Affine sprite
                }else{
                    let dx = x as i32- ((sprite.x_pos + bounding_box_w/2)as i32);
                    let dy = current_y as i32- ((sprite.y_pos + bounding_box_h/2)as i32);

                    let pa = affine_matrix_values[sprite.affine_index*4] as i16;
                    let pb = affine_matrix_values[sprite.affine_index*4 + 1] as i16;
                    let pc = affine_matrix_values[sprite.affine_index*4 + 2] as i16;
                    let pd = affine_matrix_values[sprite.affine_index*4 + 3] as i16;

                    let signed_texture_x = (sprite.size_x as i32)/2 + (((pa as i32) * dx + (pb as i32) * dy) / 256);
                    let signed_texture_y = (sprite.size_y as i32)/2 + (((pc as i32) * dx + (pd as i32) * dy) / 256);

                    if signed_texture_x < 0 || signed_texture_x >= sprite.size_x as i32 || signed_texture_y < 0 || signed_texture_y >= sprite.size_y as i32 {
                        continue;
                    }
                    texture_x = (signed_texture_x) as usize;
                    texture_y = (signed_texture_y) as usize;
                }

                let tile_x = texture_x/8;
                let tile_y = texture_y/8;

                let tile_number;
                if self.sprite_mapping_mode{
                    // 1D mapping
                    if sprite.use_8_bit_color{
                        tile_number = sprite.tile_index + 2*tile_y * (sprite.size_x/8) + 2*tile_x;
                    }else {
                        tile_number = sprite.tile_index + tile_y * (sprite.size_x/8) + tile_x;
                    }
                }else{
                    // 2D mapping
                    if sprite.use_8_bit_color {
                        tile_number = sprite.tile_index + 32*tile_y + 2*tile_x;
                    }else{
                        tile_number = sprite.tile_index + 32*tile_y + tile_x;
                    }
                }
                let px = (texture_x)%8;
                let py = (texture_y)%8;



                let p_low;
                let p_high;
                if sprite.use_8_bit_color {
                    let tile = vram[0x10000 + 32*(tile_number & !0x1) + 8*py + px];
                    if tile == 0 {
                        continue;
                    }

                    p_low = palette_ram[0x200 + (tile as usize)*2];
                    p_high = palette_ram[0x200 + (tile as usize)*2 + 1];
                }else{
                    let tile = vram[0x10000 + 32*(tile_number) + 4*py + px/2];
                    let data;
                    if px % 2 == 0 {
                        data = tile & 0xF;
                    } else {
                        data = (tile >> 4) & 0xF;
                    }
                    if data == 0 {
                        continue;
                    }

                    p_low = palette_ram[0x200 + sprite.palette_bank*32 + data as usize*2];
                    p_high = palette_ram[0x200 + sprite.palette_bank*32 + data as usize*2 +1];
                }
                let p = ((p_high as u16)<<8) | (p_low as u16);
                let argb = pixel_to_argb!(p);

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
