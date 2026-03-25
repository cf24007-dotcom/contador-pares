fn main() {
    let mut pares = 0;
    let mut impares = 0;

    for i in 1..=5 {
        println!("Ingrese el número {}:", i);

        let mut entrada = String::new();
        std::io::stdin()
            .read_line(&mut entrada)
            .expect("Error al leer");

        let numero: i32 = entrada.trim().parse().expect("Número inválido");

        if numero % 2 == 0 {
            pares += 1;
        } else {
            impares += 1;
        }
    }

    println!("Cantidad de números pares: {}", pares);
    println!("Cantidad de números impares: {}", impares);
}
