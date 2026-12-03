use std::thread;
use std::time::Duration;

fn main() {
    // La variable data pertenece al hilo main
    let data = vec![1, 2, 3, 4, 5];

    thread::sleep(Duration::from_millis(1000));
    println!("En el hilo principal {:?}", data);

    let handle = thread::spawn(move || {
        println!("En el hilo secundario {:?}", data);
    });

    
    
    handle.join().unwrap();
}
