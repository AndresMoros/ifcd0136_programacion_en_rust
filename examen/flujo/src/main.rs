fn main() {
    let mut even: Vec<i32> = vec![];
    let mut fifth: Vec<i32> = vec![];
    let mut other: Vec<i32> = vec![];
    let mut both: Vec<i32> = vec![];

    for i in 1..=30 {
        let by_two = i % 2;
        let by_five = i % 5;

        if by_two == 0 {
            even.push(i);
            println!("{i} par");
        }
        if by_five == 0 {
            fifth.push(i);
            println!("{i} x cinco");
        }

        if by_five == 0 && by_two == 0 {
            both.push(i);
            println!("{i} x ambos");
        }

        if (by_five != 0) && (by_two != 0) {
            other.push(i);
        }
    }

    println!("Pares {:?}", even);
    println!("X cinco {:?}", fifth);
    println!("Ambos {:?}", both);
    println!("Ninguno {:?}", other);
    let total: i32 = other.iter().sum();
    println!("Total {:?}", total);
}
