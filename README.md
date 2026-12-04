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
- [x] Hablar con un estudiante mediante una caja de diálogo y elegir entre elogiar, pedir un favor o despedirse.
- [ ] Elegir un secreto y dejar que el rumor se propague entre amistades.
- [x] Pedir seguimiento temporal a un estudiante importado y cancelarlo desde el diálogo.
- [ ] Pedir distracciones o que otro estudiante se marche.

### Campus, HUD e inventario

- [x] Recorrer con cámara en tercera persona un campus construido con formas simples, con zonas para aulas, taquillas, comedor y clubes.
- [x] Consultar el día, la hora y el periodo escolar en el HUD, y la reputación en la esquina superior derecha.
- [x] Mostrar el retrato real del estudiante al inspeccionarlo, si los assets originales están disponibles.
- [x] **Demostración** · Recoger, equipar, guardar y soltar el objeto de un encargo.
- [ ] Ampliar el inventario a los objetos y restricciones del juego original.
- [ ] Implementar ataques, caídas con física de *ragdoll*, charcos de sangre y arrastre.
- [ ] Dar a Senpai un aura visual y reacciones propias ante la conducta del jugador.

## Características posteriores al núcleo

- [x] **Núcleo** · Modelar los encargos de estudiantes y su progreso, incluida la tarea de cocina de Amai.
- [ ] Conectar los encargos a las conversaciones y al inventario del campus.
- [ ] Definir el comportamiento común de los rivales y probarlo con Kokona Haruka.
- [x] **Núcleo** · Leer y escribir preferencias por perfil en JSON.
- [x] **Núcleo** · Guardar y cargar el estado completo en XML por ranura.
- [ ] Conectar el guardado a un selector de ranuras en el menú.
- [x] **Núcleo** · Importar y exportar una partida en XML compatible con el original.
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
| `F` | Hablar con el estudiante más cercano |
| `↑` / `↓` y `Enter` | Elegir una opción del diálogo |
| `Esc` | Cerrar el diálogo o una pantalla; en el campus, pausar/reanudar |
| `R` | Aceptar o entregar el encargo junto al tablón marrón |
| `C` | Recoger el objeto dorado cercano, tras aceptar el encargo |
| `V` y `G` | Equipar/guardar o soltar el objeto recogido |
| `1` y `2` | Simular que se porta un objeto sospechoso o un arma para probar las reacciones |
| `F1` y `F2` | Abrir la información del proyecto y los créditos |

Los tres NPC de demostración funcionan al clonar el repositorio. Para añadir la población de tu instalación, apunta `YANDERE_JSON_PATH` al directorio que contiene `Students.json`, o coloca los datos locales en `rust/assets/JSON/`.

El diálogo permite elogiar (elige la personalidad correcta para obtener reputación), pedir seguimiento y despedirse. «Pedir un favor» inicia el seguimiento durante 60 segundos de simulación; repetirlo lo cancela. El estudiante vuelve a su rutina al terminar. La simulación se detiene mientras hay diálogo, pausa o una pantalla de información abierta.

El tablón marrón junto a la entrada ofrece un encargo de demostración. Acércate y pulsa `R`, recoge el cubo dorado con `C` y vuelve al tablón para entregarlo con `R`. Puedes equiparlo con `V`, soltarlo con `G` y recogerlo de nuevo. Este recorrido funciona sin assets originales y reutiliza `TaskPickup`, `TaskManager` e `InventoryMenuScript`. El contenido y la entrega son propios del prototipo; los encargos originales todavía necesitan conexión al diálogo y al guardado.

El port también busca `YandereSimulator/YandereSimulator_Data/StreamingAssets` automáticamente. Si tu instalación está en otro sitio, apunta `YANDERE_STREAMING_ASSETS` a esa carpeta: se usarán los retratos y los datos en su sitio, sin copiarlos al repositorio. Los modelos, texturas y la escena de Unity necesitan una extracción previa; el proceso completo está en [ASSETS.md](ASSETS.md).

## Desarrollo y pruebas

El índice de módulos del núcleo está agrupado por subsistemas en `rust/crates/yandere_core/src/lib.rs`.

| Directorio | Contenido |
| --- | --- |
| `rust/crates/yandere_core/src/` | Reglas, estado, estudiantes, clubes, tareas y eventos |
| `rust/crates/yandere_core/src/clubs/` | Miembros, beneficios y actividades de clubes |
| `rust/crates/yandere_core/src/events/` | Eventos escolares y de rivales |
| `rust/crates/yandere_core/src/minigames/` | Combate, DDR y minijuegos de tareas |
| `rust/crates/yandere_core/src/globals/` | Preferencias y estado persistente |
| `rust/crates/yandere_core/src/menu/` | Modelos de menús e interfaz |
| `rust/crates/yandere_core/tests/` | Pruebas de compatibilidad y regresión |
| `rust/crates/yandere_game/src/` | Integración con Bevy y presentación |
| `decompiled/rea/` | Evidencia local de ingeniería inversa, excluida de Git |

El inventario de tipos y métodos sirve para localizar código. La cobertura funcional se comprueba por comportamiento implementado, pruebas y conexión con el ejecutable. Los módulos nuevos requieren contrastar sus métodos con la evidencia antes de marcar una función como completada.

Las reglas, los datos y la persistencia viven en [yandere_core](rust/crates/yandere_core). El ejecutable, los controles, el HUD y los sistemas de Bevy viven en [yandere_game](rust/crates/yandere_game). El flujo para extraer assets, decompilar `Assembly-CSharp.dll` y añadir cada función del README está en [ASSETS.md](ASSETS.md).

Desde `rust/` puedes comprobar la compilación y ejecutar dos conjuntos de pruebas autocontenidos.

```sh
cargo check --locked --workspace
cargo test --locked -p yandere_core --test globals_compat --test sponsor
```

Para ejecutar la suite completa con `cargo test --locked -p yandere_core`, coloca también `Students.json`, `Topics.json`, `Credits.json` y `Misc.json` de tu instalación en `rust/assets/JSON/`. Las pruebas de compatibilidad con esos datos leen esa ruta directamente.

Las pruebas de `yandere_game` arrancan los plugins del juego sin ventana ni GPU y ejercitan entradas de teclado para pausa, conversación, seguimiento e inventario. Ejecuta `cargo test --locked -p yandere_game` desde `rust/`. La comprobación visual del renderizado se hace ejecutando el prototipo.
