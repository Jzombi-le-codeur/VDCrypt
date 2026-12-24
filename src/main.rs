// Filesystem crates
use std::fs;
use std::io::{Read, Write};
use std::mem::transmute;
// Cryptography crates
use aes::Aes256;
use aes::cipher::{Array, BlockCipherEncrypt, BlockCipherDecrypt, KeyInit};
use aes::cipher::typenum::U32;
use xts_mode::{Xts128, get_tweak_default};

fn generate_key() -> [[u8; 32]; 2] {
    // Generate key
    let key: [u8; 64] = [0; 64];

    // Split key
    let (key1, key2) = key.split_at(32);
    let key1 = key1.try_into().unwrap();
    let key2 = key2.try_into().unwrap();

    // Return keys
    [key1, key2]
}

fn init() {
    // Remove datas files
    fs::remove_file("datas").unwrap();
    fs::remove_file("encrypted_datas").unwrap();
    fs::remove_file("decrypted_datas").unwrap();

    // Create datas files
    fs::File::create("datas").unwrap();
    fs::File::create("encrypted_datas").unwrap();
    fs::File::create("decrypted_datas").unwrap();
}

fn encrypt_disk(keys: [[u8; 32]; 2]) -> std::io::Result<()> {
    println!("----------------------- CHIFFREMENT ----------------------------");
    // Initialize keys
    let [key1, key2] = keys;
    let key1: Array<u8, U32> = Array::from(key1);
    let key2: Array<u8, U32> = Array::from(key2);

    // Initialize ciphers
    let cipher1 = Aes256::new(&key1);
    let cipher2 = Aes256::new(&key2);
    let xts = Xts128::<Aes256>::new(cipher1, cipher2);

    // Open disk
    let mut disk = fs::OpenOptions::new()
        .read(true)
        .write(false)
        .open(r"\\.\F:")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING PARTITION : {}", e)
        });

    // Open datas files
    let mut encrypted_datas = fs::OpenOptions::new()
        .write(true)
        .append(true)
        .open("encrypted_datas")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING PARTITION : {}", e)
        });
    let mut datas = fs::OpenOptions::new()
        .write(true)
        .append(true)
        .open("datas")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING PARTITION : {}", e)
        });

    // Encrypt disk
    let mut buffer: [u8; 512] = [0; 512];
    let sector_size: usize = 512;
    let mut read_sectors: u128 = 0;
    loop {
        // Read disk
        let bytes_read = disk.read(&mut buffer)?;

        // Check if the entire disk has been read
        if bytes_read == 0 {
            return Ok(())
        }
        datas.write_all(&buffer)?;

        // Encrypt disk
        xts.encrypt_area(&mut buffer, sector_size, read_sectors, get_tweak_default);
        encrypted_datas.write_all(&buffer)?;
        read_sectors += 1;
    }
}

fn decrypt_disk(keys: [[u8; 32]; 2]) -> std::io::Result<()> {
    println!("----------------------- DECHIFFREMENT ----------------------------");
    // Initialize keys
    let [key1, key2] = keys;
    let key1: Array<u8, U32> = Array::from(key1);
    let key2: Array<u8, U32> = Array::from(key2);

    // Initialize ciphers
    let cipher1 = Aes256::new(&key1);
    let cipher2 = Aes256::new(&key2);
    let xts = Xts128::<Aes256>::new(cipher1, cipher2);

    // Open datas files
    let mut encrypted_datas = fs::OpenOptions::new()
        .read(true)
        .open("encrypted_datas")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING PARTITION : {}", e)
        });
    let mut decrypted_datas = fs::OpenOptions::new()
        .write(true)
        .append(true)
        .open("decrypted_datas")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING PARTITION : {}", e)
        });

    // Decrypt disk
    let mut buffer: [u8; 512] = [0; 512];
    let sector_size: usize = 512;
    let mut read_sectors: u128 = 0;
    loop {
        // Read disk
        let bytes_read = encrypted_datas.read(&mut buffer)?;

        // Check if the entire disk has been read
        if bytes_read == 0 {
            return Ok(())
        }

        // Encrypt disk
        xts.decrypt_area(&mut buffer, sector_size, read_sectors, get_tweak_default);
        decrypted_datas.write_all(&buffer)?;
        read_sectors += 1;
    }
}

fn compare() {
    println!("----------------------- RESULTATS DATAS ----------------------------");
    let mut decrypted_datas = fs::OpenOptions::new()
        .read(true)
        .open(r"decrypted_datas")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING PARTITION : {}", e)
        });
    let mut datas = fs::OpenOptions::new()
        .read(true)
        .open(r"datas")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING DATAS : {}", e)
        });
    let mut decrypted_datas_buffer: [u8; 512] = [0; 512];
    let mut datas_buffer: [u8; 512] = [0; 512];
    let mut i = 0;
    let mut test = false;
    loop {
        i += 1;
        let decrypted_datas_bytes_read = decrypted_datas.read(&mut decrypted_datas_buffer).unwrap_or_else(|e| {
            panic!("{}", e);
        });
        let datas_bytes_read = datas.read(&mut datas_buffer).unwrap_or_else(|e| {
            panic!("{}", e);
        });
        if decrypted_datas_bytes_read == 0 || datas_bytes_read == 0 {
            test = true;
            break
        }
        if decrypted_datas_buffer != datas_buffer {
            println!("DATA ET decrypted_datasS PAS PAREILS");
            println!("{i} essais");
            break
        }
    }
    if test {
        println!("DATA ET DECRYPTED_DATAS PAREILS");
    } else {
        println!("DATA ET DECRYPTED_DATAS DIFFERENTS");
    }
}

fn compare_disk() {
    println!("----------------------- RESULTATS DATAS ----------------------------");
    let mut disk = fs::OpenOptions::new()
        .read(true)
        .open(r"\\.\F:")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING PARTITION : {}", e)
        });
    let mut datas = fs::OpenOptions::new()
        .read(true)
        .open(r"datas")
        .unwrap_or_else(|e| {
            panic!("ERROR WHEN OPENING DATAS : {}", e)
        });
    let mut disk_buffer: [u8; 512] = [0; 512];
    let mut datas_buffer: [u8; 512] = [0; 512];
    let mut i = 0;
    let mut test = false;
    loop {
        i += 1;
        let disk_bytes_read = disk.read(&mut disk_buffer).unwrap_or_else(|e| {
            panic!("{}", e);
        });
        let datas_bytes_read = datas.read(&mut datas_buffer).unwrap_or_else(|e| {
            panic!("{}", e);
        });
        if disk_bytes_read == 0 || datas_bytes_read == 0 {
            test = true;
            break
        }
        if disk_buffer != datas_buffer {
            println!("DATA ET DISKS PAS PAREILS");
            println!("{i} essais");
            break
        }
    }
    if test {
        println!("DATA ET DISK PAREILS");
    } else {
        println!("DATA ET DISK DIFFERENTS");
    }
}

fn main() {
    // Generate keys
    let keys = generate_key();

    // Init datas files
    init();

    // Encrypt disk
    let instant = std::time::Instant::now();
    encrypt_disk(keys).unwrap();
    println!("Disque chiffré en : {} sec", (std::time::Instant::now() - instant).as_secs_f64());

    // Decrypt disk
    let instant = std::time::Instant::now();
    decrypt_disk(keys).unwrap();
    println!("Disque déchiffré en : {} sec", (std::time::Instant::now() - instant).as_secs_f64());

    // Check
    compare();
    compare_disk();
}