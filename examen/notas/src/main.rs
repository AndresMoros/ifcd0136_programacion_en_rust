#[derive(Debug)]
enum Calificacion {
    Suspenso,
    Aprobado,
    Notable,
    Sobresaliente,
}

struct Estudiante {
    nombre: String,
    notas: Vec<f64>,
}

impl Estudiante {
    pub fn media(&self) -> f64 {
        if self.notas.is_empty() {
            return 0.0;
        }

        let suma: f64 = self.notas.iter().sum();
        suma / self.notas.len() as f64
    }

    fn calificacion(&self) -> Calificacion {
        let media = self.media();
        if media < 5.0 {
            Calificacion::Suspenso
        } else if media < 7.0 {
            Calificacion::Aprobado
        } else if media < 9.0 {
            Calificacion::Notable
        } else {
            Calificacion::Sobresaliente
        }
    }
}

fn main() {
    let estudiantes = vec![
        Estudiante {
            nombre: String::from("Rosa"),
            notas: vec![9.5, 8.0, 10.0],
        },
        Estudiante {
            nombre: String::from("Juan"),
            notas: vec![4.0, 3.5, 6.0],
        },
        Estudiante {
            nombre: String::from("Jorge"),
            notas: vec![7.0, 6.5, 8.0],
        },
        Estudiante {
            nombre: String::from("Jaime"),
            notas: vec![5.0, 5.5, 6.0],
        },
    ];

    for estudiante in &estudiantes {
        println!(
            "Nombre: {} | Media: {:.2} | Calificación: {:?}",
            estudiante.nombre,
            estudiante.media(),
            estudiante.calificacion()
        );
    }
}
