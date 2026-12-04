# Assets y flujo de trabajo

El port puede usar los archivos de una instalación local de *Yandere Simulator*
sin copiarlos al repositorio. Hay que distinguir dos clases de contenido.

| Contenido | Dónde está | ¿Se puede usar ya? |
| --- | --- | --- |
| JSON, retratos, música, plantillas, poses, partidas | `YandereSimulator_Data/StreamingAssets/` | Sí, son archivos normales |
| Mallas, texturas, animaciones, escenas y prefabs | `YandereSimulator_Data/*.assets`, `level*` | No directamente: Unity los serializa en un formato propio |
| Lógica del juego | `Managed/Assembly-CSharp.dll` | Se decompila y se porta a Rust |

## Dónde busca el port los assets

`GameAssets` prueba, en este orden:

1. `YANDERE_STREAMING_ASSETS`, si apunta a una carpeta `StreamingAssets`.
2. El padre de `YANDERE_JSON_PATH`, para no romper la configuración anterior.
3. `YandereSimulator/YandereSimulator_Data/StreamingAssets` desde el directorio
   actual o desde los directorios superiores del ejecutable.
4. `rust/assets/StreamingAssets`, si alguien prepara una copia local.

Los archivos originales están en `.gitignore`: no se versionan ni se
redistribuyen. El port funciona sin ellos con los tres estudiantes de
demostración y el campus de primitivas.

## Qué usa ya el prototipo

- `Students.json`, `Topics.json`, `Credits.json` y `Misc.json`.
- `Portraits/Student_<id>.png` en el panel que aparece al inspeccionar con `E`.
- `Settings.txt`, `Poses/` y `SaveData/` están disponibles para las reglas de
  `yandere_core`, aunque la interfaz todavía no las explota todas.

## Extraer los assets 3D

Bevy no puede leer los `.assets` de Unity. La vía recomendada es una extracción
**de una sola vez** a formatos estándar:

```text
rust/assets/extracted/
  school/scene.gltf + texturas
  students/<nombre>.glb
  props/<nombre>.glb
  audio/<nombre>.ogg
```

Herramientas:

- **AssetRipper** para escenas, prefabs, mallas y animaciones completas. Exporta
  un proyecto Unity que después se puede convertir a glTF/FBX.
- **UnityPy** para extracción selectiva por script: texturas (`Texture2D`),
  audio (`AudioClip`), mallas y materiales. Es útil para iconos, retratos de
  inventario y sonidos, no para reconstruir la escuela entera a mano.

La carpeta extraída debe quedar fuera del control de versiones:

```gitignore
/rust/assets/StreamingAssets/
/rust/assets/extracted/
```

Cuando exista `school/scene.gltf`, el siguiente paso es sustituir las cajas de
`layout.rs` por la escena real. `SchoolLayout` seguirá siendo la capa semántica:
sus destinos (puerta, taquillas, asientos, hangouts) pueden leerse de un JSON
generado al extraer la escena, sin tocar la simulación de `yandere_core`.

## Decompilar y portar la lógica

La DLL principal es `Managed/Assembly-CSharp.dll`. El código decompilado va a
`decompiled/`, que también está ignorado. El flujo por característica es:

1. Localizar la clase original y entender la regla, no el ciclo de vida de
   Unity.
2. Portar la regla a `yandere_core` con datos de entrada y salida claros.
3. Añadir una prueba que fije el comportamiento observado.
4. Conectar la regla en `yandere_game` (sistema, HUD, input o mundo).
5. Sustituir el placeholder por el asset real cuando esté extraído.
6. Marcar la casilla del README solo cuando se pueda probar en el juego.

Así la decompilación y los assets avanzan en paralelo: una función nueva no
tiene que esperar a que el campus esté completo, y una mejora visual no tiene
que esperar a que toda la lógica esté portada.

## Mapa del README

| Función pendiente | Referencia original | Núcleo / juego | Assets necesarios |
| --- | --- | --- | --- |
| Conectar «pedir un favor» a la ventana de encargos | `TaskWindowScript` | `yandere_core::task_window`, `dialogue` | Ninguno |
| Elegir secreto y propagar rumor | `RumorScript`, `StudentScript` | `yandere_core::social`, `witness` | Ninguno |
| Pedir seguir, distraer o marcharse | `StudentScript` | `yandere_core::interaction` | Ninguno |
| Inventario jugable | `InventoryScript`, `PickUpScript` | `yandere_core::bucket_contents` | Iconos y modelos extraídos |
| Ataques, ragdoll, sangre y arrastre | `WeaponScript`, `RagdollScript` | Física nueva en el juego | Modelos, animaciones, texturas |
| Aura y reacciones de Senpai | `SenpaiScript` | `yandere_core::globals::senpai_globals` | Shader o textura del aura |
| Encargos conectados al diálogo | `TaskManager`, `TaskScript` | `yandere_core::task_*` | Objetos e iconos |
| Rivales y Kokona | `RivalScript`, `StudentScript` | `yandere_core::modern_rival_task` | Modelos y animaciones |
| Guardar/cargar por ranuras | `SaveFileScript`, `PlayerGlobals` | `yandere_core::globals`, `prefs` | Ninguno |
| Importar/exportar XML | `SaveFileScript` | `yandere_core` | Ninguno |
| Máquina DDR jugable | `DDRMinigameScript` | `yandere_core::ddr` | Modelo, música y flechas |

## Regla de oro

Los assets no se copian al repositorio y la lógica no se copia literalmente de
Unity: se reimplementa y se prueba. El repositorio publica código; cada persona
aporta su propia instalación del juego para obtener los assets.
