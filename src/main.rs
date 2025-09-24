mod ejercicios; // aqui le decimos a rust que importe el archivo sum.rs que esta en la misma carpeta src. y tiene que ser el mismo nombre del archivo


// IMPORTACION DE MODULOS EN RUST, POR AHORA ESTOY USANDO EL EL MOD, YA MAS LUEGO VEO EL USE, SUPONGO QUE EL MOD ES MAS GENERAL O BASICO PARA RUST



fn main() {
    println!("Hello, world!");
    let result = ejercicios::add(5213213,62133);
    println!("El resultado de la suma es : {} ", result  )

}

