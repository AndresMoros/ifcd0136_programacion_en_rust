/// Representa un empleado con nombre, primer apellido,
/// sueldo bruto anual y correo electrónico.
pub struct Empleado {
    /// Nombre del empleado
    nombre: String,

    /// Primer apellido del empleado
    primer_apellido: String,

    /// Sueldo bruto anual del empleado
    sueldo_bruto_anual: f64,

    /// Correo electrónico del empleado
    correo_electronico: String,
}

impl Empleado {
    /// Tasa del IRPF (Impuesto sobre la renta de las personas físicas)
    pub const IRPF: f32 = 0.30;

    /// Constructor de empleado
    ///
    /// # Parámetros
    ///
    /// `nombre`: Nombre del empleado
    /// `primer_apellido`: Primer apellido del empleado
    /// `sueldo_bruto_anual`: sueldo bruto anual del empleado
    /// `correo_electronico`: Correo electrónico del empleado
    ///
    /// # Retorno
    ///
    /// Una nueva instancia de `Empleado`
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let empleado = Empleado::nuevo(
    /// String::from("Juanito"),
    /// String::from("Donnald"),
    /// 50_000.00,
    /// String::from("Juanito@reynholm.com"),);
    /// ```
    pub fn nuevo(
        nombre: String,
        primer_apellido: String,
        sueldo_bruto_anual: f64,
        correo_electronico: String,
    ) -> Empleado {
        Empleado {
            nombre,
            primer_apellido,
            sueldo_bruto_anual,
            correo_electronico,
        }
    }

    /// Devuelve el nombre de la empresa
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let nombre_empresa = Empleado::nombre_empresa();
    /// assert_eq!(nombre_empresa, "Industrias Reynholm");
    /// ```
    pub fn nombre_empresa() -> String {
        String::from("Industrias Reynholm")
    }
    /// Devuelve una referencia al nombre del empleado
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let empleado = Empleado::nuevo(
    ///     String::from("Juanito"),
    ///     String::from("Donnald"),
    ///     50_000.00,
    ///     String::from("Juanito@reynholm.com"),
    /// );
    /// assert_eq!(empleado.obtener_nombre(), "Juanito");
    /// ```
    pub fn obtener_nombre(&self) -> &String {
        &self.nombre
    }

    /// Devuelve una referencia al primer apellido del empleado
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let empleado = Empleado::nuevo(
    ///     String::from("Juanito"),
    ///     String::from("Donnald"),
    ///     50_000.00,
    ///     String::from("Juanito@reynholm.com"),
    /// );
    /// assert_eq!(empleado.obtener_primer_apellido(), "Donnald");
    /// ```
    pub fn obtener_primer_apellido(&self) -> &String {
        &self.primer_apellido
    }

    /// Devuelve el sueldo bruto del empleado
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let empleado = Empleado::nuevo(
    ///     String::from("Juanito"),
    ///     String::from("Donnald"),
    ///     50_000.00,
    ///     String::from("Juanito@reynholm.com"),
    /// );
    /// assert_eq!(empleado.obtener_sueldo_bruto_anual(), 50_000.00);
    /// ```
    pub fn obtener_sueldo_bruto_anual(&self) -> f64 {
        self.sueldo_bruto_anual
    }

    /// Devuelve una referencia al correo electrónico del empleado
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let empleado = Empleado::nuevo(
    ///     String::from("Juanito"),
    ///     String::from("Donnald"),
    ///     50_000.00,
    ///     String::from("Juanito@reynholm.com"),
    /// );
    /// assert_eq!(empleado.obtener_correo_electronico(), "Juanito@reynholm.com");
    /// ```
    pub fn obtener_correo_electronico(&self) -> &String {
        &self.correo_electronico
    }

    /// Comprueba si el sueldo bruto anual del empleado
    /// es mayor que una cantidad dada
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let empleado = Empleado::nuevo(
    ///     String::from("Juanito"),
    ///     String::from("Donnald"),
    ///     50_000.00,
    ///     String::from("Juanito@reynholm.com"),
    /// );
    /// assert!(empleado.sueldo_mayor_que(40_000.0));
    /// assert!(!empleado.sueldo_mayor_que(60_000.0));
    /// ```
    pub fn sueldo_mayor_que(&self, cantidad: f64) -> bool {
        self.sueldo_bruto_anual > cantidad
    }

    /// Modificar el correo electrónico del empleado
    ///
    /// # Ejemplo
    ///
    /// ```
    /// use workers::empleado::Empleado;
    ///
    /// let mut empleado = Empleado::nuevo(
    ///     String::from("Juanito"),
    ///     String::from("Donnald"),
    ///     50_000.00,
    ///     String::from("Juanito@reynholm.com"),
    /// );
    /// empleado.modificar_correo_electronico(String::from("nuevo@reynholm.com"));
    /// assert_eq!(empleado.obtener_correo_electronico(), "nuevo@reynholm.com");
    /// ```
    pub fn modificar_correo_electronico(&mut self, nuevo_correo: String) {
        self.correo_electronico = nuevo_correo;
    }
}
