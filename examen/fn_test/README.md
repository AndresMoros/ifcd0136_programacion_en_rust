1. Crea una función `suma_impares_i32` que reciba un array slice de i32 (`&[i32]`) y devuelva la suma de los numeros impares
2. En el main pruebala con enteros, con numeros negativos y con un array vacios
3. Añade test unitarios
4. 
## Ejemplos de salida
```rust
[1, 2, 3, 4, 5, 6, 7] -> 16;
[10, 20, 30] -> 0;
[7, 8, 9, 10] -> 16;
[-3, -2, 5, 8, -7] -> -5;
[] -> 0
```

## Ejemplos de test
```rust
#[test]
fn suma_basica() {
    assert_eq!(suma_impares(&[1, 2, 3, 4, 5], 9));
}

fn sin_impares() {
    todo!()
}

fn vacio() {
    todo!()
}

fn con_negativos() {
    todo!()
}
```