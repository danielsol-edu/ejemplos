use std::env;
use std::process;

fn main() {

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Uso: {} numero de iteraciones", args[0]);
        process::exit(1);
    }
    let limite = args[1].parse().unwrap_or_else(|err| {
        eprintln!("Error al convertir el argumento a número: {}", err);
        process::exit(1);
    });
    //println!("Ciclo for con rango: {} iteraciones", limite);
    
    //Ciclo do-while no disponible.
    let mut i = 1;
    loop {
        i += 1;
        if i > limite {
            break;
        }
        println!("{}", i);
    } 

    //println!("Ciclo while:");
    i = 1;
    while i <= limite {
        println!("{}", i);
        i += 1;
    }

    //Ciclo for
    for i in 0..=limite {
        println!("{}", i);
    }

    //Iterando sobre un conjunto de elementos
    let vector: Vec<u8> = (0..limite).collect();
    for elemento in &vector {
        println!("Elemento: {} de {}", elemento, limite);
    }

    //Existen espresiones para operar sobre colecciones, como map, filter, fold, etc.
    println!("Suma de elementos del vector: {}", vector.iter().sum::<u8>());
}
