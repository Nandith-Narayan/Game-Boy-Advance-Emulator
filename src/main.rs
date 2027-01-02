use std::time;
use std::io::Write;
mod cpu;
mod memory;
mod ppu;

#[cfg(test)]
mod run_tests;

use std::fs;
use std::process::exit;
use std::time::{Instant, Duration};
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
    // 0 = uncapped FPS, default cap is 250FPS if set_target_fps is not called
    window.set_target_fps(0);
    let mut mem = memory::init();
    mem.load_bios(String::from("C:/GBA roms/open_source_gba_bios.bin"));
    //mem.load_rom(String::from("C:/GBA Test/test_asm/test.gba"));
    mem.load_rom(String::from("C:/GBA roms/dma_demo.gba"));
    //mem.load_rom(String::from("C:/GBA roms/tonc_roms_compiled/lab/bigmap/bigmap.gba"));
    let mut cpu = cpu::init();
    let mut ppu = ppu::init(&mut mem);
    //let now = Instant::now();
    let n = 200_000;//280_896;//447795;//447795;
    /*for address in 0..4{
        print!("{:#4x}", cpu.memory.read_8(address+0x8000000))
    }
    println!("\n {:#x}",cpu.memory.read_32(0x8000000));*/

    mem.write_8(0x0E000000, 0xC2);
    mem.write_8(0x0E000001, 0x09);

    let mut frame_times: Vec<_> = vec![];

    let mut flag= 0;
    while true {
        let start_time= Instant::now();
        let mut count = 0;
        let mut total_cycles = 0;
        while !ppu.frame_done {
            if cpu.get_r(15) >= 0x80008CA && cpu.get_r(15) <= 0x80008D2{
                count += 1;
            }
            total_cycles+=1;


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

        /*for i in 0..(240 * 160) {
            buffer[i] = ((ppu.r[i] as u32) << 16) | ((ppu.g[i] as u32) << 8) | ((ppu.b[i] as u32)) | 0xFF000000;
        }*/
        mem.keypad = 0xFFFF;
        if window.is_key_down(Key::A){
            mem.keypad ^= 0b1;
            //exit(1);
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
        if window.is_key_down(Key::W){
            let mut total_time = 0;
            for time in &frame_times {
                let duration: &Duration = time;
                total_time += duration.as_micros();
                //println!("{:?}", duration);
            }
            let fps = (frame_times.len() as f64)/((total_time as f64)/1_000_000.0);
            println!("Average FPS: {:.2}", fps);
            exit(2);
        }

        //break;
        let frame_buffer = ppu.frame_buffer.lock().unwrap();
        window.update_with_buffer(&frame_buffer, WIDTH, HEIGHT).unwrap();
        let frame_time = start_time.elapsed();
        frame_times.push(frame_time);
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

