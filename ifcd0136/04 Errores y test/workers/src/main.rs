use workers::empleado::Empleado;

fn main() {
     let empleado = Empleado::nuevo(
        String::from("Juanito"),
        String::from("Donnald"),
        50_000.00,
        String::from("Juanito@reynholm.com")
    );

    println!("-----------------------------");
    println!("Nombre: {}", empleado.obtener_nombre());
    println!("Apellido: {}", empleado.obtener_primer_apellido());
    println!("Sueldo bruto anual: {}", empleado.obtener_sueldo_bruto_anual());
    println!("Correo electrónico: {}", empleado.obtener_correo_electronico());
    println!("-----------------------------");  
  

}


