use crate::memory::Memory;

#[derive(Debug, Copy, Clone)]
pub struct DMATransfer {
    pub channel: usize,
    pub num_transfers: usize,
    pub destination_adjustment: DMADestinationAdjustment,
    pub source_adjustment: DMASourceAdjustment,
    pub repeat: bool,
    pub transfer_word: bool,
    pub timing_mode: DMATimingMode,
    pub raise_irq: bool,
    pub enabled: bool,
}


impl Memory {
    pub fn start_dma_transfer(&mut self, idx: usize){
        let mut dma = self.dma_transfers[idx];
        /*println!("Initiated DMA Transfer {:?}", &self);
        println!("DMA Transfer Src {:#x}", self.dma_source_addr[self.channel]);
        println!("DMA Transfer Dest {:#x}", self.dma_destination_addr[self.channel]);*/
        let initial_dst_addr = self.dma_destination_addr[dma.channel];
        if dma.channel == 0{
            self.dma_source_addr[dma.channel] &= 0x7FFFFFF;
            self.dma_destination_addr[dma.channel] &= 0x7FFFFFF;
        }else if dma.channel == 3{
            self.dma_source_addr[dma.channel] &= 0xFFFFFFF;
            self.dma_destination_addr[dma.channel] &= 0xFFFFFFF;
        }else{
            self.dma_source_addr[dma.channel] &= 0xFFFFFFF;
            self.dma_destination_addr[dma.channel] &= 0x7FFFFFF;
        }

        for _ in 0..dma.num_transfers {
            let src_addr;
            let dst_addr;
            let offset;
            if dma.transfer_word{
                src_addr = self.dma_source_addr[dma.channel] & !0b11;
                dst_addr = self.dma_destination_addr[dma.channel] & !0b11;
                offset = 4;
                let val = self.read_32(src_addr);
                self.write_32(dst_addr, val);
            }else{
                src_addr = self.dma_source_addr[dma.channel] & !0b1;
                dst_addr = self.dma_destination_addr[dma.channel] & !0b1;
                offset = 2;
                let val = self.read_16(src_addr);
                self.write_16(dst_addr, val);
            }

            match dma.source_adjustment{
                DMASourceAdjustment::INCREMENT => {
                    self.dma_source_addr[dma.channel] += offset;
                },
                DMASourceAdjustment::DECREMENT => {
                        self.dma_source_addr[dma.channel] = self.dma_source_addr[dma.channel].wrapping_sub(offset) & 0xFFFFFFF;
                },
                DMASourceAdjustment::FIXED => {},
            }
            match dma.destination_adjustment{
                DMADestinationAdjustment::INCREMENT | DMADestinationAdjustment::RELOAD => {
                    self.dma_destination_addr[dma.channel] += offset;
                },
                DMADestinationAdjustment::DECREMENT => {
                    self.dma_destination_addr[dma.channel] -= offset;
                },
                DMADestinationAdjustment::FIXED => {},
            }

        }
        if dma.destination_adjustment == DMADestinationAdjustment::RELOAD{
            self.dma_destination_addr[dma.channel] = initial_dst_addr;
        }
        if !dma.repeat {
            // Clear enable bit after DMA finishes
            self.dma_control[dma.channel] &= !(1 << 31);
            dma.enabled = false;
        }

        self.dma_transfers[idx] = dma;
    }

}

impl DMATransfer{
    pub fn new() -> DMATransfer{
        DMATransfer{
            channel: 0,
            num_transfers: 0,
            destination_adjustment: DMADestinationAdjustment::INCREMENT,
            source_adjustment: DMASourceAdjustment::INCREMENT,
            repeat: false,
            transfer_word: false,
            timing_mode: DMATimingMode::IMMEDIATE,
            raise_irq: false,
            enabled: false,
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