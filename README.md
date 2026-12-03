# OpenYandere

## ¿Qué es OpenYandere?

OpenYandere es un proyecto comunitario de código abierto que reimplementa en Rust los sistemas de *Yandere Simulator*. El prototipo usa Bevy. Ya puedes recorrer un campus básico y observar cómo tres estudiantes de demostración siguen sus horarios, se detienen a mirar o huyen según lo que perciben.

## Características principales

Las casillas marcadas describen algo que puedes probar. La etiqueta **núcleo** indica que la regla está implementada en Rust y se prueba independientemente de la interfaz.

### Estudiantes e interacción social

- [x] Seguir una rutina y desplazarse al destino que corresponde a la hora del día.
- [x] Reaccionar a la conducta del jugador y cambiar su reputación cuando hay testigos.
- [x] Inspeccionar con `E` la ficha de un estudiante cargado desde `Students.json`.
- [x] **Núcleo** · Calcular el efecto de un elogio según la personalidad y la habilidad del jugador, registrar amistades y descubrir temas de conversación.
- [ ] Hablar con un estudiante mediante una caja de diálogo y elegir entre elogiar, pedir un favor o despedirse.
- [ ] Elegir un secreto y dejar que el rumor se propague entre amistades.
- [ ] Pedirle a un estudiante que siga al jugador, distraiga a otra persona o se marche.

### Campus, HUD e inventario

- [x] Recorrer con cámara en tercera persona un campus construido con formas simples, con zonas para aulas, taquillas, comedor y clubes.
- [x] Consultar el día, la hora y el periodo escolar en el HUD, y la reputación en la esquina superior derecha.
- [ ] Diseñar el inventario jugable para recoger, equipar y soltar objetos.
- [ ] Implementar ataques, caídas con física de *ragdoll*, charcos de sangre y arrastre.
- [ ] Dar a Senpai un aura visual y reacciones propias ante la conducta del jugador.

## Características posteriores al núcleo

- [x] **Núcleo** · Modelar los encargos de estudiantes y su progreso, incluida la tarea de cocina de Amai.
- [ ] Conectar los encargos a las conversaciones y al inventario del campus.
- [ ] Definir el comportamiento común de los rivales y probarlo con Kokona Haruka.
- [x] **Núcleo** · Leer y escribir preferencias por perfil en JSON.
- [ ] Guardar y cargar una partida completa desde un selector de ranuras.
- [ ] Importar y exportar una partida en XML.
- [x] **Núcleo** · Puntuar las notas del minijuego de baile DDR, calcular combos y registrar el logro al terminar.
- [ ] Hacer jugable la máquina de baile desde el campus.

## Ejecutar el prototipo

Ejecuta estos comandos desde la raíz del repositorio con Rust 1.97.1 o posterior y Cargo instalados.

```sh
cd rust
cargo run --locked -p yandere_game
```

| Control | Acción |
| --- | --- |
| `WASD` y `Shift` | Caminar y correr |
| `T` (mantener) | Adelantar el reloj escolar |
| `E` | Inspeccionar al estudiante importado más cercano |
| `1` y `2` | Simular que se porta un objeto sospechoso o un arma para probar las reacciones |
| `F1` y `F2` | Abrir la información del proyecto y los créditos |

Los tres NPC de demostración funcionan al clonar el repositorio. Para añadir la población de tu instalación, apunta `YANDERE_JSON_PATH` al directorio que contiene `Students.json`, o coloca los datos locales en `rust/assets/JSON/`.

## Desarrollo y pruebas

Las reglas, los datos y la persistencia viven en [yandere_core](rust/crates/yandere_core). El ejecutable, los controles, el HUD y los sistemas de Bevy viven en [yandere_game](rust/crates/yandere_game).

Desde `rust/` puedes comprobar la compilación y ejecutar dos conjuntos de pruebas autocontenidos.

```sh
cargo check --locked --workspace
cargo test --locked -p yandere_core --test globals_compat --test sponsor
```

Para ejecutar la suite completa con `cargo test --locked -p yandere_core`, coloca también `Students.json`, `Topics.json`, `Credits.json` y `Misc.json` de tu instalación en `rust/assets/JSON/`. Las pruebas de compatibilidad con esos datos leen esa ruta directamente.
