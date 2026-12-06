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
}
