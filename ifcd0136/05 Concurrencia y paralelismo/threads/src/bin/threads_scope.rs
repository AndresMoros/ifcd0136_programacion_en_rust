use std::thread;
fn main() {
    let datos = vec![1, 2, 3, 4];
    thread::scope(|s| {
        s.spawn(|| println!("Hilo 1 ve: {:?}", datos));
        s.spawn(|| println!("Hilo 2 ve: {:?}", datos));
    });
    // Aquí ya terminaron todos los hilos, no hace falta llamar a join()
    println!("Sigo teniendo `datos`: {:?}", datos);

    // DEVOLVER DATOS CON UN SCOPE
    let numeros = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let (izq, der) = numeros.split_at(numeros.len() / 2);
    let total = thread::scope(|s| {
        let h1 = s.spawn(|| izq.iter().sum::<i32>());
        let h2 = s.spawn(|| der.iter().sum::<i32>());
        h1.join().unwrap() + h2.join().unwrap()
    });
    println!("Suma total: {}", total); // 36
}
