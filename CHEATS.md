# Cheats de Yandere Simulator (Linux / Wine)

El juego está en `YandereSimulator/` y se ejecuta con el prefijo `~/.wine`
(DXVK + vcrun2022 ya instalados).

---

## 1. Activar el menú de debug

El script de cheats ya deja el debug activado en tu partida guardada.
Si empiezas una partida nueva, tienes dos formas:

1. **En la escuela**, escribe las letras `D` `E` `B` `U` `G` seguidas
   (no hace falta ningún cuadro de texto; el juego escucha el teclado).
2. O ejecuta otra vez el editor de cheats (ver sección 3).

Después, dentro de la escuela:

| Tecla | Acción |
|---|---|
| `\` (barra invertida) | Abrir / cerrar el menú de debug |
| `]` o `?` | Abrir el menú de Easter Eggs |

> **Teclado español:** la barra invertida suele estar en `AltGr + º`
> (la tecla a la izquierda del `1`). Si no responde, prueba la tecla física
> que está encima de `Enter` o la tecla `+`. El juego usa el código de tecla
> de la posición US, así que puede variar según la distribución.

---

## 2. Teclas del menú de debug

### Tiempo y días
| Tecla | Acción |
|---|---|
| `+` | Acelerar el tiempo. Con el menú abierto, avanza 10 minutos |
| `-` | Ralentizar el tiempo |
| `Pause/Break` | Congelar el tiempo (otra vez para reanudar) |
| `Backspace` | Terminar el día a las 17:59 |
| `1` … `5` | Cambiar al lunes … viernes |
| `W` | Avanzar una semana |
| `B` | Reiniciar el día y emparejar a Osana/Kaguya con Kyuji/Banri |
| `~` | Reiniciar el día (fuera del menú). Con el menú abierto: borrar todo el progreso |

### Dinero, reputación y stats
| Tecla | Acción |
|---|---|
| `R` | Ciclar reputación: alta → baja → normal |
| `S` | Maximizar Seducción, Fuerza y rellenar la ficha del estudiante |
| `P` | +20 Info Points. En el menú de Study Points casi maximiza Educación Física |
| `+` / `-` | Subir/bajar la reputación de un estudiante (en su ficha) |

### Teletransportes
| Tecla | Acción |
|---|---|
| `6` | Delante del instituto |
| `7` | Aula 2-1 (tu clase) |
| `8` | Laboratorio de informática |
| `9` | Azotea (con Midori/Hanae) |
| `0` | Delante de los vestuarios femeninos |
| `Left Ctrl` | Club de Ocultismo (avanza a las 16:55) |
| `Right Ctrl` | Club de Jardinería |
| `Space` | Club de Artes Marciales con Budo/Sachihiko (16:55) |
| `Left Alt` | Club de Música Ligera con armas (07:05) |
| `D` | Llevar a los Delincuentes a la Incineradora |

### Desbloqueos y utilidades
| Tecla | Acción |
|---|---|
| `Z` | Matar a todos los estudiantes excepto a Senpai |
| `C` | Desbloquear todas las cintas del Director |
| `L` | Desbloquear el secreto oscuro de Osana/Kaguya |
| `G` | Hacer amiga a Osana/Kaguya y llevarla a la azotea con el destornillador |
| `O` | Obtener el teléfono de la rival sin robarlo |
| `U` | Hacer amigos a Osana/Kaguya y Kyuji/Banri; aprender sus temas |
| `K` | Aparecer Sakyu/Yui con la mente rota en la puerta |
| `N` | Aparecer llave de tubería, destornillador, regleta y snacks |
| `F` | Aparecer pantalla verde junto al Árbol de la Confesión |
| `A` | Cambiar la atmósfera escolar (reinicia el día) |
| `Q` | Censurar la ropa interior de las estudiantes |
| `T` | Cámara al hombro con el zoom al máximo |
| `F1` … `F6` | Cambiar de uniforme (reinicia el día) |
| `F8` | Censurar la sangre |
| `F9` | Censurar las animaciones de asesinato |

> Algunas teclas pueden cambiar entre builds. Si una no responde, prueba
> las del menú de Easter Eggs o usa el editor de guardado.

---

## 3. Editor de guardado con menú

El juego guarda en:

```
YandereSimulator/YandereSimulator_Data/StreamingAssets/SaveFiles/*.yansave
```

El editor crea una copia de seguridad antes de escribir. **Cierra el juego
antes de editar:** si está abierto, al salir guardará su estado y
sobrescribirá los cambios.

### Abrir el menú

```bash
~/.local/bin/yandere-cheats
```

También puedes usar el acceso directo **Yandere Cheats** del menú de
aplicaciones o del escritorio, o lanzarlo con `--menu`:

```bash
~/.local/bin/yandere-cheats --menu
~/.local/bin/yandere-cheats --menu --file ruta/a/Profile_1_Slot_1.yansave
```

### Teclas del menú

| Tecla | Acción |
|---|---|
| `↑` / `↓` (`k` / `j`) | Mover por la lista |
| `←` / `→` (`h` / `l`) | Cambiar una opción, como día o dificultad |
| `Tab` / `Shift+Tab` | Cambiar de pestaña |
| `Enter` | Editar un valor o ejecutar una acción |
| `Espacio` | Alternar una casilla |
| `A` | Guardar los cambios en el `.yansave` |
| `G` | Guardar y lanzar el juego |
| `U` | Restaurar la última copia de seguridad |
| `R` | Recargar el guardado desde disco |
| `S` | Cambiar de guardado |
| `?` | Ver la ayuda |
| `Q` | Salir |

Los cambios se hacen primero **en memoria**; nada se escribe hasta pulsar
`A` o `G`. La cabecera muestra `* N cambios` y cada fila modificada lleva
un `*`. Al guardar se pide confirmación y se crea
`<archivo>.yansave.bak-AAAAMMDD-HHMMSS`.

### Pestañas y cheats

**Básico**

| Opción | Efecto |
|---|---|
| Aplicar pack completo | Dinero, reputación, estudios, sanidad, atmósfera, seducción, numbness, debug y limpieza |
| Dinero | Editar el dinero (también el del inventario) |
| Reputación | De -100 a 100 |
| Puntos de estudio | Las cinco asignaturas a la vez |
| Sanidad | 0 a 100 |
| Atmósfera escolar | 0.0 a 1.0 |
| Seducción / Numbness | Niveles 0 a 5 |
| Dificultad | Normal, fácil o difícil |
| Menú debug | Activar o desactivar |
| Limpiar crímenes y alertas | Kills, alertas, cadáveres, policía y seguridad alta a cero |
| Día de la semana / Semana | Cambiar la fecha (domingo a viernes) |

**Estudiantes**

| Opción | Efecto |
|---|---|
| Hacer amigos a todos | Marca a los 100 estudiantes como amigos |
| Reputación de todos a 100 | Reputación individual al máximo |
| Desbloquear fotos de todos | Todas las fotos del cuaderno |
| Desbloquear panty shots | Todas las fotos de ropa interior |
| Revivir / limpiar estados | Quita muertes, expulsiones, secuestros, arrestos y estados rotos |

**Desbloqueos**

| Opción | Efecto |
|---|---|
| Desbloquear todo (seguro) | Aplica las seis opciones siguientes |
| Cinta del consejero + perdón | Desbloquea la cinta y limpia el expediente del consejero |
| Acceso a la azotea | Quita la valla de la azotea |
| Compras de Info-chan | Añade lockpick, sedante, narcóticos, veneno y explosivo a los objetos que puedes llevar al instituto |
| Equipo de espionaje | Headset, micrófono direccional y carnet falso |
| Coleccionables del santuario | Todos los coleccionables |
| Llaves y ganzúas | Llaves misteriosas, ganzúas y llaves de armarios |
| Censura | Sangre, ropa interior, animaciones, cadáveres y armas |

**Guardado**

Aplicar cambios, aplicar y lanzar, restaurar la última copia, recargar,
cambiar de guardado, ver copias de seguridad y salir.

### Línea de comandos

El menú es la forma recomendada, pero se conservan los comandos:

```bash
# Ver guardados y valores actuales
~/.local/bin/yandere-cheats --list

# Aplicar el pack completo sin abrir el menú
~/.local/bin/yandere-cheats --pack

# Ver qué cambiaría, sin escribir nada
~/.local/bin/yandere-cheats --pack --dry-run

# Valores concretos (el resto usa los del pack)
~/.local/bin/yandere-cheats --money 50000 --reputation 100 --no-clean --no-debug

# Aplicar y lanzar el juego al terminar
~/.local/bin/yandere-cheats --pack --launch

# Deshacer (restaura la última copia)
~/.local/bin/yandere-cheats --restore
```

Parámetros útiles: `--file`, `--money`, `--reputation`, `--study`,
`--atmosphere`, `--sanity`, `--no-debug`, `--no-clean`, `--dry-run`,
`--force` y `--launch`. La variable `YANDERE_SAVE_DIR` permite apuntar a
otra carpeta de guardados.

Valores que aplica el pack completo:

| Campo | Valor |
|---|---|
| Dinero (`PlayerGlobals` + inventario) | 999999 |
| Reputación | 100 |
| Biología, Química, Idioma, Educación Física, Psicología | 100 |
| Sanidad | 100 |
| Atmósfera escolar | 1.0 |
| Seducción / Numbness | 5 |
| Debug | Activado |
| Crímenes, alertas, visitas de policía | 0 |

---

## 4. Menú de Easter Eggs

Abre con `]` o `?` dentro de la escuela (con el debug activado).
Cada tecla activa un modo:

| Tecla | Modo | Tecla | Modo |
|---|---|---|---|
| `P` | Punished | `F` | Falcon |
| `U` | Bad Time | `O` | Punch |
| `Q` | Huntress | `C` | Cirno |
| `Z` | Slender | `E` | Ebola |
| `S` | Spooky | `T` | Titan |
| `B` | Bancho | `G` | Galo |
| `H` | Hateful | `K` | DK |
| `Y` | Cyborg | `I` | Gravedad cero en cadáveres |
| `V` | Vaporwave | `A` | Hollow |
| `N` | Daily Quests | `2` | Blade Hair |
| `4` | Yanketsu | `7` | Tornado |
| `M` | Medusa | `D` | Enigma |
| `6` | Hunger | `8` | Yandere-kun |
| `W` | Witch | `1` | Gazer |
| `R` | Pose | `L` | 47 |
| `X` | X Mode | `3` | Cabezas de cámara |
| `F1` | Clima/impermeable | `F2` | Horror Prototype |
| `F3` | Life Note | `F4` | Man |
| `F5` | Black Hole | `F6` | Lilium |
| `F7` | Berserker | `F8` | Near |
| `F9` | Ghoul | `F10` | Filtros de cámara |
| `F11` | Garbage | `F12` | Tall |

---

## 5. Lanzar el juego

- **Doble clic en `YandereSimulator.exe`** desde Dolphin: ya está asociado a
  Wine con el prefijo correcto.
- **Menú de aplicaciones**: busca “Yandere Simulator”.
- **Acceso directo**: `~/Escritorio/Yandere Simulator.desktop`.
- **Cheats**: “Yandere Cheats” en el menú de aplicaciones o en
  `~/Escritorio/Yandere Cheats.desktop` (abre el menú en una terminal kitty).
- **Terminal**:

```bash
~/.local/bin/yandere-run ~/Documentos/yandere-rust/YandereSimulator/YandereSimulator.exe
```

Si el juego va lento en la Vega integrada, baja la resolución en Opciones
o ejecuta en ventana a 1280×720 (ya está configurado así).
