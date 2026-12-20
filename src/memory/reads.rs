use super::Memory;

impl Memory{
    pub fn read_32(&self, address:u32) -> u32{
        match address{
            // =============== General Memory ===============
            // 0x00000000-0x00003FFF   BIOS - System ROM         (16 KBytes)
            0x00000000..=0x00003FFF => get_u32(&self.bios, address as usize),
            // 0x02000000-0x0203FFFF   EWRAM - On-board Work RAM  (256 KBytes)
            // Mirrored up to 0x02FFFFFF
            0x02000000..=0x02FFFFFF => get_u32(&self.wram_on_board, (address & 0x3FFFF & !0b11) as usize),
            // 0x03000000-0x03007FFF   IWRAM - On-chip Work RAM   (32 KBytes)
            // Mirrored up to 0x03FFFFF
            0x03000000..=0x03FFFFFF => get_u32(&self.wram_on_chip, (address & 0x7FFF & !0b11) as usize),

            // =============== IO Registers ===============
            0x04000000..=0x040003FE => self.get_io_reg_32bit((address & 0x3FF & !0b11) as usize),

            // =============== Display Memory ===============
            // 0x05000000-0x050003FF   BG/OBJ Palette RAM        (1 KByte)
            // Mirrored up to 0x05FFFFFF
            0x05000000..=0x05FFFFFF => {
                let palette_ram = self.palette_ram.read().unwrap();
                get_u32(&palette_ram[..], (address & 0x3FF & !0b11) as usize)
            },
            // 0x06000000-0x06017FFF   VRAM - Video RAM          (96 KBytes)
            // Mirrored first up to 0x0601FFFF and then up to 0x06FFFFFF
            0x06000000..=0x06FFFFFF => {
                let vram = self.vram.read().unwrap();
                get_u32(&vram[..], if (address & 0x1FFFF) >= 0x18000 { ((address & 0x1FFFF) - 0x8000) as usize } else { (address & 0x1FFFF) as usize} & !0b11)
            },
            // 0x07000000-0x070003FF   OAM - OBJ Attributes      (1 KByte)
            // Mirrored up to 0x07FFFFFF
            0x07000000..=0x07FFFFFF => {
                let oam = self.oam.read().unwrap();
                get_u32(&oam[..], (address & 0x3FF & !0b11) as usize)
            },

            // =============== Game Pak Memory ===============
            // 0x08000000-0x0DFFFFFF   Game Pak ROM
            0x08000000..=0x0DFFFFFF => get_u32(&self.rom, (address & 0x1FFFFFF & !0b11) as usize),
            // 0x0E000000-0x0E00FFFF   Game Pak SRAM    (max 64 KBytes)
            // Mirrored up to 0x0FFFFFFF
            0x0E000000..=0x0FFFFFFF => {
                // SRAM takes the corresponding 8-bit value, and duplicates it
                let val = get_u8(&self.sram, (address & 0xFFFF) as usize);
                return 0x01010101 * (val as u32);
            },
            _ => {eprintln!("32-bit Read at {:#08x}", address); 0},
        }
    }
    pub fn read_16(&self, address:u32) -> u16{
        match address{
            // =============== General Memory ===============
            // 0x00000000-0x00003FFF   BIOS - System ROM         (16 KBytes)
            0x00000000..=0x00003FFF => get_u16(&self.bios, address as usize),
            // 0x02000000-0x0203FFFF   EWRAM - On-board Work RAM  (256 KBytes)
            // Mirrored up to 0x02FFFFFF
            0x02000000..=0x02FFFFFF => get_u16(&self.wram_on_board, (address & 0x3FFFF & !0b1) as usize),
            // 0x03000000-0x03007FFF   IWRAM - On-chip Work RAM   (32 KBytes)
            // Mirrored up to 0x03FFFFF
            0x03000000..=0x03FFFFFF => get_u16(&self.wram_on_chip, (address & 0x7FFF & !0b1) as usize),

            // =============== IO Registers ===============
            0x04000000..=0x040003FE => self.get_io_reg_16bit((address & 0x3FF & !0b1) as usize),

            // =============== Display Memory ===============
            // 0x05000000-0x050003FF   BG/OBJ Palette RAM        (1 KByte)
            // Mirrored up to 0x05FFFFFF
            0x05000000..=0x05FFFFFF => {
                let palette_ram = self.palette_ram.read().unwrap();
                get_u16(&palette_ram[..], (address & 0x3FF & !0b1) as usize)
            },
            // 0x06000000-0x06017FFF   VRAM - Video RAM          (96 KBytes)
            // Mirrored first up to 0x0601FFFF and then up to 0x06FFFFFF
            0x06000000..=0x06FFFFFF => {
                let vram = self.vram.read().unwrap();
                get_u16(&vram[..], if (address & 0x1FFFF) >= 0x18000 { ((address & 0x1FFFF) - 0x8000) as usize } else { (address & 0x1FFFF) as usize } & !0b1)
            },
            // 0x07000000-0x070003FF   OAM - OBJ Attributes      (1 KByte)
            // Mirrored up to 0x07FFFFFF
            0x07000000..=0x07FFFFFF => {
                let oam = self.oam.read().unwrap();
                get_u16(&oam[..], (address & 0x3FF & !0b1) as usize)
            },

            // =============== Game Pak Memory ===============
            // 0x08000000-0x0DFFFFFF   Game Pak ROM
            0x08000000..=0x0DFFFFFF => get_u16(&self.rom, (address & 0x1FFFFFF & !0b1) as usize),
            // 0x0E000000-0x0E00FFFF   Game Pak SRAM    (max 64 KBytes)
            // Mirrored up to 0x0FFFFFFF
            0x0E000000..=0x0FFFFFFF => {
                let val = get_u8(&self.sram, (address & 0xFFFF) as usize);
                return 0x0101 * (val as u16);
            },
            _ => {eprintln!("16-bit Read at {:#08x}", address); 0},
        }
    }
    pub fn read_8(&self, address:u32) -> u8{
        match address{
            // =============== General Memory ===============
            // 0x00000000-0x00003FFF   BIOS - System ROM         (16 KBytes)
            0x00000000..=0x00003FFF => get_u8(&self.bios, address as usize),
            // 0x02000000-0x0203FFFF   EWRAM - On-board Work RAM  (256 KBytes)
            // Mirrored up to 0x02FFFFFF
            0x02000000..=0x02FFFFFF => get_u8(&self.wram_on_board, (address & 0x3FFFF) as usize),
            // 0x03000000-0x03007FFF   IWRAM - On-chip Work RAM   (32 KBytes)
            // Mirrored up to 0x03FFFFF
            0x03000000..=0x03FFFFFF => get_u8(&self.wram_on_chip, (address & 0x7FFF) as usize),

            // =============== IO Registers ===============
            0x04000000..=0x040003FE => self.read_io_register((address & 0x3FF) as usize),

            // =============== Display Memory ===============
            // 0x05000000-0x050003FF   BG/OBJ Palette RAM        (1 KByte)
            // Mirrored up to 0x05FFFFFF
            0x05000000..=0x05FFFFFF => {
                let palette_ram = self.palette_ram.read().unwrap();
                get_u8(&palette_ram[..], (address & 0x3FF) as usize)
            },
            // 0x06000000-0x06017FFF   VRAM - Video RAM          (96 KBytes)
            // Mirrored first up to 0x0601FFFF and then up to 0x06FFFFFF
            0x06000000..=0x06FFFFFF => {
                let vram = self.vram.read().unwrap();
                get_u8(&vram[..], if (address & 0x1FFFF) >= 0x18000 { ((address & 0x1FFFF) - 0x8000) as usize } else { (address & 0x1FFFF) as usize })
            },
            // 0x07000000-0x070003FF   OAM - OBJ Attributes      (1 KByte)
            // Mirrored up to 0x07FFFFFF
            0x07000000..=0x07FFFFFF => {
                let oam = self.oam.read().unwrap();
                get_u8(&oam[..], (address & 0x3FF) as usize)
            },

            // =============== Game Pak Memory ===============
            // 0x08000000-0x0DFFFFFF   Game Pak ROM
            0x08000000..=0x0DFFFFFF => get_u8(&self.rom, (address & 0x1FFFFFF) as usize),
            // 0x0E000000-0x0E00FFFF   Game Pak SRAM    (max 64 KBytes)
            // Mirrored up to 0x0FFFFFFF
            0x0E000000..=0x0FFFFFFF => get_u8(&self.sram, (address & 0xFFFF) as usize),
            _ => {eprintln!("8-bit Read at {:#08x}", address); 0},
        }
    }
}

// Helper functions for memory access

// Combines 4 elements of a byte array into a single u32 value
fn get_u32(arr:&[u8], index:usize) -> u32{
    let len  = arr.len();
    let mut bytes:[u8 ; 4] = [arr[index % len],
        arr[(index+1) % len],
        arr[(index+2) % len],
        arr[(index+3) % len]];
    return u32::from_le_bytes(bytes);
}
fn old_get_u32(arr:&[u8], index:usize) -> u32{
    let mut bytes:[u8 ; 4] = [0; 4];
    bytes.copy_from_slice(&arr[index..(index+4)]);
    return u32::from_le_bytes(bytes);
}
// Combines 2 elements of a byte array into a single u16 value
fn get_u16(arr:&[u8], index:usize) -> u16{
    let len  = arr.len();
    let mut bytes:[u8 ; 2] = [arr[index % len],
        arr[(index+1) % len]];
    return u16::from_le_bytes(bytes);
}
fn old_get_u16(arr:&[u8], index:usize) -> u16{
    let mut bytes:[u8 ; 2] = [0; 2];
    bytes.copy_from_slice(&arr[index..(index+2)]);
    return u16::from_le_bytes(bytes);
}
// Returns value in array
fn get_u8(arr:&[u8], index:usize) -> u8{
    return arr[index % arr.len()];
}


fn old_get_u8(arr:&[u8], index:usize) -> u8{
    return arr[index];
}

