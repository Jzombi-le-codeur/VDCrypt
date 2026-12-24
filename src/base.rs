use std::fs;
use std::io::{Read, Write};
use std::time;

struct Header {
    block_size: usize
}

fn main() {
    let header: Header = Header {
        block_size: 1024*1024
    };

    // Ouvrir la partition
    let mut partition = fs::OpenOptions::new()
        .read(true)
        .write(false)
        .open(r"\\.\F:")
        .unwrap_or_else(|e| {
            panic!("Erreur lors de l'ouverture de la partition : {}", e);
        });

    let mut buffer: Vec<u8> = vec![0u8; header.block_size];
    let mut read_bytes: u64 = 0;

    let start = time::Instant::now();
    loop {
        let bytes_read = partition.read(&mut buffer).unwrap_or_else(|e| {
            panic!("ERREUR LORS DE LA LECTURE DE LA PARTITION : {}", e);
        });

        if bytes_read == 0 {
            break
        }

        // println!("{}", bytes_read);
        read_bytes += bytes_read as u64;
    }

    println!("{} bytes read in {} sec", read_bytes, start.elapsed().as_secs_f64());
}
