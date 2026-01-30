use std::env;
use std::fs::File;
use std::io::{self, Read, BufReader};

fn main() -> io::Result<()> {
    // Get the file path from command line arguments
    let args: Vec<String> = env::args().collect();
    
    // If a filename is provided, read from it; otherwise, read from stdin
    let mut input: Box<dyn Read> = if args.len() > 1 {
        Box::new(BufReader::new(File::open(&args[1])?))
    } else {
        Box::new(io::stdin())
    };

    let mut buffer = [0u8; 16];
    let mut offset = 0;

    loop {
        let bytes_read = input.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }

        // 1. Offset
        print!("{:08x}  ", offset);

        // 2. Hex Values
        for i in 0..16 {
            if i < bytes_read {
                print!("{:02x} ", buffer[i]);
            } else {
                print!("   ");
            }
            if i == 7 {
                print!(" "); // Extra space after 8 bytes
            }
        }

        // 3. ASCII Sidebar
        print!(" |");
        for i in 0..bytes_read {
            let byte = buffer[i];
            if byte.is_ascii_graphic() || byte == b' ' {
                print!("{}", byte as char);
            } else {
                print!(".");
            }
        }
        println!("|");

        offset += bytes_read;
    }

    Ok(())
}