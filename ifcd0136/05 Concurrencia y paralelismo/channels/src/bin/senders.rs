use std::sync::mpsc;
use std::thread;
use std::time::Duration;
fn main() {
    let (tx, rx) = mpsc::channel(); // tx = transmisor, rx = receptor
    let tx2 = tx.clone();
    //hebra 1
    thread::spawn(move || {
        for count in 1..=5 {
            let mensaje = String::from("Hola desde el hilo");
            //enviar mensaje a hebra principal
            tx.send(format!("{}: {}", mensaje, count)).unwrap();
            thread::sleep(Duration::from_secs(2)); //se envía y espera 2 segundos
        }
    });
    
    //hebra 2
    thread::spawn(move || {
        let mut mensaje = String::from("Letra: ");
        for caracter in ['a', 'b', 'c', 'd', 'e'].iter() {
            mensaje.push(*caracter);
            println!("Letra enviada: {}", caracter);
            println!("Mensaje: {}", mensaje);
            thread::sleep(Duration::from_secs(2)); //se envía y espera 2 segundos
        }
        tx2.send(mensaje).unwrap();
        //enviar mensaje a hebra principal
    });
    //recibir mensajes
    for msg in rx {
        println!("Mensaje recibido: {}", msg);
    }
}
