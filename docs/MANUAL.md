# Pixel Crowd — Manual

## Qué es Pixel Crowd

Pixel Crowd convierte la pantalla de cada teléfono del público en un pixel de una pantalla gigante. Con cientos o miles de teléfonos encendidos en las butacas, en las mesas o en la pista, el venue completo se vuelve una pantalla: olas de color, pulsos al ritmo, textos, logos, votaciones y cuentas regresivas. Sirve para conciertos, bodas, obras de teatro, conferencias y cualquier evento en vivo.

### Cómo funciona por dentro

- **El público no instala nada.** La app del operador (Windows o Mac) trae su propio servidor web. Cada persona escanea un QR, se abre una página en su navegador y su teléfono se vuelve un pixel.
- **Cada teléfono sabe dónde está.** Por su butaca, su mesa, su zona o porque una cámara lo ubicó. Con esa posición calcula **su propio color**.
- **Todos cambian al mismo tiempo.** El programa sincroniza el reloj de cada teléfono con el de la computadora. Cada orden lleva la hora exacta en que debe empezar (unos 180 ms en el futuro), así que aunque la red tenga retraso, miles de teléfonos cambian juntos.
- **El operador manda.** Desde la computadora corres una lista de cues con GO, igual que en una consola de luces o en Control Cues. También se puede disparar desde una consola (Art-Net, sACN), desde Control Cues, QLab o TouchOSC (OSC), con un teclado MIDI o con timecode.

> **La red es lo más importante.** La computadora y los teléfonos deben estar en **la misma red wifi**. Para más de 200 personas usa un wifi dedicado con varios access points y sin contraseña de portal (captive portal).

### Lo que necesitas

| Qué | Para qué |
|---|---|
| Computadora con Windows 10/11 o macOS 12 o más nuevo | Correr Pixel Crowd (operador y servidor) |
| Router o access points wifi | Que los teléfonos lleguen a la computadora |
| Cable de red de la computadora al router (recomendado) | Que la computadora no dependa del wifi |
| QR impresos o en pantalla | Que el público entre |
| Opcional: consola de luces, Control Cues, QLab, teclado MIDI, timecode | Disparar los cues desde otro equipo |
| Opcional: cámara (webcam o captura de video) | Ubicar los teléfonos por cámara |
| Opcional: NDI Tools / NDI Runtime | Mandar video (por ejemplo desde TouchDesigner) a los teléfonos |

## Instalación y primer arranque

### Windows

1. Abre `Pixel-Crowd-<versión>-Windows-instalador.exe` (o el `.msi`) y sigue los pasos.
2. Abre **Pixel Crowd** desde el menú Inicio.
3. La primera vez, Windows pregunta si permites que Pixel Crowd use la red. Marca **Redes privadas** y acepta. Si el wifi del venue está marcado como red pública en Windows, marca también **Redes públicas**.

> Si no aceptaste el firewall, los teléfonos no se conectan. Para arreglarlo: Panel de control → Firewall de Windows Defender → Permitir una aplicación → marca Pixel Crowd en Privada.

### macOS

1. Abre el `.dmg` y arrastra **Pixel Crowd** a **Aplicaciones**.
2. La primera vez ábrelo con **clic derecho → Abrir** (la app no está firmada por Apple y macOS lo pide una vez).
3. Acepta cuando macOS pida permiso para **la red local**. Si vas a calibrar por cámara o a recibir timecode, también te pedirá la **cámara** y el **micrófono**.

### Lo que ves al abrir

Al abrir, Pixel Crowd carga el último show tal como lo dejaste (aunque no lo hayas guardado) y su servidor empieza a escuchar a los teléfonos. Arriba de la barra lateral ves el chip de la prueba o de la licencia.

## La ventana principal

![La pantalla Show en vivo con un show corriendo y 18 teléfonos conectados.](img/op-show.png)

La ventana tiene una **barra lateral** a la izquierda y cuatro pantallas:

1. **Show en vivo**: GO, vista previa del público, salud de la red y lista de cues.
2. **Editor de efectos**: biblioteca de efectos y sus parámetros.
3. **Mapa del venue**: butacas, mesas, zonas, cómo se ubica cada teléfono y QR.
4. **Interacción y conexiones**: votación, juego de ruido, modo boda, entradas (Art-Net, sACN, OSC, MIDI, LTC, NDI), fixture virtual y seguridad.

### Barra lateral

![Barra lateral: show, licencia, pantallas y estado del servidor.](img/barra-lateral.png)

- **Nombre del show**: escríbelo directo en el cuadro. Debajo dice si el show ya tiene archivo y si hay cambios sin guardar.
- **Nuevo**, **Abrir**, **Guardar**: manejan el archivo `.crowd` (ver el capítulo *Guardar y abrir shows*).
- **Chip de licencia**: «Prueba · quedan N días», «Licencia · nombre», «Modo demostración» o «Bloqueado». Tócalo para ver el código de equipo o pegar la licencia.
- **Pantallas**: las cuatro secciones del programa.
- **Manual**: abre este manual en PDF con el visor de la computadora. Siempre es el de la versión instalada.
- **Servidor**: abajo, el estado del servidor, la dirección que usan los teléfonos y cuántos están conectados.

### Atajos de teclado

| Tecla | Acción |
|---|---|
| **Espacio** | GO: dispara el siguiente cue |
| **Esc** | Stop: apaga todo con fundido |
| **B** | Blackout encendido / apagado |
| **T** | Tap BPM |
| **Ctrl+S** (⌘S en Mac) | Guardar |
| **Shift+Ctrl+S** | Guardar como |
| **Ctrl+O** (⌘O) | Abrir |

Los atajos no funcionan mientras escribes en un cuadro de texto, para no disparar nada por accidente.

## Primer show paso a paso

Este es el camino corto para tener un show funcionando en 10 minutos.

1. **Conecta la computadora al router** del venue (de preferencia con cable).
2. **Arma el venue.** En **Mapa del venue** crea tus secciones de butacas (o tus mesas) y pinta las zonas. Ver *Mapa del venue*.
3. **Elige cómo se ubica cada teléfono**: fila y butaca, mesa, solo zona o cámara.
4. **Revisa el QR.** En *QR de acceso*, la red elegida debe ser la del wifi del público. Pruébalo con tu propio teléfono.
5. **Arma tus cues.** En **Show en vivo** crea los cues y en el **Editor de efectos** elige el efecto de cada uno. Ver *Cómo se arman los cues*.
6. **Guarda el show** con Ctrl+S.
7. **Abre las puertas.** Proyecta o imprime el QR. El público escanea, elige su lugar y toca **Encender mi pixel**.
8. **Corre el show** con **GO** (barra espaciadora).

## Show en vivo

Es la pantalla para operar durante el evento.

### Barra de transporte

![GO, Stop, Blackout, siguiente cue, tiempo, Tap BPM y teléfonos conectados.](img/show-transporte.png)

- **GO** (Espacio): dispara el siguiente cue de la lista. Mientras hay un cue corriendo, el botón brilla.
- **Stop** (Esc): apaga todos los teléfonos con fundido y deja la lista donde estaba. El siguiente GO sigue desde ahí.
- **Blackout** (B): apaga todos los teléfonos **al instante**. Se queda rojo hasta que lo vuelvas a tocar. Mientras está activo nada sale al público.
- **Siguiente**: el cue que va a salir con el próximo GO. Debajo, el que está en curso.
- **Tiempo del show / Timecode LTC**: el reloj del show. Si activaste la entrada de timecode, muestra el LTC que llega.
- **Tap BPM** (T): toca al ritmo de la música 3 o 4 veces y el tempo se ajusta. Lo usan los efectos *Pulso al BPM*. También se puede mandar por OSC (`/crowd/bpm 128`).
- **Teléfonos**: cuántos teléfonos están conectados en este momento.

### Vista previa del público

![Vista previa con el efecto en curso sobre todo el venue.](img/show-vista.png)

Muestra cómo se ve el venue **como si estuviera lleno**: cada punto es un lugar (butaca o mesa) con el color que tendría su teléfono. La etiqueta de arriba dice **EN ESPERA**, **EN VIVO**, **EN VIVO · DMX** (lo manda una consola), **CALIBRANDO** o **BLACKOUT**.

Abajo está la leyenda de zonas con cuántos teléfonos hay conectados en cada una, y si hay teléfonos **sin lugar**.

Con el botón **Conexiones** cambias a la vista de teléfonos reales:

![Vista Conexiones: cada teléfono conectado en su lugar, de color según su latencia.](img/show-conexiones.png)

Cada punto encendido es un teléfono conectado, de color según su latencia: **verde** menos de 90 ms, **ámbar** menos de 200 ms y **rojo** más. Sirve para ver huecos de wifi en el venue.

### Salud de la red

![Panel de salud de la red.](img/show-salud.png)

- **Latencia media**: el promedio de todos los teléfonos. Debajo de 100 ms es excelente.
- **Conectados / lugares**: cuántos teléfonos hay contra cuántos lugares tiene el venue.
- **Batería media**: el promedio de batería de los teléfonos que la reportan (Android; iPhone no la comparte).
- **Registrados**: cuántos teléfonos han entrado en total (conectados o no).
- **Entradas**: Art-Net, sACN, OSC, MIDI, LTC y NDI que estén activas, con un punto verde si funcionan o rojo con el error.
- **Seguridad**: el estrobo máximo y el brillo máximo vigentes.

### Lista de cues

![Lista de cues con el inspector abajo.](img/show-cues.png)

Cada renglón es un cue con su **número**, **nombre**, **efecto**, **fade** (fundido de entrada), **disparo** y **sigue** (si avanza solo).

- El cue **en curso** tiene una barra verde a la izquierda; el **siguiente**, una barra azul.
- **Clic** en un cue lo selecciona para editarlo en el inspector.
- **Doble clic** lo dispara directamente (y la lista sigue desde ahí).

Los botones de arriba: **↑ / ↓** mueven el cue, **Duplicar**, **Borrar**, **Editar efecto** (lleva al Editor de efectos con ese cue) y **+ Nuevo cue**.

## Cómo se arman los cues

Un **cue** es un estado de la pantalla del público: un efecto con sus colores y parámetros, en qué zonas sale, cuánto tarda en entrar y qué lo dispara. El show es una lista de cues que se corre con GO.

### Crear un cue

1. En **Show en vivo**, selecciona el cue después del cual quieres el nuevo.
2. Oprime **+ Nuevo cue**. Se crea debajo con el siguiente número entero y el efecto *Sólido* azul.
3. En el **inspector** (debajo de la lista) llena:
   - **Número**: puede llevar decimales (`2.5`) para meter cues entre otros.
   - **Nombre**: lo que verás en «Siguiente» (por ejemplo «Coro — ola»).
   - **Fade (s)**: segundos que tarda en pasar del estado anterior a este. 0 = corte.
   - **Disparo**: qué lo lanza (ver abajo).
   - **Sigue solo tras (s)**: si lo llenas, al pasar esos segundos se dispara **solo** el siguiente cue. Déjalo vacío para esperar el GO.
   - **Zonas**: **Todas**, o toca una o varias zonas para que el cue solo salga en ellas. Las demás zonas se quedan con lo que tenían.
4. Oprime **Editar efecto** para elegir el efecto y sus colores.

### Elegir el efecto del cue

1. Con el cue seleccionado, oprime **Editar efecto**. Se abre el **Editor de efectos** con ese cue elegido arriba («Cue 3 · Coro — ola»).
2. En la **Biblioteca** toca el efecto (Ola, Pulso, Texto…).
3. En **Parámetros** elige colores, velocidad, tamaño y dirección. La vista previa se anima con el resultado.
4. Si quieres verlo en los teléfonos sin correr la lista, oprime **Probar en el público**. Para volver a la lista, oprime GO o Stop.

### Otra forma: armar el efecto primero

1. En el **Editor de efectos** elige arriba **Efecto suelto (sin cue)**.
2. Arma el efecto y pruébalo con **Probar en el público**.
3. Cuando te guste, oprime **Guardar como cue nuevo**. Se agrega al final de la lista con el nombre del efecto.

### Tipos de disparo

| Disparo | Cómo se lanza | Valor |
|---|---|---|
| **Manual / GO** | Con GO, barra espaciadora, doble clic, `/crowd/go` o la nota MIDI de GO | — |
| **Timecode** | Solo, cuando el timecode LTC pasa por esa hora | `HH:MM:SS:FF`, por ejemplo `00:01:30:00` |
| **Nota MIDI** | Al recibir esa nota (además de GO) | Número de nota, por ejemplo `60` |
| **OSC** | Al recibir `/crowd/cue/<número>/go` | Se muestra la dirección exacta |

Todos los cues, sin importar su disparo, también se lanzan con GO cuando les toca, con doble clic y con `/crowd/cue/<número>/go`.

### Cues que siguen solos (secuencias)

Para una secuencia automática (por ejemplo: ola azul, 8 segundos después pulso morado, 4 segundos después blackout), llena **Sigue solo tras** en cada cue excepto el último. Con un solo GO corre toda la secuencia. Stop la detiene.

### Ordenar, duplicar y borrar

- **↑ / ↓**: sube o baja el cue seleccionado.
- **Duplicar**: hace una copia justo debajo con el número `.5` (el cue 3 se copia como 3.5) y «(copia)» en el nombre.
- **Borrar**: pide confirmación y lo quita.

### Cómo se graban los cues

- **No hay botón de «grabar cue»**: cada cambio (número, nombre, fade, efecto, colores, zonas) se graba en el cue **al momento**.
- El show completo se **autoguarda** continuamente. Si se cierra el programa o se va la luz, al volver a abrirlo aparece igual.
- Para tener el show en un archivo (respaldarlo, llevarlo a otra computadora o tener varias versiones), usa **Guardar** (Ctrl+S). Ver *Guardar y abrir shows*.

### Correr el show

- **GO** dispara el siguiente cue. Al final de la lista, «Siguiente» dice «Fin de la lista».
- **Doble clic** en un cue salta a él; el siguiente GO sigue desde ahí.
- **Stop** apaga con fundido; **Blackout** apaga al instante.
- Por OSC, `/crowd/reset` regresa la lista al principio.

## Editor de efectos

![El Editor de efectos con el cue 3 elegido.](img/op-efectos.png)

Arriba eliges **qué editas**: un cue de la lista o un **efecto suelto**. A la izquierda está la **biblioteca**, en medio la **vista previa** animada del venue y a la derecha los **parámetros**. Debajo de la vista previa ajustas el **fundido de entrada** del cue.

### Biblioteca de efectos

![Biblioteca de efectos.](img/efectos-biblioteca.png)

| Efecto | Qué hace | Parámetros |
|---|---|---|
| **Sólido** | Todos los teléfonos del mismo color | Color A |
| **Ola** | Ondas de Color A sobre Color B que recorren el venue | Colores, velocidad, tamaño de onda, dirección |
| **Pulso al BPM** | Destello de Color A en cada golpe que se apaga hacia Color B | Colores, vibrar en cada golpe |
| **Pulso radial** | Anillos que salen del centro del venue | Colores, velocidad, tamaño |
| **Degradado** | Transición de Color A a Color B a lo largo del venue; con velocidad se mueve | Colores, velocidad, dirección |
| **Chispas** | Teléfonos al azar destellan en Color A sobre Color B | Colores, velocidad, densidad |
| **Zonas por color** | Cada teléfono toma el color de su zona del mapa | — (usa los colores de las zonas) |
| **Barrido** | Una banda de Color A cruza el venue | Colores, velocidad, ancho de banda, dirección |
| **Arcoíris** | Todo el espectro recorriendo el venue | Velocidad, tamaño, dirección |
| **Respiración** | Todo el venue sube y baja suave entre B y A | Colores, velocidad |
| **Estrobo** | Parpadeo entre A y B; nunca pasa del máximo de seguridad | Colores, velocidad |
| **Velas** | Cada teléfono parpadea como una vela, cada uno a su ritmo | Color A (ámbar por omisión) |
| **Texto** | Letras gigantes que cruzan el venue (o fijas al centro) | Texto, colores, velocidad (0 = fijo) |
| **Logo / imagen** | Una imagen (PNG o JPG) pintada sobre el venue | Archivo de imagen |
| **Video NDI** | Cada teléfono toma el color de su lugar en un video NDI | Fuente en *Entradas y salidas* |

### Parámetros

![Parámetros del efecto Ola.](img/efectos-parametros.png)

- **Color A / Color B**: toca un color de la paleta o el cuadro del final para elegir cualquiera. En la mayoría de los efectos, A es el color «encendido» y B el fondo. Para fondo apagado usa negro.
- **Velocidad**: de 0 a 4. En *Texto* y *Degradado*, 0 deja la imagen fija.
- **Tamaño de onda / Densidad / Ancho de la banda**: cambia de nombre según el efecto. En *Chispas* es cuántos teléfonos destellan a la vez.
- **Dirección**: Izq → Der, Der → Izq, Arriba ↓, Abajo ↑, desde el Centro o Aleatoria. «Arriba» es el lado del escenario en el mapa.
- **Zonas**: igual que en el inspector del cue: Todas o solo algunas.

### Texto

![Parámetros del efecto Texto.](img/efectos-texto.png)

Escribe hasta 60 caracteres. Se ven unas 7 letras a lo ancho del venue, así que los textos largos conviene pasarlos con velocidad (desfilan de derecha a izquierda). Con velocidad 0 el texto queda fijo y centrado. Funciona mejor con venues de muchas filas: cada letra mide 7 renglones de alto.

### Pulso al BPM y vibración

![Parámetros del Pulso al BPM.](img/efectos-pulso.png)

El pulso va al tempo del show (Tap BPM, `/crowd/bpm` por OSC). Con **Vibrar en cada golpe**, los teléfonos Android vibran en cada golpe (iPhone no permite vibrar desde una página web).

### Logo o imagen

Carga un PNG o JPG. Se reduce a 64 × 32 pixeles y se estira sobre el venue, así que funcionan mejor logos sencillos, de pocos colores y con fondo negro.

### Video NDI

Activa la entrada **Video NDI** en *Interacción y conexiones* y elige la fuente (por ejemplo la salida NDI de TouchDesigner, Resolume o OBS). Con el efecto *Video NDI*, cada teléfono recibe el color del punto del video que corresponde a su lugar, unas 15 veces por segundo.

### Fundido de entrada

Debajo de la vista previa está el deslizador **Fundido de entrada** del cue (0 a 10 s). Es el mismo valor que «Fade» en la lista.

## Mapa del venue

![Mapa del venue con tres secciones y tres zonas.](img/op-venue.png)

Aquí dibujas el lugar: dónde están las butacas o las mesas, qué zona es cada una, cómo se ubica cada teléfono y el QR de entrada. Arriba ves el nombre del venue y el total de butacas y mesas.

El mapa es una vista desde arriba con el **escenario arriba**. «Arriba ↓» en los efectos va del escenario hacia el fondo.

### Secciones de butacas

1. Oprime **+ Sección de butacas**.
2. Haz clic en la sección para editarla abajo:

![Sección seleccionada con sus datos.](img/venue-seccion.png)

- **Nombre** (Platea, Balcón, Centro…).
- **Filas** (hasta 80) y **Butacas por fila** (hasta 120). Las filas se nombran A, B, C… (después de Z sigue AA, AB…).
- **Primera butaca**: el número de la primera butaca de cada fila (por ejemplo 101 si las butacas van 101, 102…).
- **Zona base**: la zona de todas sus butacas, salvo las que pintes a mano.
- **Ancho** y **Alto**: el tamaño de la sección en el mapa.
- **Zona base a todas**: borra las zonas pintadas a mano de esa sección.
- **Borrar**: quita la sección.

**Arrastra** la sección en el mapa para acomodarla como está en el venue real. Al hacer clic en una butaca, abajo ves su sección, fila, número, zona, posición y si tiene teléfono conectado.

### Mesas (bodas y banquetes)

Oprime **+ Mesa**, arrástrala a su lugar y ponle nombre y zona. Cada mesa es un grupo: todos los teléfonos de esa mesa toman el color de su punto en el mapa.

### Zonas

![Lista de zonas con su color y número de lugares.](img/venue-zonas.png)

Las zonas sirven para mandar cues solo a una parte del público (VIP, lado izquierdo, novios…), para las votaciones por zona, para el juego de ruido y para el fixture virtual (8 canales DMX por zona).

- **+ Nueva zona**: crea una zona con su color.
- Cambia el **color** y el **nombre** directo en la lista. A la derecha, cuántos lugares tiene.
- **✕** la borra (sus butacas regresan a la zona base de su sección). Siempre debe quedar al menos una.
- **Pintar zona**: toca una zona de la lista (o el botón *Pintar zona* de arriba) y **arrastra sobre las butacas** para asignarlas. Vuelve a **Seleccionar** para mover secciones.

### Cómo se ubica cada teléfono

![Los cuatro modos de ubicación.](img/venue-modos.png)

| Modo | Cómo entra el público | Ideal para |
|---|---|---|
| **Fila y butaca** | Escribe sección, fila y butaca, o escanea el QR de su butaca | Teatros y auditorios con butacas numeradas |
| **Mesa (bodas)** | Escanea el QR de su mesa | Bodas, cenas, banquetes |
| **Solo zona** | Elige su zona en la pantalla | Pistas y eventos de pie; efectos por bloques |
| **Calibración por cámara** | Entra sin elegir; la cámara lo ubica | Público sin lugar fijo, cuando importa la posición exacta |

En cualquier modo, si alguien no sabe su lugar puede tocar **«No sé mi lugar: elegir zona»**.

### QR de acceso

![QR para el público, red y botón para imprimir.](img/venue-qr.png)

- El **QR** y la **dirección** que se ven son los que usa el público.
- El selector de abajo elige **por cuál red** se anuncia (por ejemplo la del wifi del venue y no la de un cable de producción). Si la computadora tiene varias redes, elige la que comparte el público.
- **QR por lugar (imprimir)**: arma una hoja para imprimir con un QR por butaca (modo fila y butaca), por mesa (modo mesa) o por zona (modo zona y cámara). Al escanear ese QR el teléfono entra **ya con su lugar**, sin escribir nada. Se guarda como `.html` y se abre en el navegador para imprimir.

> Consejo: pon el QR general en la pantalla del escenario y en la entrada; para teatros pega el QR de cada butaca en el respaldo de la butaca de enfrente.

### Calibración por cámara

![Ventana de calibración con el rectángulo del público.](img/venue-calibracion.png)

Sirve cuando el público no tiene lugar fijo. Cada teléfono parpadea un código de luz único durante unos 5 segundos y la cámara de la computadora encuentra dónde está cada uno.

1. En *Cómo se ubica cada teléfono* elige **Calibración por cámara** y oprime **Calibrar con cámara…**.
2. Elige la cámara arriba a la derecha (webcam, cámara USB o tarjeta de captura) y apúntala al público **desde el escenario**, que se vea todo el público.
3. **Arrastra un rectángulo** sobre la imagen que cubra a todo el público.
4. Deja marcado **«La cámara está en el escenario mirando al público»** (así la izquierda de la cámara se vuelve la derecha del mapa, como lo ve el público).
5. Pide al público que **levante el teléfono con la pantalla hacia el escenario** y que no se mueva.
6. Oprime **Calibrar**. Los teléfonos destellan, hacen una pausa y parpadean su código. Al terminar verás cuántos destellos se vieron y cuántos teléfonos se identificaron (puntos verdes).
7. Oprime **Asignar lugares**. Cada teléfono identificado queda en su posición del mapa.

> Funciona mejor con las luces de sala bajas. Puedes repetir la calibración las veces que quieras; los que no se identificaron conservan su lugar anterior.

## Interacción con el público

![Pantalla Interacción y conexiones.](img/op-conexiones.png)

### Votación en vivo

![Votación abierta con los resultados en vivo.](img/inter-votacion.png)

1. Escribe la **pregunta** y las **opciones** (de 2 a 6), cada una con su color. **+ Opción** agrega; **✕** quita.
2. **Cierra sola en (s)**: segundos que dura abierta. 0 = la cierras tú.
3. **Abrir votación**: los teléfonos muestran la pregunta y los botones de opción. Los resultados se ven en vivo con barras y porcentajes.
4. **Cerrar y mostrar**: termina la votación y **cada zona se pinta del color que ganó en ella**. Los teléfonos dicen qué opción ganó.
5. **Quitar**: regresa los teléfonos al show.

Cada teléfono vota una vez por pregunta (puede cambiar su voto mientras siga abierta).

### Juego: ¿qué zona hace más ruido?

![Medidores de ruido por zona.](img/inter-juego.png)

1. Escribe el **título** que verán los teléfonos.
2. **Empezar**: cada teléfono mide el ruido. Los medidores muestran el nivel de cada zona.
3. **Terminar**: gana la zona con más ruido y se marca «ganó».
4. **Quitar**: regresa los teléfonos al show.

> El micrófono de un teléfono solo se puede usar desde una página **https**. Como el servidor local es http, normalmente el público juega **tocando la pantalla lo más rápido que pueda** («¡Toca para hacer ruido!»): cada toque cuenta como ruido.

### Modo boda

![Modo boda con cuenta regresiva y mensajes.](img/inter-boda.png)

- **Título de la cuenta regresiva** y **Minutos**, luego **Iniciar cuenta**: todos los teléfonos muestran la cuenta regresiva encima del color del show. **Quitar cuenta** la retira.
- **Recibir mensajes para los novios**: los invitados pueden escribir un mensaje (y su nombre) desde el teléfono. Aparecen abajo en **Mensajes**. **Limpiar** los borra de la lista.
- **Velas en todos los teléfonos**: todos los teléfonos se vuelven velas (ideal para el vals o el primer baile).

## Entradas, salidas y control externo

### Entradas y salidas

![Lista de entradas y salidas.](img/inter-entradas.png)

Cada entrada se prende con su interruptor. El punto de la izquierda está **verde** si funciona, **rojo** con el error, y la línea de abajo dice cuántos mensajes llegaron y si está **recibiendo**. **Buscar dispositivos** vuelve a buscar puertos MIDI, entradas de audio y fuentes NDI.

| Entrada | Ajustes |
|---|---|
| **Art-Net** | Universo y dirección de inicio. El universo 1 es el Art-Net 0 (como en MagicQ). |
| **sACN (E1.31)** | Universo y dirección de inicio. Escucha multicast y unicast. |
| **OSC** | Puerto (53000 por omisión). |
| **MIDI** | Dispositivo, canal (0 = todos), nota de GO (60) y nota de STOP (61). |
| **Timecode LTC** | Entrada de audio y cuadros por segundo (24, 25 o 30). |
| **Video NDI** | Fuente NDI. |
| **Servidor para los teléfonos** | Puerto del servidor (8080 por omisión). Cambia al volver a abrir el programa. |

### Fixture virtual (Art-Net / sACN)

![Fixture virtual con su parcheo.](img/inter-fixture.png)

Pixel Crowd se comporta como un aparato de luces con **8 canales por zona**, seguidos desde la dirección elegida (zona 1 en la dirección 1, zona 2 en la 9, etc.). Debajo ves el parcheo exacto de tus zonas. Con **Exportar GDTF** obtienes el archivo para importarlo en la consola (Vari-Lite Neo, ChamSys MagicQ, Jands Vista, Control Light…).

| CH | Función | Notas |
|---|---|---|
| 1 | Dimmer | 0 = la zona sigue la lista de cues; arriba de 0 manda la consola |
| 2 | Rojo | |
| 3 | Verde | |
| 4 | Azul | |
| 5 | Efecto | 0 Sólido · 32 Ola · 64 Pulso · 96 Radial · 128 Chispas · 160 Barrido · 192 Degradado · 224 Arcoíris |
| 6 | Velocidad | |
| 7 | Tamaño | |
| 8 | Estrobo | 0 = sin estrobo; nunca pasa del máximo de seguridad |

Así la consola puede tomar el control de una zona subiendo su dimmer, y al bajarlo a 0 esa zona regresa a la lista de cues de Pixel Crowd.

### OSC

Puerto 53000 por omisión. Funciona con Control Cues, QLab, TouchOSC, TouchDesigner, Companion y cualquier programa que mande OSC.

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

Un botón que manda 1 al oprimirse y 0 al soltarse dispara **una sola vez**.

**Desde Control Cues**: crea un cue OSC con destino la IP de la computadora de Pixel Crowd, puerto 53000, y el mensaje `/crowd/cue/3/go`.

### MIDI

Elige el dispositivo y el canal. La **nota de GO** (60, Do central) y la **nota de STOP** (61) funcionan siempre; además cada cue con disparo *Nota MIDI* se lanza con su propia nota.

### Timecode LTC

Conecta la salida de timecode (de la consola de audio, de una pista del multitrack o de Control Cues) a una entrada de audio de la computadora. Elige la entrada y los cuadros por segundo. El reloj de *Show en vivo* cambia a «Timecode LTC» y los cues con disparo *Timecode* se lanzan al pasar por su hora. Si el timecode salta hacia atrás (rebobinar), los cues se rearman.

### Video NDI

Necesita **NDI Tools** o el **NDI Runtime** instalado en la computadora. Elige la fuente y usa el efecto *Video NDI* en un cue. Ideal para mandar contenido generado en TouchDesigner o Resolume al público.

## Seguridad

![Límites de seguridad.](img/inter-seguridad.png)

- **Estrobo máximo** (0.5 a 10 Hz, 3 Hz por omisión): ningún efecto ni canal de estrobo parpadea más rápido. Protege a personas con epilepsia fotosensible. Se recomienda no pasar de 3 Hz.
- **Brillo máximo** (30 % a 100 %): limita el brillo de todos los colores. Ayuda en salas oscuras y ahorra batería.

Los límites se guardan con el show y se aplican siempre, aunque los colores los mande una consola por DMX.

## Lo que ve el público

<div class="telefonos">

![1. Escanea el QR y elige su lugar.](img/tel-unirse.png)

![2. Toca «Encender mi pixel».](img/tel-listo.png)

![3. Su pantalla es un pixel.](img/tel-ola.png)

</div>

1. **Escanea el QR.** Se abre la página del show con su nombre. Si el QR ya trae su lugar, pasa directo al paso 3.
2. **Elige su lugar** según el modo: sección, fila y butaca; su mesa; o su zona. Si no lo sabe, toca *No sé mi lugar: elegir zona*.

![Elegir zona.](img/tel-zona.png)

3. **Toca «Encender mi pixel».** Ese toque es necesario para que el navegador permita pantalla completa y mantener la pantalla encendida.
4. **Su pantalla se vuelve un pixel**: toda la pantalla toma el color que le toca.

Encima del color pueden aparecer la votación, el juego, la cuenta regresiva o el formulario de mensajes:

<div class="telefonos">

![Votación.](img/tel-voto.png)

![Juego de ruido.](img/tel-juego.png)

![Cuenta regresiva y mensaje para los novios.](img/tel-boda.png)

</div>

- El botón **⋯** (arriba a la derecha) muestra su lugar y permite **cambiar de lugar**.
- La página pide no bloquear el teléfono y subir el brillo. Para que la pantalla no se apague usa el bloqueo de pantalla del navegador o, si no existe, un video mínimo en bucle.
- Si se cae la red, el teléfono **sigue con el último efecto** y se reconecta solo cuando vuelve.
- Si recarga la página o la vuelve a abrir, recuerda su lugar.

## Guardar y abrir shows

- **Guardar** (Ctrl+S): guarda el show como archivo `.crowd`. La primera vez pregunta dónde.
- **Guardar como** (Shift+Ctrl+S, o Shift + clic en Guardar): guarda una copia con otro nombre.
- **Abrir** (Ctrl+O): carga un `.crowd`.
- **Nuevo**: empieza un show de ejemplo (un auditorio con tres secciones y una lista de cues de muestra).

El archivo `.crowd` guarda **todo**: venue, zonas, cues, efectos, imágenes, ajustes de entradas y límites de seguridad. Sirve para llevar el show a otra computadora.

**Autoguardado**: además, el programa guarda el estado continuamente en la carpeta de datos:

- Windows: `%APPDATA%\Pixel Crowd\autoguardado.json`
- macOS: `~/Library/Application Support/Pixel Crowd/autoguardado.json`

Al abrir el programa vuelve el último show tal como quedó, con cambios aunque no se hayan guardado. El guardado se hace de forma segura: un corte de luz no deja el archivo a medias.

## Prueba y licencia

![Ventana de licencia.](img/licencia.png)

Pixel Crowd usa el mismo sistema de licencias que Control Cues y Control Light.

- **Prueba de 15 días** desde el primer arranque, con todas las funciones. El chip de la barra lateral dice cuántos días quedan.
- **Al terminar la prueba** queda en **modo demostración**: hasta **10 teléfonos** y **sin guardar** shows.
- **Si alguien manipula la prueba** (archivos de control o fecha), el programa se bloquea: no sale nada a los teléfonos y no hay GO hasta pegar una licencia. Atrasar la fecha de la computadora no da más días.

### Activar una licencia

1. Toca el chip de la barra lateral.
2. Oprime **Copiar** junto al **código de equipo** y mándalo a quien te vende la licencia.
3. Cuando recibas la licencia (empieza con `PX2.` o `PX3.`), pégala en el cuadro y oprime **Activar**.
4. El chip cambia a «Licencia · tu nombre».

Una licencia de Control Cues o de Control Light **no** abre Pixel Crowd.

### Pasar la licencia a otra computadora

Si tu licencia lo permite, en la ventana de licencia aparece **Pasar a otro equipo**: libera la licencia de esta computadora (que vuelve a prueba o a demostración) para activarla en otra.

### Emitir licencias (para el distribuidor)

En la app **Licencias** elige el programa **Pixel Crowd**, pega el código de equipo del cliente, escribe su nombre y la vigencia, y emite la licencia. Las licencias de Pixel Crowd empiezan con `PX2.` (o `PX3.` las de internet).

## Consejos para el evento

### Red wifi

- Un access point aguanta bien entre 100 y 200 teléfonos. Para más, usa varios access points con el mismo nombre de red, en canales distintos.
- Usa **5 GHz** cuando se pueda y una red **sin portal de acceso** (las que piden aceptar términos en una página bloquean la conexión).
- Conecta la computadora al router **por cable**.
- Revisa la vista **Conexiones** de *Show en vivo* durante la prueba de sonido: los puntos rojos marcan zonas con mala señal.

### Antes de abrir puertas

- Haz una prueba con 3 o 4 teléfonos distintos (Android y iPhone) desde distintas partes del venue.
- Revisa que el QR apunte a la red correcta.
- Corre la lista completa con GO.
- Ajusta los límites de seguridad.
- Guarda el show (Ctrl+S) y deja una copia en una memoria USB.

### Durante el show

- Pide al público que suba el brillo y que no bloquee el teléfono.
- Antes de los momentos importantes, haz que levanten el teléfono con la pantalla hacia el escenario.
- Un efecto de fondo oscuro (negro como Color B) se ve mucho mejor que fondos de color.

## Solución de problemas

| Problema | Qué revisar |
|---|---|
| Los teléfonos no abren la página | Que estén en el mismo wifi que la computadora; que el firewall permita Pixel Crowd (Windows: Redes privadas); que el QR use la red correcta. |
| Abre la página pero no cambia de color | Que hayan tocado «Encender mi pixel»; que no esté en Blackout; que el cue no sea solo para otra zona. |
| Unos teléfonos van atrasados | Revisa la latencia en *Salud de la red*; mueve o agrega access points donde haya puntos rojos. |
| La pantalla del teléfono se apaga | Pídeles subir el tiempo de bloqueo; la página intenta mantenerla encendida pero algunos ahorradores de batería la apagan. |
| iPhone no se pone en pantalla completa | Safari no lo permite en páginas web; la página igual funciona. Pídeles girar el brillo al máximo. |
| No vibra | Solo Android vibra desde una página web. |
| El juego no usa el micrófono | El micrófono pide https; se juega tocando la pantalla. |
| Art-Net / sACN no llega | Universo correcto (el 1 de Pixel Crowd es el Art-Net 0), misma red que la consola, punto verde «recibiendo». |
| OSC no llega | IP de la computadora y puerto 53000; firewall; la línea de OSC muestra el último mensaje recibido. |
| No aparecen fuentes NDI | Instala NDI Tools o NDI Runtime y oprime *Buscar dispositivos*. |
| No guarda el show | En modo demostración no se guarda: activa la licencia. |
| «Esa licencia es de otro programa» | La licencia es de Control Cues o Control Light; pide una de Pixel Crowd. |
| El programa dice «Bloqueado» | Escribe al distribuidor con tu código de equipo. |
