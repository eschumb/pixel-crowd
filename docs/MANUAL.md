# Pixel Crowd — Manual

Pixel Crowd convierte la pantalla de cada teléfono del público en un pixel de una pantalla gigante. Sirve para conciertos, bodas, obras de teatro y conferencias.

## Cómo funciona

- La app del operador (Windows o Mac) trae su propio servidor. Los teléfonos entran desde el navegador con un QR; **no instalan nada**.
- Cada teléfono sabe dónde está (butaca, mesa, zona o ubicado por cámara) y calcula su propio color con la hora del show. Por eso miles de teléfonos cambian juntos aunque la red tenga retraso: las órdenes llevan la hora exacta en que deben empezar.
- Computadora y teléfonos deben estar en **la misma red wifi**. En eventos grandes conviene usar un wifi dedicado con varios access points.

## Primeros pasos

1. Abre Pixel Crowd. La primera vez, Windows pregunta si permite el acceso a la red: elige **Redes privadas** (y públicas si el wifi del venue está marcado como público).
2. En **Mapa del venue**, arma tus secciones de butacas o tus mesas y pinta las zonas.
3. En **QR de acceso**, revisa que la red sea la del wifi del público. Imprime el QR general o un QR por butaca/mesa con **QR por lugar (imprimir)**.
4. El público escanea el QR, elige su lugar (si el QR no lo trae) y toca **Encender mi pixel**.
5. En **Show en vivo**, oprime **GO** (o la barra espaciadora) para correr la lista de cues.

## Pantallas

### Show en vivo
- **GO** (Espacio) dispara el siguiente cue, **Stop** (Esc) apaga todo con fundido y **Blackout** (B) apaga al instante hasta que lo vuelvas a tocar.
- **Tap BPM** (T) marca el tempo para los efectos de pulso.
- **Vista previa del público**: cómo se ve el venue lleno. **Conexiones** muestra cada teléfono conectado de color según su latencia (verde < 90 ms, ámbar < 200 ms, rojo).
- **Lista de cues**: clic para elegir, **doble clic para dispararlo**. Abajo editas número, nombre, fundido, disparo (manual, timecode, nota MIDI u OSC), «sigue solo» (auto-continuar) y a qué zonas aplica.

### Editor de efectos
Elige el cue arriba (o «Efecto suelto»), el efecto de la biblioteca y sus parámetros. Los cambios se guardan en el cue al momento.
- **Probar en el público** manda el efecto a los teléfonos sin tocar la lista.
- Efectos: Sólido, Ola, Pulso al BPM (con vibración opcional), Pulso radial, Degradado, Chispas, Zonas por color, Barrido, Arcoíris, Respiración, Estrobo, Velas, Texto, Logo/imagen y Video NDI.

### Mapa del venue
- **+ Sección de butacas**: filas, butacas por fila y número de la primera butaca. Arrástrala en el mapa para moverla.
- **Pintar zona**: elige una zona y arrastra sobre las butacas.
- **Cómo se ubica cada teléfono**: fila y butaca, mesa, solo zona o calibración por cámara.
- **Calibrar con cámara**: apunta una cámara (webcam o captura) al público, marca el rectángulo, pide que levanten los teléfonos y oprime **Calibrar**. Cada teléfono parpadea su código unos 5 segundos; luego **Asignar lugares**.

### Interacción y conexiones
- **Votación en vivo**: el público vota desde el teléfono. Al cerrar, cada zona se pinta del color que ganó en ella.
- **Juego de ruido**: gana la zona con más ruido. Por http el público toca la pantalla rápido (el micrófono del teléfono solo funciona por https).
- **Modo boda**: cuenta regresiva en todos los teléfonos, mensajes para los novios y velas.
- **Entradas y salidas**: Art-Net, sACN, OSC, MIDI, timecode LTC y video NDI, cada uno con su estado.
- **Seguridad**: estrobo máximo (por personas fotosensibles) y brillo máximo.

## Control desde otros equipos

**Fixture virtual (Art-Net / sACN)**: 8 canales por zona, seguidos desde la dirección elegida. Con **Exportar GDTF** lo importas en la consola (Neo, MagicQ, Vista, Control Light).

| CH | Función | Notas |
|---|---|---|
| 1 | Dimmer | 0 = la zona sigue la lista de cues |
| 2-4 | Rojo, Verde, Azul | |
| 5 | Efecto | 0 Sólido · 32 Ola · 64 Pulso · 96 Radial · 128 Chispas · 160 Barrido · 192 Degradado · 224 Arcoíris |
| 6 | Velocidad | |
| 7 | Tamaño | |
| 8 | Estrobo | 0 = sin estrobo; nunca pasa del máximo de seguridad |

En Art-Net, el universo 1 es el Art-Net 0 (como en MagicQ).

**OSC** (puerto 53000 por omisión; Control Cues, QLab, TouchOSC, TouchDesigner):

| Dirección | Acción |
|---|---|
| `/crowd/go` | GO |
| `/crowd/stop` | Stop |
| `/crowd/blackout 1` / `0` | Blackout encendido / apagado |
| `/crowd/cue/<número>/go` | Dispara ese cue |
| `/crowd/cue <número>` | Dispara ese cue |
| `/crowd/tap` · `/crowd/bpm <n>` | Tempo |
| `/crowd/reset` | Vuelve al principio de la lista |
| `/crowd/vote/close` · `/crowd/game/stop` | Cierra la votación / termina el juego |

Un botón que manda 1 al oprimirse y 0 al soltarse dispara una sola vez.

**MIDI**: nota de GO (60 por omisión), nota de STOP (61) y cada cue puede tener su propia nota.

**Timecode LTC**: elige la entrada de audio y los cuadros por segundo. Los cues con disparo «Timecode» se disparan al pasar por esa hora.

**Video NDI**: requiere NDI Tools o el NDI Runtime instalado. Elige la fuente (por ejemplo, TouchDesigner) y usa el efecto **Video NDI**: cada teléfono recibe el color de su lugar en la imagen.

## Prueba y licencia

Pixel Crowd usa el mismo sistema de licencias que Control Cues y Control Light:

- **Prueba de 15 días** desde el primer arranque. En la barra lateral se ven los días que quedan; tócalo para ver el código de equipo o pegar la licencia.
- **Al terminar la prueba** queda en **modo demostración**: hasta 10 teléfonos y sin guardar shows.
- **Si alguien manipula la prueba**, el programa se bloquea y no sale nada a los teléfonos hasta pegar una licencia.
- **Para pedir una licencia**, el cliente manda su **código de equipo** y tú la emites en la app de licencias, eligiendo **Pixel Crowd**. Empieza con `PX2.` (o `PX3.` las de internet). Una licencia de Control Cues o de Control Light no abre Pixel Crowd.

## Archivos

- **Guardar** (Ctrl+S) guarda el show como `.crowd`. **Shift + Guardar** es «Guardar como».
- Al abrir el programa vuelve el último show tal como quedó, aunque no lo hayas guardado.

## Límites que hay que saber

- **iPhone**: no permite pantalla completa en la web ni vibración. La página igual funciona; recomiéndales subir el brillo.
- **Micrófono del teléfono** (juego de ruido) y el bloqueo de pantalla nativo necesitan https. Sin https se usa el toque en pantalla y un video mínimo para que la pantalla no se apague.
- Si se cae la red, cada teléfono sigue con el efecto que tenía hasta que vuelva la conexión (se reconecta solo).
