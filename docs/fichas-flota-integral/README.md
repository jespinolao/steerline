# Fichas técnicas de flota integral

Fuentes y datos de **14 vehículos de la biblioteca**: de emergencia y servicios urbanos, bicicleta, logística multirremolque, portuarios, de transporte pesado y de movimiento de tierras y minería subterránea.

| Familia | Modelos documentados | Dato crítico para comprobar la maniobra |
|---|---|---|
| [Emergencia, servicios urbanos y ciclos](emergencia-urbano-ciclos.md) | MB Sprinter 419 CDI Ambulancia, Rosenbauer L32A-XS 32 m, MB Econic 2630 Recolector FAUN, MB Arocs 3236 Hormigonera 8×4, Bicicleta | Eje trasero auxiliar direccional en camiones municipales 6×2/4; doble eje direccional en mixer 8×4; radios reducidos en infraestructura cicloviaria. |
| [Doble semirremolque, bus 2 pisos, portuario y cama baja](logistica-portuaria-pesada.md) | AASHTO WB-20D [WB-67D] (4 cuerpos), Marcopolo Paradiso G8 1800 DD 15 m 8×2, Kalmar DRG450-60S5 con contenedor ISO 40' y Kenworth T880 6×4 + Fontaine Magnitude 55H | Cadena cinemática de 4 unidades con dolly convertidor en WB-20D; dirección exclusivamente trasera con barrido frontal de 12,192 m en el reach stacker; trídem trasero a 13,322 m del pivote en cama baja. |
| [Movimiento de tierras, vialidad y minería subterránea](movimiento-tierras-mineria.md) | Caterpillar 950 GC, Caterpillar 745 6×6 ADT, Caterpillar 140, Epiroc Scooptram ST14 LHD y Caterpillar 320 sobre orugas | Articulación central simétrica en cargador, camión articulado y LHD subterráneo; dirección delantera con articulación del bastidor en motoniveladora; giro por deslizamiento diferencial sobre orugas con pluma plegada de 9,530 m en excavadora. |

Cada ficha conserva la trazabilidad exigida por el motor (`tests/library.rs`, `tests/published_radius.rs` y `tests/aashto.rs`): documento oficial o norma, localizador verificable, separación explícita entre cotas impresas y deducciones geométricas, y verificación tanto del borde exterior de neumático como de las esquinas de barrido libre (`CLEARANCE` / `WALL`) cuando la fuente las especifica.
