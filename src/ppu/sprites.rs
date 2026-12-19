use crate::memory::Memory;
use crate::ppu::Ppu;

impl Ppu{

    pub fn render_sprites(&mut self, mem: &Memory){
        let current_y = mem.vertical_count;
        let sprite_size_chart = [(8, 8), (16, 16), (32, 32), (64, 64),
                                         (16, 8), (32, 8), (32, 16), (64, 32),
                                         (8, 16), (8, 32), (16, 32), (32, 64)];
        let mut sprites = vec![];
        for i in 0..128{
            let attribute_0 = (mem.oam[i*8] as u16) | ((mem.oam[i*8 + 1] as u16) << 8);
            let attribute_1 = (mem.oam[i*8 + 2] as u16) | ((mem.oam[i*8 + 3] as u16) << 8);
            let attribute_2 = (mem.oam[i*8 + 4] as u16) | ((mem.oam[i*8 + 5] as u16) << 8);
            let y_pos = (attribute_0 & 0xFF) as u8;
            let shape = ((attribute_0 >> 14) & 0b11) as u8;
            let size = ((attribute_1 >> 14) & 0b11) as u8;

            let (size_x, size_y) = sprite_size_chart[(size | (shape << 2)) as usize];
            // Check if the current scanline is within the sprite bounds
            if current_y >= y_pos && current_y <= (y_pos + size_y){
                let object_mode = ((attribute_0 >> 8) & 0b11) as u8;
                let gfx_mode = ((attribute_0 >> 10) & 0b11) as u8;
                let mosaic = (attribute_0 & (1<<12)) != 0;
                let use_8_bit_color = (attribute_0 & (1<<13)) != 0;
                let x_pos = (attribute_1 & 0x1FF) as usize;

                let sprite = Sprite{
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
                    tile_index: 0,
                    priority: 0,
                    palette_bank: 0,
                };
                sprites.push(sprite);
            }



        }




    }


}

struct Sprite{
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
