// COMUNICACION ENTRE THREADS

use std::{sync::mpsc, thread, time::Duration};

fn main() {
    // Creamos un canal, que retorna dos elementos un transmisor y un receptor

    let (tx, rx) = mpsc::channel();

    // Enviar el mensaje

    thread::spawn(move || {
        // Enviar mensaje al hilo principal
        let msg = String::from("Hola Mundo!");
        println!("Mensaje enviado (hilo secundario): {}", msg);
        thread::sleep(Duration::from_secs(2));
        tx.send(msg).unwrap();
    });

    // Recibir el mensaje

    let msg = rx.recv().unwrap();

    println!("Mensaje recibido (hilo principal): {}", msg)
}
