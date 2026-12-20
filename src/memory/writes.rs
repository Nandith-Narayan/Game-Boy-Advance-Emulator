use super::Memory;

impl Memory{
    pub fn write_32(&mut self, address:u32, value:u32) {
        match address{
            // =============== General Memory ===============
            // 0x00000000-0x00003FFF   BIOS - System ROM         (16 KBytes)
            0x00000000..=0x00003FFF => {eprintln!("Attempted 32-bit Write to Bios at {:#08x} with {:#08x}", address, value);},
            // 0x02000000-0x0203FFFF   EWRAM - On-board Work RAM  (256 KBytes)
            // Mirrored up to 0x02FFFFFF
            0x02000000..=0x02FFFFFF => set_u32(&mut self.wram_on_board, (address & 0x3FFFF & !0b11) as usize, value),
            // 0x03000000-0x03007FFF   IWRAM - On-chip Work RAM   (32 KBytes)
            // Mirrored up to 0x03FFFFF
            0x03000000..=0x03FFFFFF => set_u32(&mut self.wram_on_chip, (address & 0x7FFF & !0b11) as usize, value),

            // =============== IO Registers ===============
            0x04000000..=0x040003FE => self.set_io_reg_32bit((address & 0x3FF & !0b11) as usize, value),

            // =============== Display Memory ===============
            // 0x05000000-0x050003FF   BG/OBJ Palette RAM        (1 KByte)
            // Mirrored up to 0x05FFFFFF
            0x05000000..=0x05FFFFFF => {
                let palette_ram = &mut self.palette_ram.write().unwrap();
                set_u32(&mut palette_ram[..], (address & 0x3FF & !0b11) as usize, value)
            },
            // 0x06000000-0x06017FFF   VRAM - Video RAM          (96 KBytes)
            // Mirrored first up to 0x0601FFFF and then up to 0x06FFFFFF
            0x06000000..=0x06FFFFFF => {
                let vram = &mut self.vram.write().unwrap();
                set_u32(&mut (vram[..]), if (address & 0x1FFFF) >= 0x18000 { ((address & 0x1FFFF) - 0x8000) as usize } else { (address & 0x1FFFF) as usize } & !0b11, value)
            },
            // 0x07000000-0x070003FF   OAM - OBJ Attributes      (1 KByte)
            // Mirrored up to 0x07FFFFFF
            0x07000000..=0x07FFFFFF => {
                let oam = &mut self.oam.write().unwrap();
                set_u32(&mut oam[..], (address & 0x3FF & !0b11) as usize, value)
            },

            // =============== Game Pak Memory ===============
            // 0x08000000-0x0DFFFFFF   Game Pak ROM
            //0x08000000..=0x0DFFFFFF => set_u32(&mut self.rom, (address - 0x08000000) as usize, value),
            // 0x0E000000-0x0E00FFFF   Game Pak SRAM    (max 64 KBytes)
            // Mirrored up to 0x0FFFFFFF
            0x0E000000..=0x0FFFFFFF => {
                set_u8(&mut self.sram, (address & 0xFFFF) as usize, (value.rotate_right((address & 0b11) * 8) & 0xFF) as u8);
            },
            _ => eprintln!("32-bit Write at {:#08x} with {:#08x}", address, value),
        };
    }
    pub fn write_16(&mut self, address:u32, value:u16) {
        match address{
            // =============== General Memory ===============
            // 0x00000000-0x00003FFF   BIOS - System ROM         (16 KBytes)
            0x00000000..=0x00003FFF => {eprintln!("Attempted 16-bit Write to Bios at {:#08x} with {:#04x}", address, value);}
            // 0x02000000-0x0203FFFF   EWRAM - On-board Work RAM  (256 KBytes)
            // Mirrored up to 0x02FFFFFF
            0x02000000..=0x02FFFFFF => set_u16(&mut self.wram_on_board, (address & 0x3FFFF & !0b1) as usize, value),
            // 0x03000000-0x03007FFF   IWRAM - On-chip Work RAM   (32 KBytes)
            // Mirrored up to 0x03FFFFF
            0x03000000..=0x03FFFFFF => set_u16(&mut self.wram_on_chip, (address & 0x7FFF & !0b1) as usize, value),

            // =============== IO Registers ===============
            0x04000000..=0x040003FE => self.set_io_reg_16bit((address & 0x3FF & !0b1) as usize, value),

            // =============== Display Memory ===============
            // 0x05000000-0x050003FF   BG/OBJ Palette RAM        (1 KByte)
            // Mirrored up to 0x05FFFFFF
            0x05000000..=0x05FFFFFF => {
                let palette_ram = &mut self.palette_ram.write().unwrap();
                set_u16(&mut palette_ram[..], (address & 0x3FF & !0b1) as usize, value)
            },
            // 0x06000000-0x06017FFF   VRAM - Video RAM          (96 KBytes)
            // Mirrored first up to 0x0601FFFF and then up to 0x06FFFFFF
            0x06000000..=0x06FFFFFF => {
                let vram = &mut self.vram.write().unwrap();
                set_u16(&mut vram[..], if (address & 0x1FFFF) >= 0x18000 { ((address & 0x1FFFF) - 0x8000) as usize } else { (address & 0x1FFFF) as usize } & !0b1, value)
            },
            // 0x07000000-0x070003FF   OAM - OBJ Attributes      (1 KByte)
            // Mirrored up to 0x07FFFFFF
            0x07000000..=0x07FFFFFF => {
                let oam = &mut self.oam.write().unwrap();
                set_u16(&mut oam[..], (address & 0x3FF & !0b1) as usize, value)
            },

            // =============== Game Pak Memory ===============
            // 0x08000000-0x0DFFFFFF   Game Pak ROM
            //0x08000000..=0x0DFFFFFF => set_u16(&mut self.rom, (address - 0x08000000) as usize, value),
            // 0x0E000000-0x0E00FFFF   Game Pak SRAM    (max 64 KBytes)
            // Mirrored up to 0x0FFFFFFF
            0x0E000000..=0x0FFFFFFF => {
                set_u8(&mut self.sram, (address & 0xFFFF) as usize, (value.rotate_right((address & 0b1) * 8) & 0xFF) as u8);
            },
            _ => {/*eprintln!("16-bit Write at {:#08x} with {:#04x}", address, value)*/},
        };
    }
    pub fn write_8(&mut self, address:u32, value:u8) {
        match address{
            // =============== General Memory ===============
            // 0x00000000-0x00003FFF   BIOS - System ROM         (16 KBytes)
            0x00000000..=0x00003FFF => {eprintln!("Attempted 8-bit Write to Bios at {:#08x} with {:#02x}", address, value);}
            // 0x02000000-0x0203FFFF   EWRAM - On-board Work RAM  (256 KBytes)
            // Mirrored up to 0x02FFFFFF
            0x02000000..=0x02FFFFFF => set_u8(&mut self.wram_on_board, (address & 0x3FFFF) as usize, value),
            // 0x03000000-0x03007FFF   IWRAM - On-chip Work RAM   (32 KBytes)
            // Mirrored up to 0x03FFFFF
            0x03000000..=0x03FFFFFF => set_u8(&mut self.wram_on_chip, (address & 0x7FFF) as usize, value),

            // =============== IO Registers ===============
            0x04000000..=0x040003FE => self.write_io_register((address & 0x3FF) as usize, value),

            // =============== Display Memory ===============
            // 0x05000000-0x050003FF   BG/OBJ Palette RAM        (1 KByte)
            // Mirrored up to 0x05FFFFFF
            // 8-bit writes to Palette RAM will write to the 16-bit halfword, duplicating the 8-bit value
            0x05000000..=0x05FFFFFF => {
                let palette_ram = &mut self.palette_ram.write().unwrap();
                set_u8(&mut palette_ram[..], (address & 0x3FF) as usize & !0b1, value);
                set_u8(&mut palette_ram[..], ((address & 0x3FF) as usize & !0b1) + 1, value)
            },
            // 0x06000000-0x06017FFF   VRAM - Video RAM          (96 KBytes)
            0x06000000..=0x06FFFFFF => {
                let base_address = if (address & 0x1FFFF) >= 0x18000 { ((address & 0x1FFFF) - 0x8000) as usize } else { (address & 0x1FFFF) as usize };

                let obj_vram_address = if self.lcd_bg_mode < 3 {0x10000} else {0x14000};

                if base_address < obj_vram_address {
                    let vram = &mut self.vram.write().unwrap();
                    set_u8(&mut vram[..], base_address & !0b1, value);
                    set_u8(&mut vram[..], (base_address & !0b1) + 1, value);
                }
            },
            // 0x07000000-0x070003FF   OAM - OBJ Attributes      (1 KByte)
            // Mirrored up to 0x07FFFFFF
            0x07000000..=0x07FFFFFF => {/*8-bit writes to OAM are ignored*/},

            // =============== Game Pak Memory ===============
            // 0x08000000-0x0DFFFFFF   Game Pak ROM
            //0x08000000..=0x0DFFFFFF => set_u8(&mut self.rom, (address - 0x08000000) as usize, value),
            // 0x0E000000-0x0E00FFFF   Game Pak SRAM    (max 64 KBytes)
            // Mirrored up to 0x0FFFFFFF
            0x0E000000..=0x0FFFFFFF => set_u8(&mut self.sram, (address & 0xFFFF) as usize, value),
            _ => eprintln!("8-bit Write at {:#08x} with {:#02x}", address, value),
        };
    }

}


// Helper functions for memory access

// Writes a 32 bit value to 4 bytes of an array
fn set_u32(arr: &mut [u8], index:usize, value:u32) {
    let len = arr.len();
    arr[index % len] = (value &0xFF)as u8;
    arr[(index+1) % len] = ((value &0xFF00) >> 8)as u8;
    arr[(index+2) % len] = ((value &0xFF0000) >> 16)as u8;
    arr[(index+3) % len] = ((value &0xFF000000) >> 24)as u8;
}
fn old_set_u32(arr: &mut [u8], index:usize, value:u32) {
    arr[index] = (value &0xFF)as u8;
    arr[index+1] = ((value &0xFF00) >> 8)as u8;
    arr[index+2] = ((value &0xFF0000) >> 16)as u8;
    arr[index+3] = ((value &0xFF000000) >> 24)as u8;
}
// Writes a 16 bit value to 2 bytes of an array
fn set_u16(arr: &mut [u8], index:usize, value:u16) {
    let len = arr.len();
    arr[index % len] = (value &0xFF)as u8;
    arr[(index+1) % len] = ((value &0xFF00) >> 8)as u8;
}
fn old_set_u16(arr: &mut [u8], index:usize, value:u16) {
    arr[index] = (value &0xFF)as u8;
    arr[index+1] = ((value &0xFF00) >> 8)as u8;
}
// Writes an 8 bit value to an array
fn set_u8(arr:&mut [u8], index:usize, value:u8) {
    arr[index % arr.len()] = value;
}
fn old_set_u8(arr:&mut [u8], index:usize, value:u8) {
    arr[index] = value;
}