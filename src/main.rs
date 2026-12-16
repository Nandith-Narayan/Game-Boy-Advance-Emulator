use std::io::Write;
mod cpu;
mod memory;
mod ppu;

#[cfg(test)]
mod run_tests;

use std::fs;
use std::process::exit;
use std::time::Instant;
use minifb::{Key, Scale, ScaleMode, Window, WindowOptions};
use minifb::UseGPU::Auto;
use crate::cpu::enums::ARMInstruction::EMPTY;
use crate::cpu::enums::InstructionSet::THUMB;
use crate::cpu::enums::THUMBInstruction;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;

fn main() {

    let mut buffer: Vec<u32> = vec![0x0; WIDTH * HEIGHT];
    let window_options = WindowOptions {
        borderless: false,
        title: true,
        resize: false,
        scale: Scale::X4,
        scale_mode: ScaleMode::Stretch,
        topmost: false,
        transparency: false,
        use_gpu: Auto,
        none: false,
    };
    let mut window = Window::new(
        "GBA Emulator",
        WIDTH,
        HEIGHT,
        window_options,
    )
        .unwrap_or_else(|e| {
            panic!("{}", e);
        });
    //window.set_target_fps(60);
    let mut mem = memory::init();
    mem.load_bios(String::from("C:/GBA roms/open_source_gba_bios.bin"));
    //mem.load_rom(String::from("C:/GBA Test/test_asm/test.gba"));
    mem.load_rom(String::from("C:/GBA roms/emerald.gba"));
    let mut cpu = cpu::init();
    let mut ppu = ppu::init();
    //let now = Instant::now();
    let n = 200_000;//280_896;//447795;//447795;
    /*for address in 0..4{
        print!("{:#4x}", cpu.memory.read_8(address+0x8000000))
    }
    println!("\n {:#x}",cpu.memory.read_32(0x8000000));*/

    let mut log_file = fs::OpenOptions::new()
                                .write(true)
                                .create(true)
                                .open("log.txt")
                                .unwrap();
    mem.write_8(0x0E000000, 0xC2);
    mem.write_8(0x0E000001, 0x09);
    let mut flag= 0;
    let LOG = false;
    while true {
        let start_time= Instant::now();
        let mut count = 0;
        let mut total_cycles = 0;
        while !ppu.frame_done {
            if cpu.get_r(15) >= 0x80008CA && cpu.get_r(15) <= 0x80008D2{
                count += 1;
            }
            total_cycles+=1;
            //println!("R[7] = {:#4x} ({})", cpu.get_r(7), cpu.get_r(7));
            //println!("R[11] = {:#4x} ({})", cpu.get_r(11), cpu.get_r(11));
            /*if cpu.get_r(15) == 0x0000035A && cpu.get_r(14) == 0x1E{
                flag = 50;
            }*/
            /*if cpu.get_r(15) == 0x000006F8{
                //println!("R1: {:x}, R2: {:x}, R5: {:x}", cpu.get_r(1), cpu.get_r(2), cpu.get_r(5));
                if flag == 0 && cpu.get_r(0) == 0x85e2de9{
                    flag = 50;
                }
            }*/
            if LOG && (cpu.decode_arm != EMPTY || cpu.decode_thumb != THUMBInstruction::EMPTY){
                let mut s = String::new();
                for i in 0..=15{
                    s += format!("R{}:{:08X} ", i, cpu.get_r(i)).as_str();
                }

                writeln!(log_file, "{}CPSR:{}{}{}{}{}", s,
                    if cpu.n {"N"} else {"n"},
                    if cpu.z {"Z"} else {"z"},
                    if cpu.c {"C"} else {"c"},
                    if cpu.v {"V"} else {"v"},
                    if cpu.instruction_set == THUMB {"T"} else {"t"},
                ).unwrap();

            }

            if flag > 0 {
                flag -= 1;
                println!("R[0] = {:#4x}, R[1] = {:#4x}, R[2] = {:#4x}, R[3] = {:#4x}, R[4] = {:#4x}, R[5] = {:#4x}, SP = {:#4x}, LR = {:#4x}, PC = {:#4x}, Carry Flag: {}, Neg Flag: {}, V Flag: {}, Zero Flag: {}, {:?}, {:?}",
                         cpu.regs[0], cpu.regs[1], cpu.regs[2], cpu.regs[3],cpu.get_r(4), cpu.regs[5], cpu.get_r(13), cpu.get_r(14), cpu.regs[15], cpu.c, cpu.n, cpu.v, cpu.z, cpu.instruction_set, cpu.mode);
                //println!("{}", mem.vertical_count);
                if flag == 0{
                    exit(5);
                }
            }


            /*if cpu.r[7]>200{
                break;
            }*/
            //println!("R[0] = {:#4x} ({})", cpu.r[0], cpu.r[0]);

            cpu.tick_cycle(&mut mem);
            ppu.tick_cycle(&mut mem);
        }
        ppu.frame_done = false;

        for i in 0..(240 * 160) {
            buffer[i] = ((ppu.r[i] as u32) << 16) | ((ppu.g[i] as u32) << 8) | ((ppu.b[i] as u32)) | 0xFF000000;
        }
        mem.keypad = 0xFFFF;
        if window.is_key_down(Key::A){
            mem.keypad ^= 0b1;
            exit(1);
        }
        if window.is_key_down(Key::B){
            mem.keypad ^= 0b10;
        }
        if window.is_key_down(Key::Enter){
            mem.keypad ^= 0b100;
        }
        if window.is_key_down(Key::RightShift){
            mem.keypad ^= 0b1000;
        }
        if window.is_key_down(Key::Right){
            mem.keypad ^= 0b1_0000;
        }
        if window.is_key_down(Key::Left){
            mem.keypad ^= 0b10_0000;
        }
        if window.is_key_down(Key::Up){
            mem.keypad ^= 0b100_0000;
        }
        if window.is_key_down(Key::Down){
            mem.keypad ^= 0b1000_0000;
        }
        if window.is_key_down(Key::E){
            mem.keypad ^= 0b1_0000_0000;
        }
        if window.is_key_down(Key::Q){
            mem.keypad ^= 0b10_0000_0000;
        }

        //break;

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
        let frame_time = start_time.elapsed();
        //println!("Frame time: {:?}", frame_time);
        //println!("Spent {}/{} ({:.2}%) Cycles in 0x80008CA-0x80008D2 loop", count, total_cycles,100.0* (count as f32)/(total_cycles as f32));


    }
    while window.is_open() && !window.is_key_down(Key::Escape) {
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }

    /*let val = now.elapsed().as_nanos();
    println!("Took {} ns to execute {} instructions. ({} ns per instruction)", val, n, val/n);*/
    //println!("R[12] = {:#4x} ({})", cpu.r[12], cpu.r[12]);
    //println!("R[7] = {:#4x} ({})", cpu.r[7], cpu.r[7]);
    for address in 0..=0x30{
        print!("{:#4x}", mem.wram_on_board[address])
    }
    println!();
}

