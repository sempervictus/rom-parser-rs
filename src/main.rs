use std::fs::File;
use std::io::{self, Read, Write};
use std::mem;

const HEADER_SIG1: u8 = 0x55;
const HEADER_SIG2: u8 = 0xAA;
const PCIR_SIG: &[u8; 4] = b"PCIR";

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Header {
    sig1: u8,
    sig2: u8,
    init_size: u16,
    header_sig: u32,
    efi_subsys: u16,
    efi_machine: u16,
    resv: [u8; 10],
    efi_offset: u16,
    pcir_offset: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Pcir {
    sig: [u8; 4],
    vendor: u16,
    device: u16,
    device_list: u16,
    pcir_length: u16,
    pcir_rev: u8,
    class: [u8; 3],
    image_length: u16,
    rom_rev: u16,
    type_: u8,
    last: u8,
    runtime_length: u16,
    config_header: u16,
    dmtf_entry: u16,
}

fn usage(program: &str) {
    eprintln!("usage: {} [ROM image file]", program);
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage(&args[0]);
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid arguments",
        ));
    }

    let edit_mode = args.iter().any(|arg| arg == "--edit");
    let file_path = &args[1];
    let mut file = File::open(file_path)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;

    if buffer.is_empty() {
        eprintln!("Error, zero sized ROM file");
        return Err(io::Error::new(io::ErrorKind::InvalidData, "empty file"));
    }

    let mut offset = 0;
    let mut found = false;

    while offset + mem::size_of::<Header>() <= buffer.len() {
        let header_ptr = unsafe { buffer.as_ptr().add(offset) };
        let header = unsafe { &*(header_ptr as *const Header) };

        if header.sig1 == HEADER_SIG1 && header.sig2 == HEADER_SIG2 {
            let pcir_offset = header.pcir_offset as usize;
            if offset + pcir_offset + mem::size_of::<Pcir>() > buffer.len() {
                offset += 512;
                continue;
            }

            let pcir_ptr = unsafe { buffer.as_ptr().add(offset + pcir_offset) };
            let pcir = unsafe { &*(pcir_ptr as *const Pcir) };

            if pcir.sig != *PCIR_SIG {
                offset += 512;
                continue;
            }

            // Copy packed fields to local variables to avoid unaligned reference
            let pcir_offset_val = header.pcir_offset;
            let pcir_rev_val = pcir.pcir_rev;
            let rom_rev_val = pcir.rom_rev;

            println!(
                "Valid ROM signature found @{:x}h, PCIR offset {:x}h",
                offset, pcir_offset_val
            );
            println!(
                "\tPCIR: type {:x}{}",
                pcir.type_,
                match pcir.type_ {
                    0 => " (x86 PC-AT)",
                    3 => " (EFI)",
                    _ => "",
                }
            );
            let vendor = pcir.vendor;
            let device = pcir.device;
            let class0 = pcir.class[0];
            let class1 = pcir.class[1];
            let class2 = pcir.class[2];
            println!(
                "\tPCIR: vendor: {:04x}, device: {:04x}, class: {:02x}{:02x}{:02x}",
                vendor, device, class2, class1, class0
            );
            println!(
                "\tPCIR: revision {:x}, vendor revision: {:x}",
                pcir_rev_val, rom_rev_val
            );

            if pcir.type_ == 3 {
                let valid = header.header_sig == 0x0ef1;
                print!("\t\tEFI: Signature {}", if valid { "" } else { "NOT " });
                if valid {
                    print!("Valid, Subsystem: ");
                    let efi_subsys = header.efi_subsys;
                    match efi_subsys {
                        0xb => print!("Boot"),
                        0xc => print!("Runtime"),
                        _ => print!("Unknown ({:x})", efi_subsys),
                    }
                    print!(", Machine: ");
                    let efi_machine = header.efi_machine;
                    match efi_machine {
                        0x014c => print!("IA-32"),
                        0x0200 => print!("Itanium"),
                        0x0EBC => print!("EFI Byte Code"),
                        0x8664 => print!("X64"),
                        0x01c2 => print!("ARM"),
                        0xaa64 => print!("ARM 64-bit"),
                        _ => print!("Unknown ({:x})", efi_machine),
                    }
                }
                println!();
            }

            // Modification logic
            if edit_mode {
                // Interactive vendor ID modification
                let pcir_vendor_val = pcir.vendor;
                println!("\tModify vendor ID {:04x}? (y/n): ", pcir_vendor_val);
                io::stdout().flush()?;
                let mut input = String::new();
                io::stdin().read_line(&mut input)?;
                let answer = input.trim().to_lowercase();
                if answer == "y" {
                    println!("New vendor ID: ");
                    let mut new_vendor = String::new();
                    io::stdin().read_line(&mut new_vendor)?;
                    if let Ok(vendor_val) = u16::from_str_radix(new_vendor.trim(), 16) {
                        println!("Overwrite vendor ID with {:04x}? (y/n): ", vendor_val);
                        io::stdout().flush()?;
                        let mut confirm = String::new();
                        io::stdin().read_line(&mut confirm)?;
                        if confirm.trim().to_lowercase() == "y" {
                            let pcir_ptr =
                                unsafe { buffer.as_ptr().add(offset + pcir_offset) as *mut Pcir };
                            unsafe { (*pcir_ptr).vendor = vendor_val };
                        }
                    }
                }

                // Interactive device ID modification
                let pcir_device_val = pcir.device;
                println!("\tModify device ID {:04x}? (y/n): ", pcir_device_val);
                io::stdout().flush()?;
                let mut input = String::new();
                io::stdin().read_line(&mut input)?;
                let answer = input.trim().to_lowercase();
                if answer == "y" {
                    println!("New device ID: ");
                    let mut new_device = String::new();
                    io::stdin().read_line(&mut new_device)?;
                    if let Ok(device_val) = u16::from_str_radix(new_device.trim(), 16) {
                        println!("Overwrite device ID with {:04x}? (y/n): ", device_val);
                        io::stdout().flush()?;
                        let mut confirm = String::new();
                        io::stdin().read_line(&mut confirm)?;
                        if confirm.trim().to_lowercase() == "y" {
                            let pcir_ptr =
                                unsafe { buffer.as_ptr().add(offset + pcir_offset) as *mut Pcir };
                            unsafe { (*pcir_ptr).device = device_val };
                        }
                    }
                }
            }

            if pcir.last == 0 {
                offset += 512;
                continue;
            }

            println!("\tLast image");

            // Checksum calculation and correction
            let mut csum: u8 = 0;
            for &byte in &buffer {
                csum = csum.wrapping_add(byte);
            }

            if csum != 0 {
                println!("ROM checksum is invalid, fix? (y/n): ");
                io::stdout().flush()?;
                let mut input = String::new();
                io::stdin().read_line(&mut input)?;
                let answer = input.trim().to_lowercase();
                if answer == "y" {
                    // Correct the checksum fix logic
                    buffer[6] = buffer[6].wrapping_sub(csum);
                    println!("Checksum fixed");
                } else {
                    println!("Checksum not fixed");
                }
            } else {
                println!("ROM checksum OK");
            }

            found = true;
            break;
        }

        offset += 512;
    }

    if !found {
        eprintln!("Error, ran off the end");
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "signature not found",
        ));
    }

    let mut file = File::create(file_path)?;
    file.write_all(&buffer)?;

    Ok(())
}

