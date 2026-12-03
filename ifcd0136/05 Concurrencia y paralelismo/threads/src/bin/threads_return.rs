use std::thread;

fn main() {
    let threads: Vec<_> = (0..4).map(|n| thread::spawn(move || n * n)).collect();

    for t in threads {
        println!("{}", t.join().unwrap());
    }

    let data = vec![1, 2, 3, 4, 5, 6];
    let threads_2: Vec<_> = data
        .into_iter()
        .map(|n| thread::spawn(move || n * n))
        .collect();
}
