# Variables

- las variables por defecto son inmutables, por lo que una vez asignado el valor este no podra ser cambiado.
- podemos hacer que una variable mute agregando el modificador `mut` algo como `let mut x = 5`

- las constantes no permiten hacer uso de la palabra reservada `mut`.
- toman el valor de una exprecion constante, no pueden tomar valores que se calculan en tiempo de ejecucion.

## Shadowing
- es un mecanismo por el cual una variable queda oculta por otra, queda oculta por que esta nueva variable hace uso del nombre de esta.
- entonces una variable x ahora dentro de este bloque es instanciada de nuevo con otro valor, dentro de este bloque la nueva variable oculta la anterior.