use crate::memory::Memory;

#[derive(Debug)]
pub struct DMATransfer {
    pub channel: usize,
    pub num_transfers: usize,
    pub destination_adjustment: DMADestinationAdjustment,
    pub source_adjustment: DMASourceAdjustment,
    pub repeat: bool,
    pub transfer_word: bool,
    pub timing_mode: DMATimingMode,
    pub raise_irq: bool,
}


impl DMATransfer {
    pub fn start(&self, mem: &mut Memory){
        /*println!("Initiated DMA Transfer {:?}", &self);
        println!("DMA Transfer Src {:#x}", mem.dma_source_addr[self.channel]);
        println!("DMA Transfer Dest {:#x}", mem.dma_destination_addr[self.channel]);*/
        let initial_dst_addr = mem.dma_destination_addr[self.channel];
        if self.channel == 0{
            mem.dma_source_addr[self.channel] &= 0x7FFFFFF;
            mem.dma_destination_addr[self.channel] &= 0x7FFFFFF;
        }else if self.channel == 3{
            mem.dma_source_addr[self.channel] &= 0xFFFFFFF;
            mem.dma_destination_addr[self.channel] &= 0xFFFFFFF;
        }else{
            mem.dma_source_addr[self.channel] &= 0xFFFFFFF;
            mem.dma_destination_addr[self.channel] &= 0x7FFFFFF;
        }

        for _ in 0..self.num_transfers {
            let src_addr;
            let dst_addr;
            let offset;
            if self.transfer_word{
                src_addr = mem.dma_source_addr[self.channel] & !0b11;
                dst_addr = mem.dma_destination_addr[self.channel] & !0b11;
                offset = 4;
                let val = mem.read_32(src_addr);
                mem.write_32(dst_addr, val);
            }else{
                src_addr = mem.dma_source_addr[self.channel] & !0b1;
                dst_addr = mem.dma_destination_addr[self.channel] & !0b1;
                offset = 2;
                let val = mem.read_16(src_addr);
                mem.write_16(dst_addr, val);
            }

            match self.source_adjustment{
                DMASourceAdjustment::INCREMENT => {
                    mem.dma_source_addr[self.channel] += offset;
                },
                DMASourceAdjustment::DECREMENT => {
                        mem.dma_source_addr[self.channel] = mem.dma_source_addr[self.channel].wrapping_sub(offset) & 0xFFFFFFF;
                },
                DMASourceAdjustment::FIXED => {},
            }
            match self.destination_adjustment{
                DMADestinationAdjustment::INCREMENT | DMADestinationAdjustment::RELOAD => {
                    mem.dma_destination_addr[self.channel] += offset;
                },
                DMADestinationAdjustment::DECREMENT => {
                    mem.dma_destination_addr[self.channel] -= offset;
                },
                DMADestinationAdjustment::FIXED => {},
            }

        }
        if self.destination_adjustment == DMADestinationAdjustment::RELOAD{
            mem.dma_destination_addr[self.channel] = initial_dst_addr;
        }
        if !self.repeat {
            // Clear enable bit after DMA finishes
            mem.dma_control[self.channel] &= !(1 << 31);
        }
    }

}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DMADestinationAdjustment {
    INCREMENT,
    DECREMENT,
    FIXED,
    RELOAD,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DMASourceAdjustment {
    INCREMENT,
    DECREMENT,
    FIXED,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DMATimingMode {
    IMMEDIATE,
    VBLANK,
    HBLANK,
    SPECIAL,
}