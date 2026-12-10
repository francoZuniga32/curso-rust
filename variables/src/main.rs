fn main() {
    // este punto falla, descomentelo para probar

    // let x = 5;
    // println!("The value of x is: {x}");
    // x = 6;
    // println!("The value of x is: {x}");

    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    //contantes
    const SEGUNDOS_EN_MINUTO : u32 = 60;
    const MINUTOS_EN_HORA : u32 = 60;
    const SEGUNDOS_EN_TRES_HORAS : u32 = SEGUNDOS_EN_MINUTO * MINUTOS_EN_HORA * 3;
    
    println!("Segundos en tres horas: {SEGUNDOS_EN_TRES_HORAS}");

    //shadowing
    let x2 = 5;

    let x2 = x2 + 1;

    {
        let x2 = x2 * 2;
        println!("The value of x in the inner scope is: {x2}");
    }

    println!("The value of x is: {x2}");

    //tipos
    //enteros

    let _entero_8bits : u8 = b'A';
    let _entero_16bits : u16 = 0xffff;
    let _entero_32bits: u32 = 0xffff_ffff;
    let _entero_16bits: u64 = 0xffff_ffff_ffff_ffff;
    let _entero_128bits: u128 = 0xffff_ffff_ffff_ffff_ffff_ffff_ffff_ffff;
    //este seria el tamaño de la arquitectura de la pc
    let _entero_usize : usize = 0xffff_ffff_ffff_ffff;

    //literales numericos

    let _binario : u8 = 0b0011_1111;
    let _octal : u8 = 0o14;
    let _hex : u8 = 0xff;
    let _decimal : u16 = 1_000;
    let _byte : u8 = b'A';

    // tipos flotantes
    let _flotante_base_64 = 2.0;
    let _flotante_base_32 :f32 = 3.0;

    //operaciones
    // suma
    let sum = 5 + 10;

    // resta
    let res = 95.5 - 4.3;

    // multiplicacion
    let prod = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1 esto funciona solo con enteros.

    // modulo
    let remainder = 43 % 5;

    //boleanos
    let _true: bool = true;
    let _false: bool = false;

    //caracter - Unicode
    let c :char = 'z';
    let heart_eyed_cat: char = '😻';



}
