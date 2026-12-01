# Transporte de palas de aerogeneradores

En una curva, las ruedas pueden permanecer sobre el pavimento mientras la punta de la pala sobrevuela la cuneta. Para simular esa maniobra en Steerline hay que calcular las envolventes de ruedas, carrocería y carga a lo largo de la misma trayectoria. El estudio de Ballinlee las dibuja por separado y documenta cuándo interviene el operador en la dirección trasera. Ballinlee Wind Farm, solicitud de permiso ante An Bord Pleanála (caso 323780), volumen III, apéndice 2C «TDR Report», pág. 12, figuras 2-7 y 2-8.

## Configuraciones con giros publicados

Las cifras de esta tabla se leen en los planos y anexos de cada estudio de ruta. El largo corresponde al elemento indicado en cada fila. Todos los valores de giro en metros son **radios**.

| Conjunto y carga | Dimensiones publicadas | Giro que permite contrastar | Fuente |
| --- | --- | --- | --- |
| Volvo FH16 8×4 + Broshuis con ejes traseros de dirección independiente. Carga de 62 m | El estudio acota el conjunto con esa carga en 63,070 × 3,000 × 3,335 m, con una trocha de 2,440 m | Radio mínimo de 10,944 m en la rueda exterior y de 11,419 m en la carrocería exterior. Dirección virtual máxima de 40° y 6 s entre topes. El plano acota una salida lateral máxima del conjunto de 23,693 m | Glen Innes Wind Farm, modificación MP07_0036 MOD 2 (agosto de 2019), pág. 23, figura 5.1, y apéndice D, págs. 82 y 83 del documento |
| Scania R-500 de cuatro ejes + semirremolque de cuatro ejes con pala horizontal de 68 m | Remolque de 56,5 m. El estudio indica 60,260 m para tractor y remolque sin incluir la pala. El estudio indica 2,500 m de ancho y 6,159 m de altura | El estudio da para el tractor un radio entre bordillos de 7,850 m y 6 s entre topes. Limitó a 30° el mando manual del grupo trasero en los estrechamientos y dibujó aparte el barrido de la pala | Ballinlee Wind Farm, solicitud de permiso ante An Bord Pleanála (caso 323780), volumen III, apéndice 2C «TDR Report», pág. 12, figuras 2-7 y 2-8 |
| Transportador de diseño para pala de 82 m | Conjunto cargado de 95,300 × 4,500 × 5,442 m. Trocha máxima de 3,000 m | Radio entre muros de 27,349 m y 6 s entre topes. El plano superpone las posiciones del conjunto durante la maniobra en el cruce de Goolma Road y Twelve Mile Road | Burrendong Wind Farm, plano EMM-C05 (23-10-2025), en la revisión RVA0001/2026 |

## Equipos y carga

| Equipo | Datos confirmados por el fabricante o titular | Fuente |
| --- | --- | --- |
| Nooteboom Super Wing Carrier | Plataforma extensible de 18,65 a 64,30 m. Tres líneas de ejes pendulares con dirección hidráulica de hasta 60°. El equipo puede acortarse temporalmente con la pala montada | Nooteboom, características del Super Wing Carrier |
| Broshuis Quatro Blade Trailer, cuatro ejes | Plataforma a 1,250 m, extensión de 49,100 m y largo extendido de 69,200 m. Neumáticos 245/70 R17.5 y ejes pendulares con dirección hidráulica. El sistema de apoyo deslizante permite reducir la batalla con carga | Broshuis, ficha del Quatro Blade Trailer de cuatro ejes |
| SCHEUERLE BladeLifter | Adaptador de 5,300 × 2,990 × 2,900 m con giro de la carga y elevación de hasta 60°. Se monta sobre módulos autopropulsados o remolcados. La ficha del portador debe identificar la plataforma concreta | TII SCHEUERLE, datos del BladeLifter |

## Datos para habilitar una simulación

### Dirección del bogie en Steerline

Una ficha propia puede declarar dirección manual en la unidad arrastrada que incorpore ese equipo. Este ejemplo TOML representa un límite de 30°; utilice el valor documentado para el bogie y la configuración de su vehículo. Coloque la tabla dentro del bloque de la unidad remolcada correspondiente.

```toml
[units.rear_steering]
kind = "manual"
max_angle = 0.5235987755982988
```

La biblioteca muestra la consigna en grados y la ficha técnica guarda los ángulos en radianes. El ángulo se mide respecto del cuerpo del remolque y se mantiene durante la trayectoria, tanto al avanzar como al retroceder. El modelo calcula la posición del eje equivalente y el barrido de la carrocería. Para simular una pala hacen falta además su contorno, sus apoyos y su orientación respecto de la plataforma.

### Datos para el estudio de ruta

1. **Tractor y semirremolque.** ¿Qué modelo, extensión de plataforma y posición de quinta rueda se usaron? Solicitar plano acotado con perno rey, posición de cada eje, trochas, neumáticos, voladizos y topes de articulación.
2. **Dirección del grupo trasero.** ¿Cómo gira cada eje en seguimiento automático y qué orden puede aplicar el operador? Solicitar relación entre articulación y dirección por eje, límites, tiempo entre topes y condiciones de marcha de la maniobra de referencia.
3. **Pala y apoyos.** ¿Dónde quedan la raíz, la cuerda máxima, el apoyo posterior y la punta respecto del perno rey? Solicitar contorno en planta, perfil, posición de ambos apoyos y, para un elevador, ubicación del pivote y rangos de elevación y orientación.
4. **Validación.** ¿Qué puntos se midieron en la prueba de giro y con qué extensión, carga y órdenes de dirección? Comparar la simulación con un plano acotado o una trayectoria medida que identifique por separado las ruedas, la carrocería y el vuelo de la pala. El operador Rex J Andrews proporciona un ejemplo de plano con vistas del conjunto y círculos de giro: Uungula Wind Farm, proyecto SSD-6687 (mayo de 2020), opción de 82 m, plano X82M-01.
