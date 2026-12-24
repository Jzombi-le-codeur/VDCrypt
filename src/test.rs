use std::fs;
use std::io::{Read, Write};

fn main() {
    // Path
    const PATH: &str = "D:\\test.txt";

    // Lire
    println!("----------- LECTURE 1 ----------------");
    let file_content: String = fs::read_to_string(PATH).unwrap_or_else(|e| {
        panic!("ERREUR LORS DE LA LECTURE: {}", e);
    });
    println!("Contenu de test.txt : {file_content}");

    // Ecrire
    let content: String = String::from("CACA QUI PUE");
    println!("----------- ECRITURE 1 ----------------");
    fs::write(PATH, &content).unwrap_or_else(|e| {
        eprintln!("ERREUR LORS DE L'ÉCRITURE: {}", e);
    });
    println!("{} ECRIT DANS text.txt", &content);

    // Lire avec file
    println!("----------- LECTURE 2 ----------------");
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(false)
        .open(PATH)
        .unwrap_or_else(|e| {
            panic!("ERREUR LORS DE L'OUVERTURE DU FICHIER : {}", e);
        });

    let mut file_content_: String = String::new();
    file.read_to_string(&mut file_content_).unwrap_or_else(|e| {
        panic!("ERREUR LORS DE LA LECTURE: {}", e);
    });
    println!("Contenu de test.txt : {file_content}");

    // Ecrire avec file (en append)
    let content: String = String::from("\nPIPI QUI PUE");
    println!("----------- ECRITURE 2 ----------------");
    let mut file = fs::OpenOptions::new()
        .read(false)
        .write(true)
        .append(true)
        .open(PATH)
        .unwrap_or_else(|e| {
            panic!("ERREUR LORS DE L'OUVERTURE DU FICHIER : {}", e);
        });

    file.write(content.as_bytes()).unwrap_or_else(|e| {
        panic!("ERREUR LORS DE L'ECRITURE: {}", e);
    });
    println!("{} ECRIT DANS text.txt", &content);
}