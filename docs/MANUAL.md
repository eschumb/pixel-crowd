# Manual de Pixel Crowd

## Qué es Pixel Crowd

Pixel Crowd convierte la pantalla de cada teléfono del público en un pixel de una pantalla gigante. Con cientos o miles de teléfonos encendidos en las butacas, en las mesas o en la pista, el venue completo se vuelve una pantalla que muestra olas de color, pulsos al ritmo, textos, logos, votaciones y cuentas regresivas. Se usa en conciertos, bodas, obras de teatro, conferencias y cualquier otro evento en vivo.

### Cómo funciona por dentro

El público no instala nada. La app del operador trae su propio servidor web: cada persona escanea un QR, se abre una página en su navegador y su teléfono se vuelve un pixel.

Cada teléfono conoce su lugar, ya sea por su butaca, su mesa, su zona o porque una cámara lo ubicó, y con esa posición calcula su propio color.

Para que todos cambien juntos, el programa sincroniza el reloj de cada teléfono con el de la computadora. Cada orden lleva la hora exacta en que debe empezar, unos 180 ms en el futuro, así que miles de teléfonos cambian al mismo tiempo aunque la red tenga retraso.

Desde la computadora corres una lista de cues con GO, igual que en una consola de luces o en Control Cues. Los cues también se pueden disparar desde una consola (Art-Net, sACN), desde Control Cues, QLab o TouchOSC (OSC), con un teclado MIDI o con timecode.

> La computadora y los teléfonos deben estar en la misma red wifi. Para más de 200 personas usa un wifi dedicado con varios access points y sin portal de acceso (captive portal).

### Lo que necesitas

| Qué | Para qué |
|---|---|
| <!-- solo:windows -->Computadora con Windows 10 u 11<!-- /solo --><!-- solo:mac -->Mac con macOS 12 o más nuevo (Apple Silicon o Intel)<!-- /solo --> | Correr Pixel Crowd (operador y servidor) |
| Router o access points wifi | Que los teléfonos lleguen a la computadora |
| Cable de red de la computadora al router (recomendado) | Que la computadora no dependa del wifi |
| QR impresos o en pantalla | Que el público entre |
| Opcional: consola de luces, Control Cues, QLab, teclado MIDI, timecode | Disparar los cues desde otro equipo |
| Opcional: cámara (webcam o captura de video) | Ubicar los teléfonos por cámara |
| Opcional: NDI Tools o NDI Runtime | Mandar video a los teléfonos, por ejemplo desde TouchDesigner |

## Instalación y primer arranque

<!-- solo:windows -->
### Instalar

1. Abre `Pixel-Crowd-<versión>-Windows-instalador.exe` (o el `.msi`) y sigue los pasos.
2. Abre Pixel Crowd desde el menú Inicio.
3. La primera vez, Windows pregunta si permites que Pixel Crowd use la red. Marca **Redes privadas** y acepta. Si Windows tiene marcado el wifi del venue como red pública, marca también **Redes públicas**.

> Si no aceptaste el firewall, los teléfonos no se conectan. Para arreglarlo: Panel de control → Firewall de Windows Defender → Permitir una aplicación → marca Pixel Crowd en Privada.
<!-- /solo -->
<!-- solo:mac -->
### Instalar

1. Abre el `.dmg` y arrastra Pixel Crowd a Aplicaciones.
2. La primera vez ábrelo con clic derecho → **Abrir**. La app no está firmada por Apple y macOS pide esto una sola vez.
3. Acepta cuando macOS pida permiso para la red local. Si vas a calibrar por cámara o a recibir timecode, también te pedirá la cámara y el micrófono.

> Si no aceptaste el permiso de red local, los teléfonos no se conectan. Para arreglarlo: Ajustes del Sistema → Privacidad y seguridad → Red local → activa Pixel Crowd. Si tienes el firewall de macOS encendido, permite también las conexiones entrantes de Pixel Crowd.
<!-- /solo -->

### Al abrir

Pixel Crowd carga el último show tal como lo dejaste, aunque no lo hayas guardado, y su servidor empieza a escuchar a los teléfonos. En la barra lateral aparece el chip de la prueba o de la licencia.

## La ventana principal

![La pantalla Show en vivo con un show corriendo y 18 teléfonos conectados.](img/op-show.png)

La ventana tiene una barra lateral a la izquierda y cuatro pantallas:

1. **Show en vivo**: GO, vista previa del público, salud de la red y lista de cues.
2. **Editor de efectos**: biblioteca de efectos y sus parámetros.
3. **Mapa del venue**: butacas, mesas, zonas, cómo se ubica cada teléfono y QR.
4. **Interacción y conexiones**: votación, juego de ruido, modo boda, entradas (Art-Net, sACN, OSC, MIDI, LTC, NDI), fixture virtual y seguridad.

### Barra lateral

![Barra lateral: show, licencia, pantallas y estado del servidor.](img/barra-lateral.png)

Arriba está el nombre del show; se escribe directo en el cuadro. Debajo dice si el show ya tiene archivo y si hay cambios sin guardar. Los botones **Nuevo**, **Abrir** y **Guardar** manejan el archivo `.crowd` (ver *Guardar y abrir shows*).

El chip de licencia dice «Prueba · quedan N días», «Licencia · nombre», «Modo demostración» o «Bloqueado». Al tocarlo ves el código de equipo y el cuadro para pegar la licencia.

Siguen las cuatro pantallas y, abajo, el botón **Manual**, que abre este manual en PDF con el visor de la computadora. El manual que abre siempre corresponde a la versión instalada.

Al final está el estado del servidor, con la dirección que usan los teléfonos y cuántos están conectados.

### Atajos de teclado

| Tecla | Acción |
|---|---|
| Espacio | GO: dispara el siguiente cue |
| Esc | Stop: apaga todo con fundido |
| B | Blackout encendido o apagado |
| T | Tap BPM |
| {{Ctrl}}+S | Guardar |
| Shift+{{Ctrl}}+S | Guardar como |
| {{Ctrl}}+O | Abrir |

Los atajos no funcionan mientras escribes en un cuadro de texto, para no disparar nada por accidente.

## Primer show paso a paso

Con estos pasos tienes un show funcionando en unos 10 minutos.

1. Conecta la computadora al router del venue, de preferencia con cable.
2. En **Mapa del venue** crea tus secciones de butacas (o tus mesas) y pinta las zonas. Ver *Mapa del venue*.
3. Elige cómo se ubica cada teléfono: fila y butaca, mesa, solo zona o cámara.
4. En *QR de acceso*, revisa que la red elegida sea la del wifi del público y prueba el QR con tu propio teléfono.
5. En **Show en vivo** crea los cues y en el **Editor de efectos** elige el efecto de cada uno. Ver *Cómo se arman los cues*.
6. Guarda el show con {{Ctrl}}+S.
7. Al abrir puertas, proyecta o imprime el QR. El público escanea, elige su lugar y toca **Encender mi pixel**.
8. Corre el show con **GO** o la barra espaciadora.

## Show en vivo

Esta pantalla se usa durante el evento.

### Barra de transporte

![GO, Stop, Blackout, siguiente cue, tiempo, Tap BPM y teléfonos conectados.](img/show-transporte.png)

- **GO** (Espacio) dispara el siguiente cue de la lista. Mientras hay un cue corriendo, el botón brilla.
- **Stop** (Esc) apaga todos los teléfonos con fundido y deja la lista donde estaba; el siguiente GO sigue desde ahí.
- **Blackout** (B) apaga todos los teléfonos al instante. El botón se queda rojo hasta que lo vuelves a tocar, y mientras tanto no sale nada al público.
- *Siguiente* muestra el cue que va a salir con el próximo GO, y debajo el que está en curso.
- *Tiempo del show* es el reloj del show. Si activaste la entrada de timecode, cambia a *Timecode LTC* y muestra el LTC que llega.
- **Tap BPM** (T): toca al ritmo de la música 3 o 4 veces y el tempo se ajusta. Lo usan los efectos *Pulso al BPM*. También se puede mandar por OSC (`/crowd/bpm 128`).
- *Teléfonos* dice cuántos teléfonos están conectados en este momento.

### Vista previa del público

![Vista previa con el efecto en curso sobre todo el venue.](img/show-vista.png)

La vista previa pinta el venue como si estuviera lleno: cada punto es un lugar (butaca o mesa) con el color que tendría su teléfono. La etiqueta de arriba dice EN ESPERA, EN VIVO, EN VIVO · DMX (cuando manda una consola), CALIBRANDO o BLACKOUT.

Abajo está la leyenda de zonas con cuántos teléfonos hay conectados en cada una, y cuántos teléfonos no tienen lugar.

Con el botón **Conexiones** cambias a la vista de teléfonos reales:

![Vista Conexiones: cada teléfono conectado en su lugar, de color según su latencia.](img/show-conexiones.png)

Cada punto encendido es un teléfono conectado, de color según su latencia: verde menos de 90 ms, ámbar menos de 200 ms y rojo más. Así encuentras las partes del venue con mala señal de wifi.

### Salud de la red

![Panel de salud de la red.](img/show-salud.png)

- *Latencia media* es el promedio de todos los teléfonos. Debajo de 100 ms es buena.
- *Conectados / lugares* compara cuántos teléfonos hay contra cuántos lugares tiene el venue.
- *Batería media* promedia la batería de los teléfonos que la reportan. Android la comparte; iPhone no.
- *Registrados* cuenta todos los teléfonos que han entrado, estén conectados o no.
- Debajo aparecen las entradas activas (Art-Net, sACN, OSC, MIDI, LTC, NDI), con un punto verde si funcionan o rojo con el error.
- *Seguridad* muestra el estrobo máximo y el brillo máximo vigentes.

### Lista de cues

![Lista de cues con el inspector abajo.](img/show-cues.png)

Cada renglón es un cue con su número, nombre, efecto, fade (fundido de entrada), disparo y si sigue solo.

El cue en curso tiene una barra verde a la izquierda y el siguiente una barra azul. Un clic selecciona el cue para editarlo en el inspector; doble clic lo dispara y la lista sigue desde ahí.

Los botones de arriba son ↑ y ↓ para mover el cue, **Duplicar**, **Borrar**, **Editar efecto** (abre el Editor de efectos con ese cue) y **+ Nuevo cue**.

## Cómo se arman los cues

Un cue es un estado de la pantalla del público: un efecto con sus colores y parámetros, las zonas donde sale, cuánto tarda en entrar y qué lo dispara. El show es una lista de cues que se corre con GO.

### Crear un cue

1. En **Show en vivo**, selecciona el cue después del cual quieres el nuevo.
2. Oprime **+ Nuevo cue**. Se crea debajo con el siguiente número entero y el efecto *Sólido* azul.
3. En el inspector, debajo de la lista, llena:
   - *Número*. Puede llevar decimales (`2.5`) para meter cues entre otros.
   - *Nombre*. Es lo que verás en «Siguiente», por ejemplo «Coro — ola».
   - *Fade (s)*: segundos que tarda en pasar del estado anterior a este. 0 es corte.
   - *Disparo*: qué lo lanza (ver abajo).
   - *Sigue solo tras (s)*: si lo llenas, al pasar esos segundos se dispara solo el siguiente cue. Vacío, el cue espera el GO.
   - *Zonas*: **Todas**, o toca una o varias zonas para que el cue salga solo en ellas. Las demás zonas se quedan con lo que tenían.
4. Oprime **Editar efecto** para elegir el efecto y sus colores.

### Elegir el efecto del cue

1. Con el cue seleccionado, oprime **Editar efecto**. Se abre el Editor de efectos con ese cue elegido arriba («Cue 3 · Coro — ola»).
2. En la biblioteca toca el efecto (Ola, Pulso, Texto…).
3. En *Parámetros* elige colores, velocidad, tamaño y dirección. La vista previa se anima con el resultado.
4. Para verlo en los teléfonos sin correr la lista, oprime **Probar en el público**. Con GO o Stop regresas a la lista.

### Otra forma: armar el efecto primero

1. En el Editor de efectos elige arriba *Efecto suelto (sin cue)*.
2. Arma el efecto y pruébalo con **Probar en el público**.
3. Cuando te guste, oprime **Guardar como cue nuevo**. Se agrega al final de la lista con el nombre del efecto.

### Tipos de disparo

| Disparo | Cómo se lanza | Valor |
|---|---|---|
| Manual / GO | Con GO, barra espaciadora, doble clic, `/crowd/go` o la nota MIDI de GO | Ninguno |
| Timecode | Solo, cuando el timecode LTC pasa por esa hora | `HH:MM:SS:FF`, por ejemplo `00:01:30:00` |
| Nota MIDI | Al recibir esa nota (además de GO) | Número de nota, por ejemplo `60` |
| OSC | Al recibir `/crowd/cue/<número>/go` | El inspector muestra la dirección exacta |

Cualquier cue, tenga el disparo que tenga, también sale con GO cuando le toca, con doble clic y con `/crowd/cue/<número>/go`.

### Cues que siguen solos (secuencias)

Para una secuencia automática, por ejemplo ola azul, a los 8 segundos pulso morado y 4 segundos después blackout, llena *Sigue solo tras* en cada cue menos el último. Un solo GO corre toda la secuencia y Stop la detiene.

### Ordenar, duplicar y borrar

- ↑ y ↓ suben o bajan el cue seleccionado.
- **Duplicar** hace una copia justo debajo con el número `.5` (el cue 3 se copia como 3.5) y «(copia)» en el nombre.
- **Borrar** pide confirmación y quita el cue.

### Cómo se graban los cues

No hay que oprimir nada para grabar un cue: cada cambio de número, nombre, fade, efecto, colores o zonas queda grabado en el cue al momento.

El show completo además se autoguarda todo el tiempo. Si se cierra el programa o se va la luz, al volver a abrirlo aparece igual.

Para tener el show en un archivo, ya sea para respaldarlo, llevarlo a otra computadora o tener varias versiones, usa **Guardar** ({{Ctrl}}+S). Ver *Guardar y abrir shows*.

### Correr el show

- GO dispara el siguiente cue. Al final de la lista, «Siguiente» dice «Fin de la lista».
- Doble clic en un cue salta a él, y el siguiente GO sigue desde ahí.
- Stop apaga con fundido; Blackout apaga al instante.
- Por OSC, `/crowd/reset` regresa la lista al principio.

## Editor de efectos

![El Editor de efectos con el cue 3 elegido.](img/op-efectos.png)

Arriba eliges qué editas: un cue de la lista o un efecto suelto. A la izquierda está la biblioteca, en medio la vista previa animada del venue y a la derecha los parámetros. Debajo de la vista previa se ajusta el fundido de entrada del cue.

### Biblioteca de efectos

![Biblioteca de efectos.](img/efectos-biblioteca.png)

| Efecto | Qué hace | Parámetros |
|---|---|---|
| Sólido | Todos los teléfonos del mismo color | Color A |
| Ola | Ondas de Color A sobre Color B que recorren el venue | Colores, velocidad, tamaño de onda, dirección |
| Pulso al BPM | Destello de Color A en cada golpe, que se apaga hacia Color B | Colores, vibrar en cada golpe |
| Pulso radial | Anillos que salen del centro del venue | Colores, velocidad, tamaño |
| Degradado | Transición de Color A a Color B a lo largo del venue; con velocidad se mueve | Colores, velocidad, dirección |
| Chispas | Teléfonos al azar destellan en Color A sobre Color B | Colores, velocidad, densidad |
| Zonas por color | Cada teléfono toma el color de su zona del mapa | Ninguno; usa los colores de las zonas |
| Barrido | Una banda de Color A cruza el venue | Colores, velocidad, ancho de banda, dirección |
| Arcoíris | Todo el espectro recorre el venue | Velocidad, tamaño, dirección |
| Respiración | Todo el venue sube y baja suave entre B y A | Colores, velocidad |
| Estrobo | Parpadeo entre A y B, nunca más rápido que el máximo de seguridad | Colores, velocidad |
| Velas | Cada teléfono parpadea como una vela, a su propio ritmo | Color A (ámbar si no eliges otro) |
| Texto | Letras gigantes que cruzan el venue, o fijas al centro | Texto, colores, velocidad (0 = fijo) |
| Logo / imagen | Una imagen PNG o JPG pintada sobre el venue | Archivo de imagen |
| Video NDI | Cada teléfono toma el color de su lugar en un video NDI | Fuente en *Entradas y salidas* |

### Parámetros

![Parámetros del efecto Ola.](img/efectos-parametros.png)

Para *Color A* y *Color B*, toca un color de la paleta o el cuadro del final para elegir cualquier otro. En la mayoría de los efectos, A es el color encendido y B el fondo; para un fondo apagado usa negro.

*Velocidad* va de 0 a 4. En *Texto* y *Degradado*, 0 deja la imagen fija.

El tercer deslizador cambia de nombre según el efecto: *Tamaño de onda*, *Densidad* o *Ancho de la banda*. En *Chispas* controla cuántos teléfonos destellan a la vez.

*Dirección* puede ser Izq → Der, Der → Izq, Arriba ↓, Abajo ↑, desde el Centro o Aleatoria. Arriba es el lado del escenario en el mapa.

*Zonas* funciona igual que en el inspector del cue: Todas o solo algunas.

### Texto

![Parámetros del efecto Texto.](img/efectos-texto.png)

El texto admite hasta 60 caracteres. A lo ancho del venue caben unas 7 letras, así que los textos largos conviene pasarlos con velocidad, desfilando de derecha a izquierda. Con velocidad 0 el texto queda fijo y centrado. Cada letra mide 7 renglones de alto, por eso se lee mejor en venues con muchas filas.

### Pulso al BPM y vibración

![Parámetros del Pulso al BPM.](img/efectos-pulso.png)

El pulso sigue el tempo del show (Tap BPM, o `/crowd/bpm` por OSC). Con *Vibrar en cada golpe*, los teléfonos Android vibran en cada golpe. iPhone no permite vibrar desde una página web.

### Logo o imagen

Carga un PNG o JPG. La imagen se reduce a 64 × 32 pixeles y se estira sobre el venue, así que se ven mejor los logos sencillos, de pocos colores y con fondo negro.

### Video NDI

Activa la entrada *Video NDI* en **Interacción y conexiones** y elige la fuente, por ejemplo la salida NDI de TouchDesigner, Resolume u OBS. Con el efecto *Video NDI*, cada teléfono recibe el color del punto del video que corresponde a su lugar, unas 15 veces por segundo.

### Fundido de entrada

Debajo de la vista previa está el deslizador *Fundido de entrada* del cue, de 0 a 10 s. Es el mismo valor que «Fade» en la lista.

## Mapa del venue

![Mapa del venue con tres secciones y tres zonas.](img/op-venue.png)

En esta pantalla dibujas el lugar: dónde están las butacas o las mesas, a qué zona pertenece cada una, cómo se ubica cada teléfono y el QR de entrada. Arriba ves el nombre del venue y el total de butacas y mesas.

El mapa es una vista desde arriba con el escenario en la parte superior. En los efectos, «Arriba ↓» va del escenario hacia el fondo.

### Secciones de butacas

1. Oprime **+ Sección de butacas**.
2. Haz clic en la sección para editarla abajo:

![Sección seleccionada con sus datos.](img/venue-seccion.png)

- *Nombre*: Platea, Balcón, Centro…
- *Filas* (hasta 80) y *Butacas por fila* (hasta 120). Las filas se nombran A, B, C…, y después de Z siguen AA, AB…
- *Primera butaca*: el número de la primera butaca de cada fila, por ejemplo 101 si las butacas van 101, 102…
- *Zona base*: la zona de todas sus butacas, salvo las que pintes a mano.
- *Ancho* y *Alto*: el tamaño de la sección en el mapa.
- **Zona base a todas** borra las zonas pintadas a mano en esa sección.
- **Borrar** quita la sección.

Arrastra la sección en el mapa para acomodarla como está en el venue real. Al hacer clic en una butaca, abajo aparecen su sección, fila, número, zona, posición y si tiene teléfono conectado.

### Mesas (bodas y banquetes)

Oprime **+ Mesa**, arrástrala a su lugar y ponle nombre y zona. Todos los teléfonos de una mesa toman el color de su punto en el mapa.

### Zonas

![Lista de zonas con su color y número de lugares.](img/venue-zonas.png)

Con las zonas mandas cues solo a una parte del público (VIP, lado izquierdo, novios…). También las usan las votaciones, el juego de ruido y el fixture virtual, que tiene 8 canales DMX por zona.

- **+ Nueva zona** crea una zona con su color.
- El color y el nombre se cambian directo en la lista. A la derecha aparece cuántos lugares tiene.
- **✕** borra la zona; sus butacas regresan a la zona base de su sección. Siempre debe quedar al menos una.
- Para asignar butacas, toca una zona de la lista (o el botón **Pintar zona** de arriba) y arrastra sobre las butacas. Con **Seleccionar** vuelves a mover secciones.

### Cómo se ubica cada teléfono

![Los cuatro modos de ubicación.](img/venue-modos.png)

| Modo | Cómo entra el público | Para qué eventos |
|---|---|---|
| Fila y butaca | Escribe sección, fila y butaca, o escanea el QR de su butaca | Teatros y auditorios con butacas numeradas |
| Mesa (bodas) | Escanea el QR de su mesa | Bodas, cenas, banquetes |
| Solo zona | Elige su zona en la pantalla | Pistas y eventos de pie; efectos por bloques |
| Calibración por cámara | Entra sin elegir; la cámara lo ubica | Público sin lugar fijo, cuando importa la posición exacta |

En cualquier modo, quien no sepa su lugar puede tocar «No sé mi lugar: elegir zona».

### QR de acceso

![QR para el público, red y botón para imprimir.](img/venue-qr.png)

El QR y la dirección que aparecen son los que usa el público.

El selector de abajo elige por cuál red se anuncia el servidor. Si la computadora tiene varias redes, por ejemplo el wifi del venue y un cable de producción, elige la que comparte el público.

**QR por lugar (imprimir)** arma una hoja con un QR por butaca (modo fila y butaca), por mesa (modo mesa) o por zona (modos zona y cámara). Con ese QR el teléfono entra con su lugar ya asignado, sin escribir nada. La hoja se guarda como `.html` y se abre en el navegador para imprimirla.

> Pon el QR general en la pantalla del escenario y en la entrada. En teatros, pega el QR de cada butaca en el respaldo de la butaca de enfrente.

### Calibración por cámara

![Ventana de calibración con el rectángulo del público.](img/venue-calibracion.png)

Este modo es para público sin lugar fijo. Cada teléfono parpadea un código de luz único durante unos 5 segundos y la cámara de la computadora encuentra dónde está cada uno.

1. En *Cómo se ubica cada teléfono* elige *Calibración por cámara* y oprime **Calibrar con cámara…**.
2. Elige la cámara arriba a la derecha (webcam, cámara USB o tarjeta de captura) y apúntala al público desde el escenario, de modo que se vea todo el público.
3. Arrastra sobre la imagen un rectángulo que cubra a todo el público.
4. Deja marcado «La cámara está en el escenario mirando al público». Así la izquierda de la cámara se vuelve la derecha del mapa, como lo ve el público.
5. Pide al público que levante el teléfono con la pantalla hacia el escenario y que no se mueva.
6. Oprime **Calibrar**. Los teléfonos destellan, hacen una pausa y parpadean su código. Al terminar aparecen cuántos destellos se vieron y cuántos teléfonos se identificaron, marcados con puntos verdes.
7. Oprime **Asignar lugares**. Cada teléfono identificado queda en su posición del mapa.

> La calibración sale mejor con las luces de sala bajas. Puedes repetirla las veces que quieras; los teléfonos que no se identifiquen conservan su lugar anterior.

## Interacción con el público

![Pantalla Interacción y conexiones.](img/op-conexiones.png)

### Votación en vivo

![Votación abierta con los resultados en vivo.](img/inter-votacion.png)

1. Escribe la pregunta y las opciones, de 2 a 6, cada una con su color. **+ Opción** agrega una y **✕** la quita.
2. En *Cierra sola en (s)* pon los segundos que dura abierta, o 0 para cerrarla tú.
3. **Abrir votación**: los teléfonos muestran la pregunta y un botón por opción. Los resultados se ven en vivo con barras y porcentajes.
4. **Cerrar y mostrar**: termina la votación, cada zona se pinta del color que ganó en ella y los teléfonos dicen qué opción ganó.
5. **Quitar** regresa los teléfonos al show.

Cada teléfono tiene un voto por pregunta y puede cambiarlo mientras la votación siga abierta.

### Juego: ¿qué zona hace más ruido?

![Medidores de ruido por zona.](img/inter-juego.png)

1. Escribe el título que verán los teléfonos.
2. Con **Empezar**, cada teléfono mide el ruido y los medidores muestran el nivel de cada zona.
3. Con **Terminar**, gana la zona con más ruido y queda marcada con «ganó».
4. **Quitar** regresa los teléfonos al show.

> Un teléfono solo deja usar el micrófono desde una página https. Como el servidor local es http, normalmente el público juega tocando la pantalla lo más rápido que pueda («¡Toca para hacer ruido!»), y cada toque cuenta como ruido.

### Modo boda

![Modo boda con cuenta regresiva y mensajes.](img/inter-boda.png)

Escribe el título de la cuenta regresiva y los minutos, y oprime **Iniciar cuenta**: todos los teléfonos muestran la cuenta encima del color del show. **Quitar cuenta** la retira.

Con *Recibir mensajes para los novios*, los invitados pueden escribir un mensaje y su nombre desde el teléfono. Los mensajes aparecen abajo, en *Mensajes*, y **Limpiar** los borra de la lista.

*Velas en todos los teléfonos* convierte todos los teléfonos en velas, por ejemplo para el vals o el primer baile.

## Entradas, salidas y control externo

### Entradas y salidas

![Lista de entradas y salidas.](img/inter-entradas.png)

Cada entrada se prende con su interruptor. El punto de la izquierda se pone verde si funciona o rojo con el error, y la línea de abajo dice cuántos mensajes llegaron y si está recibiendo. **Buscar dispositivos** vuelve a buscar puertos MIDI, entradas de audio y fuentes NDI.

| Entrada | Ajustes |
|---|---|
| Art-Net | Universo y dirección de inicio. El universo 1 es el Art-Net 0, como en MagicQ. |
| sACN (E1.31) | Universo y dirección de inicio. Escucha multicast y unicast. |
| OSC | Puerto; 53000 si no lo cambias. |
| MIDI | Dispositivo, canal (0 = todos), nota de GO (60) y nota de STOP (61). |
| Timecode LTC | Entrada de audio y cuadros por segundo (24, 25 o 30). |
| Video NDI | Fuente NDI. |
| Servidor para los teléfonos | Puerto del servidor; 8080 si no lo cambias. El cambio se aplica al volver a abrir el programa. |

### Fixture virtual (Art-Net / sACN)

![Fixture virtual con su parcheo.](img/inter-fixture.png)

Para la consola, Pixel Crowd es un aparato de luces con 8 canales por zona, seguidos desde la dirección elegida: la zona 1 empieza en la dirección 1, la zona 2 en la 9, y así. Debajo aparece el parcheo exacto de tus zonas. **Exportar GDTF** genera el archivo para importarlo en la consola (Vari-Lite Neo, ChamSys MagicQ, Jands Vista, Control Light…).

| CH | Función | Notas |
|---|---|---|
| 1 | Dimmer | En 0, la zona sigue la lista de cues; arriba de 0 manda la consola |
| 2 | Rojo | |
| 3 | Verde | |
| 4 | Azul | |
| 5 | Efecto | 0 Sólido · 32 Ola · 64 Pulso · 96 Radial · 128 Chispas · 160 Barrido · 192 Degradado · 224 Arcoíris |
| 6 | Velocidad | |
| 7 | Tamaño | |
| 8 | Estrobo | 0 = sin estrobo; nunca pasa del máximo de seguridad |

La consola toma una zona al subir su dimmer, y al bajarlo a 0 esa zona regresa a la lista de cues de Pixel Crowd.

### OSC

El puerto es 53000 si no lo cambias. Sirve con Control Cues, QLab, TouchOSC, TouchDesigner, Companion y cualquier programa que mande OSC.

| Dirección | Acción |
|---|---|
| `/crowd/go` | GO |
| `/crowd/stop` | Stop |
| `/crowd/blackout 1` · `/crowd/blackout 0` | Blackout encendido / apagado |
| `/crowd/cue/<número>/go` | Dispara ese cue (por ejemplo `/crowd/cue/5/go`) |
| `/crowd/cue <número>` | Dispara ese cue |
| `/crowd/tap` | Tap BPM |
| `/crowd/bpm <n>` | Pone el tempo (por ejemplo `/crowd/bpm 128`) |
| `/crowd/reset` | Regresa la lista al principio |
| `/crowd/vote/close` | Cierra la votación |
| `/crowd/game/stop` | Termina el juego de ruido |

Un botón que manda 1 al oprimirse y 0 al soltarse dispara una sola vez.

Desde Control Cues, crea un cue OSC con destino la IP de la computadora de Pixel Crowd, puerto 53000, y el mensaje `/crowd/cue/3/go`.

### MIDI

Elige el dispositivo y el canal. La nota de GO (60, el Do central) y la nota de STOP (61) funcionan siempre, y cada cue con disparo *Nota MIDI* se lanza además con su propia nota.

### Timecode LTC

Conecta la salida de timecode (de la consola de audio, de una pista del multitrack o de Control Cues) a una entrada de audio de la computadora, y elige esa entrada y los cuadros por segundo. El reloj de **Show en vivo** cambia a «Timecode LTC» y los cues con disparo *Timecode* se lanzan al pasar por su hora. Si el timecode salta hacia atrás porque se rebobinó, los cues se vuelven a armar.

### Video NDI

Hace falta tener NDI Tools o el NDI Runtime instalado en la computadora. Elige la fuente y usa el efecto *Video NDI* en un cue para mandar al público contenido generado en TouchDesigner o Resolume.

## Seguridad

![Límites de seguridad.](img/inter-seguridad.png)

*Estrobo máximo* va de 0.5 a 10 Hz y empieza en 3 Hz. Ningún efecto ni canal de estrobo parpadea más rápido que este valor, lo que protege a personas con epilepsia fotosensible. Se recomienda no pasar de 3 Hz.

*Brillo máximo* va de 30 % a 100 % y limita el brillo de todos los colores. Sirve en salas oscuras y ahorra batería.

Los límites se guardan con el show y se aplican siempre, aunque los colores los mande una consola por DMX.

## Lo que ve el público

<div class="telefonos">

![1. Escanea el QR y elige su lugar.](img/tel-unirse.png)

![2. Toca «Encender mi pixel».](img/tel-listo.png)

![3. Su pantalla es un pixel.](img/tel-ola.png)

</div>

1. La persona escanea el QR y se abre la página del show con su nombre. Si el QR ya trae su lugar, pasa directo al paso 3.
2. Elige su lugar según el modo: sección, fila y butaca; su mesa; o su zona. Si no lo sabe, toca *No sé mi lugar: elegir zona*.

![Elegir zona.](img/tel-zona.png)

3. Toca **Encender mi pixel**. El navegador necesita ese toque para permitir pantalla completa y mantener la pantalla encendida.
4. Toda la pantalla toma el color que le toca a su lugar.

Encima del color pueden aparecer la votación, el juego, la cuenta regresiva o el formulario de mensajes:

<div class="telefonos">

![Votación.](img/tel-voto.png)

![Juego de ruido.](img/tel-juego.png)

![Cuenta regresiva y mensaje para los novios.](img/tel-boda.png)

</div>

El botón ⋯, arriba a la derecha, muestra su lugar y permite cambiarlo.

La página pide no bloquear el teléfono y subir el brillo. Para que la pantalla no se apague usa el bloqueo de pantalla del navegador o, si el navegador no lo tiene, un video mínimo en bucle.

Si se cae la red, el teléfono sigue con el último efecto y se reconecta solo cuando la red vuelve. Si la persona recarga la página o la vuelve a abrir, su lugar se conserva.

## Guardar y abrir shows

- **Guardar** ({{Ctrl}}+S) guarda el show como archivo `.crowd`. La primera vez pregunta dónde.
- **Guardar como** (Shift+{{Ctrl}}+S, o Shift + clic en Guardar) guarda una copia con otro nombre.
- **Abrir** ({{Ctrl}}+O) carga un `.crowd`.
- **Nuevo** empieza un show de ejemplo: un auditorio con tres secciones y una lista de cues de muestra.

El archivo `.crowd` lleva el venue, las zonas, los cues con sus efectos e imágenes, los ajustes de entradas y los límites de seguridad, así que basta para llevar el show a otra computadora.

Además, el programa autoguarda el estado todo el tiempo en su carpeta de datos, <!-- solo:windows -->`%APPDATA%\Pixel Crowd\autoguardado.json`<!-- /solo --><!-- solo:mac -->`~/Library/Application Support/Pixel Crowd/autoguardado.json`<!-- /solo -->.

Al abrir el programa vuelve el último show tal como quedó, con los cambios que no se hayan guardado. El archivo se escribe aparte y luego se reemplaza, por eso un corte de luz no lo deja a medias.

## Prueba y licencia

![Ventana de licencia.](img/licencia.png)

Pixel Crowd usa el mismo sistema de licencias que Control Cues y Control Light.

La prueba dura 15 días desde el primer arranque, con todas las funciones. El chip de la barra lateral dice cuántos días quedan.

Al terminar la prueba, el programa queda en modo demostración: acepta hasta 10 teléfonos y no guarda shows.

Si alguien manipula la prueba (los archivos de control o la fecha), el programa se bloquea: no sale nada a los teléfonos y no hay GO hasta pegar una licencia. Atrasar la fecha de la computadora no da más días.

### Activar una licencia

1. Toca el chip de la barra lateral.
2. Oprime **Copiar** junto al código de equipo y mándalo a quien te vende la licencia.
3. Cuando recibas la licencia, que empieza con `PX2.` o `PX3.`, pégala en el cuadro y oprime **Activar**.
4. El chip cambia a «Licencia · tu nombre».

Una licencia de Control Cues o de Control Light no abre Pixel Crowd.

### Pasar la licencia a otra computadora

Si tu licencia lo permite, en la ventana de licencia aparece **Pasar a otro equipo**. Libera la licencia de esta computadora, que vuelve a prueba o a demostración, para activarla en otra.

### Emitir licencias (para el distribuidor)

En la app Licencias elige el programa Pixel Crowd, pega el código de equipo del cliente, escribe su nombre y la vigencia, y emite la licencia. Las licencias de Pixel Crowd empiezan con `PX2.`, o con `PX3.` las de internet.

## Consejos para el evento

### Red wifi

- Un access point aguanta bien entre 100 y 200 teléfonos. Para más, usa varios access points con el mismo nombre de red, en canales distintos.
- Usa 5 GHz cuando se pueda, y una red sin portal de acceso: las redes que piden aceptar términos en una página bloquean la conexión.
- Conecta la computadora al router por cable.
- Durante la prueba de sonido, revisa la vista *Conexiones* de **Show en vivo**: los puntos rojos marcan partes del venue con mala señal.

### Antes de abrir puertas

- Prueba con 3 o 4 teléfonos distintos, Android y iPhone, desde distintas partes del venue.
- Revisa que el QR apunte a la red correcta.
- Corre la lista completa con GO.
- Ajusta los límites de seguridad.
- Guarda el show con {{Ctrl}}+S y deja una copia en una memoria USB.

### Durante el show

- Pide al público que suba el brillo y que no bloquee el teléfono.
- Antes de los momentos importantes, pide que levanten el teléfono con la pantalla hacia el escenario.
- Los efectos con fondo negro (Color B en negro) se ven mucho mejor que los de fondo de color.

## Solución de problemas

| Problema | Qué revisar |
|---|---|
| Los teléfonos no abren la página | Que estén en el mismo wifi que la computadora; <!-- solo:windows -->que el firewall de Windows permita Pixel Crowd en Redes privadas;<!-- /solo --><!-- solo:mac -->que Pixel Crowd tenga permiso de Red local en Ajustes del Sistema;<!-- /solo --> que el QR use la red correcta. |
| La página abre pero no cambia de color | Que hayan tocado «Encender mi pixel»; que no esté activo el Blackout; que el cue no sea solo para otra zona. |
| Algunos teléfonos van atrasados | La latencia en *Salud de la red*; mueve o agrega access points donde haya puntos rojos. |
| La pantalla del teléfono se apaga | Pide subir el tiempo de bloqueo. La página intenta mantenerla encendida, pero algunos ahorradores de batería la apagan. |
| iPhone no se pone en pantalla completa | Safari no lo permite en páginas web; la página funciona igual. Pide subir el brillo al máximo. |
| No vibra | Solo Android vibra desde una página web. |
| El juego no usa el micrófono | El micrófono pide https; el juego se hace tocando la pantalla. |
| No llega Art-Net o sACN | El universo (el 1 de Pixel Crowd es el Art-Net 0), que la consola esté en la misma red y que el punto diga «recibiendo». |
| No llega OSC | La IP de la computadora, el puerto 53000 y el firewall. La línea de OSC muestra el último mensaje recibido. |
| No aparecen fuentes NDI | Instala NDI Tools o NDI Runtime y oprime **Buscar dispositivos**. |
| No guarda el show | En modo demostración no se guarda; activa la licencia. |
| «Esa licencia es de otro programa» | La licencia es de Control Cues o Control Light; pide una de Pixel Crowd. |
| El programa dice «Bloqueado» | Escribe al distribuidor con tu código de equipo. |
