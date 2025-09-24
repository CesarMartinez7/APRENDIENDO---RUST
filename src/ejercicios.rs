




// Utilizamos el la monenclatura pub para hacer publica la funcion y pueda ser utilizada en otros arcchivos, ya que rust por default las tienen en privado


// se pone adelante de la funcion para hacerla publica y en el componete main.rs se importa con el use o mod, faltaria ver de todas formas


pub fn add(number: i32, number2: i32) -> i32 {
    return number + number2
}
