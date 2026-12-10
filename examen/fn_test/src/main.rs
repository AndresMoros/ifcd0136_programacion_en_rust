fn suma_impares_i32(numeros: &[i32]) -> i32 {
    numeros.iter().filter(|&&n| n % 2 != 0).sum()
}

fn main() {
    let enteros = [];
    let negativos = [-3, -2, 5, 8, -7];
    let vacio: [i32; 0] = [];

    println!("{:?} -> {}", enteros, suma_impares_i32(&enteros));
    println!("{:?} -> {}", negativos, suma_impares_i32(&negativos));
    println!("{:?} -> {}", vacio, suma_impares_i32(&vacio));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_basica() {
        assert_eq!(suma_impares_i32(&[1, 2, 3, 4, 5]), 9);
        assert_eq!(suma_impares_i32(&[1, 2, 3, 4, 5, 6, 7]), 16);
        assert_eq!(suma_impares_i32(&[7, 8, 9, 10]), 16);
    }

    #[test]
    fn sin_impares() {
        assert_eq!(suma_impares_i32(&[10, 20, 30]), 0);
    }

    #[test]
    fn vacio() {
        assert_eq!(suma_impares_i32(&[]), 0);
    }

    #[test]
    fn con_negativos() {
        assert_eq!(suma_impares_i32(&[-3, -2, 5, 8, -7]), -5);
    }
}
