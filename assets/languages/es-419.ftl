### MP4 Split N Join en español de Latinoamérica. Cada mensaje tiene el mismo nombre que en en.ftl;
### lo que falte o tenga un error se muestra en inglés.

language-name = Español (Latinoamérica)

## Listas

list-and = { $rest } y { $last }
list-comma = { ", " }
format-comma = { ", " }
full-stop = { $text }. { $next }
next-sentence = { $text } { $next }

## Teclas

key-space = Espacio
key-left-right = Izquierda, Derecha
key-shift-left = Mayús+Izquierda
key-shift-right = Mayús+Derecha
key-shift-left-right = Mayús+Izquierda, Mayús+Derecha
key-up-down = Arriba, Abajo
key-alt-left-right = Alt+Izquierda, Alt+Derecha
key-delete = Supr
key-del = Supr
key-ctrl-tab = Ctrl+Tab, Ctrl+Mayús+Tab
key-ctrl-w = Ctrl+W
key-esc = Esc
key-ctrl-o = Ctrl+O
key-alt-x = Alt+X
key-wheel = Rueda del mouse

## La barra de herramientas

toolbar-more = Más: tema, idioma, ajustes, sesiones, actualizaciones, teclas, acerca de
toolbar-more-tip = Tema, idioma, sesiones, actualizaciones, teclas, acerca de
toolbar-open = Abrir…
toolbar-open-name = Abrir una grabación (Ctrl+O)
    .touch = Abrir una grabación
toolbar-open-tip = Ctrl+O, o suelta archivos en la ventana
export-cancel = Cancelar
export-cancel-name = Cancelar la exportación (Esc)
    .touch = Cancelar la exportación
export-parts = { $count ->
    [0] Exportar
    [one] Exportar { $count } parte
   *[other] Exportar { $count } partes
}
export-split-tip = Escribir las partes incluidas en { $folder }
export-tip-open = Primero abre una grabación
export-tip-busy = Exportando
export-tip-keep = Divide la grabación e incluye al menos una parte
export-tip-add = Primero agrega partes a la unión
export-tip-mismatch = Una parte no coincide con las demás; quítala primero
export-join = Exportar video unido
export-join-tip = Escribir el video unido en { $file }
progress-part = Escribiendo la parte { $index } de { $count }
progress-join = Escribiendo el video unido
progress-elapsed = { $percent } % · { $time } transcurrido
progress-name = { $label }, { $percent } por ciento

## Las pestañas

tab-close-name = Cerrar V{ $number } (Ctrl+W)
    .touch = Cerrar V{ $number }
tab-close-tip = Cerrar (Ctrl+W)
tab-error = No se puede mostrar la imagen: { $error }
tabs-scroll = Desplazar las pestañas
decoding-gpu = decodificación en la tarjeta gráfica
decoding-cpu = decodificación por software
video-short = { $height }p · { $rate } fps · { $length }
video-facts = { $width } × { $height } · { $rate } fps · { $length } · { $size }

## El menú Más (⋯)

menu-theme = Tema
menu-follow-windows = Igual que Windows
menu-follow-system = Igual que el sistema
theme-light = Claro
theme-dark = Oscuro
menu-language = Idioma
menu-language-open = Idioma…
menu-language-windows = Idioma de Windows
menu-language-system = Idioma del sistema
menu-remember = Recordar ajustes
menu-remember-tip = Guarda el tema, el idioma, las carpetas, las grabaciones recientes, la posición de la ventana y la sesión (los videos abiertos con sus puntos de división, y la unión) en mp4splitnjoin.json junto al programa. Al desactivarlo se borra ese archivo.
menu-remember-failed = No se pueden recordar los ajustes
menu-export-session = Exportar sesión…
menu-import-session = Importar sesión…
menu-updates = Buscar actualizaciones
menu-keys = Teclas
menu-about = Acerca de

## Diálogos

dialog-ok = Aceptar
dialog-yes = Sí
dialog-no = No
keys-title = Teclas
keys-play = Reproducir o pausar (o haz clic en la imagen)
    .touch = Reproducir o pausar
keys-frame = Un fotograma atrás o adelante (un fotograma clave al cortar en fotogramas clave)
keys-second = Un segundo atrás o adelante
keys-wheel = Sobre la imagen o los botones de abajo: el cabezal atrás o adelante, un décimo del largo de la franja por cada paso de la rueda
keys-jump = Punto de división anterior o siguiente, o unión en el modo Unir (el inicio o el final cuando no hay)
keys-split = Dividir en el fotograma mostrado
keys-keep = Incluir u omitir la parte donde está el cabezal
keys-mode = Modo Unir, o volver al modo Dividir
keys-move = Modo Unir: mover la parte donde está el cabezal un lugar antes o después
keys-remove = Modo Unir: quitar de la unión la parte donde está el cabezal
keys-videos = Video siguiente o anterior
keys-close = Cerrar el video mostrado
keys-cancel = Cancelar una exportación, o devolver una parte que se está arrastrando
keys-open = Abrir grabaciones (o suéltalas en la ventana)
keys-quit = Salir
about-summary = Divide grabaciones MP4 en partes y une partes de ellas, sin recodificar.
about-story = Este proyecto se inspira en MP4Splitter, de MP4Tools, creado por Alex Thuering. Usé mucho su aplicación a lo largo de los años para recortar grabaciones MP4 de OBS y XSplit y hacer clips rápidos y fáciles de compartir de sesiones de videojuegos con mis grupos de juego. Lo especial de MP4split en ese momento era que no transcodificaba nada, así que nunca se perdía calidad en los clips que exportaba. Pero Split y Join eran aplicaciones separadas cuando, en mi opinión, debían ser una sola; costaba elegir el fotograma exacto, la barra respondía con un retraso horrible al recorrer el video y la interfaz necesitaba una renovación a fondo. Ahí es donde entra este proyecto, MP4 Split N Join. Un diseño de interfaz basado en investigaciones, una respuesta mucho más rápida, dividir y unir varios videos en una sola aplicación y lo que más me gusta: sin transcodificación.
about-source = Código fuente:
about-support = Apoya este proyecto:
about-built = Lectura y escritura de MP4, decodificación y tiempos: FilmCraft y craft-libs.
about-fonts = Texto: Atkinson Hyperlegible Next, con Noto Sans Arabic, Noto Sans Devanagari y Noto Sans SC; tiempos: Cascadia Mono.
about-decoding = Decodificación de video: { $how }.
decoding-hardware = por hardware ({ $name }), por software cuando no es posible
decoding-software = por software ({ $reason })
about-licence = Licencia: GNU Affero General Public License, solo la versión 3.
about-warranty = Se ofrece sin ninguna garantía. Puedes compartirlo y modificarlo según esta licencia, cuyo texto completo está en Licencias y avisos.
about-notices = Licencias y avisos…
licences-title = Licencias y avisos
licences-intro = MP4 Split N Join tiene la licencia GNU Affero General Public License, solo la versión 3, cuyo texto aparece primero abajo. Está hecho con el software y las fuentes que se indican después, cada uno con su propia licencia.
agents-failed = Los agentes no pueden conectarse a esta ventana

## Abrir, cerrar y exportar

open-title = Abrir una grabación
open-filter = Grabaciones MP4
open-all = Todos los archivos
open-failed = No se puede abrir la grabación
title-joined = Video unido - { $product }
close-title = ¿Cerrar el video?
close-text = { $count ->
    [one] V{ $number } tiene { $count } parte en la unión. ¿Cerrarlo y quitarla de la unión?
   *[other] V{ $number } tiene { $count } partes en la unión. ¿Cerrarlo y quitarlas de la unión?
}
replace-title = ¿Reemplazar archivos?
replace-where = { $count ->
    [one] Este archivo ya está en { $folder }:
   *[other] Estos archivos ya están en { $folder }:
}
replace-ask = { $count ->
    [one] ¿Reemplazarlo?
   *[other] ¿Reemplazarlos?
}
export-done = { $count ->
    [one] Se escribió { $count } archivo en { $folder } en { $seconds } s. No se recodificó nada.
   *[other] Se escribieron { $count } archivos en { $folder } en { $seconds } s. No se recodificó nada.
}
export-cancelled = Exportación cancelada. Se borró el archivo sin terminar.
export-failed = La exportación falló: { $error }

## Sesiones

session-export-title = Exportar la sesión
session-import-title = Importar una sesión
session-filter = Archivos de sesión
session-file = Sesión de { $name }
session-replace = Al importar esta sesión se cierran los videos abiertos y se reemplaza la unión. ¿Importarla?
session-export-failed = No se puede exportar la sesión
session-import-failed = No se puede importar la sesión
session-incomplete = Parte de la sesión quedó fuera
session-not-found = { $name }: no está donde lo indica la sesión ni junto al archivo de sesión.
session-changed = { $name }: cambió desde que se guardó la sesión, o ya no se abre.
session-join-left-out = { $count ->
    [one] { $count } parte de la unión quedó fuera con su video.
   *[other] { $count } partes de la unión quedaron fuera con sus videos.
}
session-not-session = Este archivo no es una sesión de MP4 Split N Join.
session-newer = Una versión más reciente de MP4 Split N Join guardó esta sesión. Actualiza el programa para abrirla.
session-unreadable = No se puede leer este archivo de sesión: { $reason }

## Buscar actualizaciones

updates-title = Buscar actualizaciones
updates-checking = Preguntando a GitHub por la versión más reciente…
updates-latest = { $version } es la versión más reciente.
updates-newer = Ya salió la versión { $version }; esta es la { $current }. Descárgala desde su página:
updates-open = MP4 Split N Join { $version }
updates-none = GitHub todavía no tiene ninguna versión publicada.
updates-failed = No se pudo preguntar a GitHub: { $reason }. Todas las versiones están en la página de versiones:
updates-releases = Versiones

## Tamaños y antigüedad

size-gb = { $size } GB
size-mb = { $size } MB
size-kb = { $size } KB
ago-now = ahora mismo
ago-minutes = hace { $count } min
ago-hours = hace { $count } h
ago-yesterday = ayer
ago-days = hace { $count } días

## La ventana vacía, la imagen y la columna derecha

drop-title = Suelta grabaciones aquí
drop-formats = MP4, MOV o M4V. Las partes se copian, nunca se recodifican.
drop-open = Abrir una grabación…
picture-name = Imagen del video. Haz clic para reproducir o pausar.
    .touch = Imagen del video. Reproducir o pausar.
picture-join-name = Imagen del video unido. Haz clic para reproducir o pausar.
    .touch = Imagen del video unido. Reproducir o pausar.
picture-tag = { $time } en { $name }
join-add-hint = Agrega partes desde Unir partes, a la derecha
status-folder = Mostrar en la carpeta
status-play-join = Reproducir el archivo
status-play-split = Reproducir el primer archivo
save-to = Guardar en
save-change = Cambiar…
save-change-tip = Elige la carpeta donde se escriben los archivos
save-change-name = Cambiar la carpeta de Guardar en
recent-title = Grabaciones recientes
recent-empty = Aquí aparecen las grabaciones que abras.
recent-open = Abrir { $name }
recent-missing = No está donde estaba
recent-opened = { $length } · { $size } · se abrió { $ago }
column-width-name = Ancho de la columna derecha
column-width-value = { $percent } por ciento

## Reproducir y mover el cabezal

play-pause = Pausar (Espacio)
    .touch = Pausar
play-play = Reproducir (Espacio)
    .touch = Reproducir
second-back = −1 s
second-back-name = Un segundo atrás (Mayús+Izquierda)
    .touch = Un segundo atrás
second-forward = +1 s
second-forward-name = Un segundo adelante (Mayús+Derecha)
    .touch = Un segundo adelante
step-back = Fotograma anterior (Izquierda)
    .touch = Fotograma anterior
step-forward = Fotograma siguiente (Derecha)
    .touch = Fotograma siguiente
step-back-keyframe = Fotograma clave anterior (Izquierda)
    .touch = Fotograma clave anterior
step-forward-keyframe = Fotograma clave siguiente (Derecha)
    .touch = Fotograma clave siguiente
step-back-seams = Fotograma anterior, a través de las uniones (Izquierda)
    .touch = Fotograma anterior, a través de las uniones
jump-split-back = Punto de división anterior (Arriba)
    .touch = Punto de división anterior
jump-split-back-tip = Punto de división anterior, o el inicio (Arriba)
jump-split-next = Punto de división siguiente (Abajo)
    .touch = Punto de división siguiente
jump-split-next-tip = Punto de división siguiente, o el final (Abajo)
jump-seam-back = Unión anterior (Arriba)
    .touch = Unión anterior
jump-seam-back-tip = Unión anterior, o el inicio (Arriba)
jump-seam-next = Unión siguiente (Abajo)
    .touch = Unión siguiente
jump-seam-next-tip = Unión siguiente, o el final (Abajo)
time-tip = Escribe un tiempo y presiona Enter
time-name = Posición
time-join-tip = Escribe un tiempo del video unido y presiona Enter
time-join-name = Posición en el video unido
time-of = de { $total }
time-frame = fotograma { $frame }

## La franja de detalle bajo una línea de tiempo

span-whole-recording = Toda la grabación
span-whole-join = Todo el video unido
span-seconds = { $count ->
    [1] Un segundo alrededor del cabezal
    [2] Dos segundos alrededor del cabezal
    [5] Cinco segundos alrededor del cabezal
    [10] Diez segundos alrededor del cabezal
    [20] Veinte segundos alrededor del cabezal
    [30] Treinta segundos alrededor del cabezal
   *[other] { $count } segundos alrededor del cabezal
}
span-minutes = { $count ->
    [1] Un minuto alrededor del cabezal
    [2] Dos minutos alrededor del cabezal
    [5] Cinco minutos alrededor del cabezal
    [10] Diez minutos alrededor del cabezal
    [20] Veinte minutos alrededor del cabezal
    [30] Treinta minutos alrededor del cabezal
   *[other] { $count } minutos alrededor del cabezal
}
span-hours = { $count ->
    [1] Una hora alrededor del cabezal
    [2] Dos horas alrededor del cabezal
    [5] Cinco horas alrededor del cabezal
    [10] Diez horas alrededor del cabezal
   *[other] { $count } horas alrededor del cabezal
}
legend-playhead = cabezal
legend-keyframe = fotograma clave
legend-split = división
legend-seam = unión
detail-name = { $span }: haz clic o arrastra para mover el cabezal; la rueda del mouse muestra más o menos
    .touch = { $span }
detail-join = { $span } en el video unido
mark-split = División { $time }
mark-seam = Unión { $time }

## El modo Dividir

cut-at = Cortar en
cut-exact = Exacto
cut-keyframe = Clave
split-here = Dividir aquí
split-here-name = Dividir aquí (S)
    .touch = Dividir aquí
split-here-tip = Dividir en el fotograma mostrado (S)
split-title = Dividir partes
split-count = { $points ->
    [one] { $parts } partes · { $points } punto de división
   *[other] { $parts } partes · { $points } puntos de división
}
split-none = Todavía no hay puntos de división
split-keeping = { $kept ->
    [one] Se incluye { $kept } · { $length } · unos { $size }
   *[other] Se incluyen { $kept } · { $length } · unos { $size }
}
split-help = Ve a un fotograma y presiona Dividir aquí (S). Cada división agrega una parte; elige Incluir u Omitir para cada una.
    .touch = Ve a un fotograma y presiona Dividir aquí. Cada división agrega una parte; elige Incluir u Omitir para cada una.
split-chooser-name = Dividir partes de V{ $number }; elige otro video
chooser-none = sin puntos de división
chooser-parts = { $kept ->
    [one] { $parts } partes, se incluye { $kept }
   *[other] { $parts } partes, se incluyen { $kept }
}
part-skipped = Omitida
part-written = Escrita
part-writing = Escribiendo { $percent } %
part-waiting = En espera
part-tag = Parte { $n }
part-name = Parte { $n }, { $span }: ir al comienzo de la parte
time-span = { $from } a { $to }
part-keep-name = Incluir la parte { $n } (K para la parte donde está el cabezal)
    .touch = Incluir la parte { $n }
part-kept-name = Parte { $n }, incluida
part-skipped-name = Parte { $n }, omitida
keep = Incluir
skip = Omitir
parts-remove-after = Quitar la división después de esta parte
parts-remove-before = Quitar la división antes de esta parte
parts-remove-all = Quitar todos los puntos de división
exists-lead = { $count ->
    [one] Ya existe { $count } archivo:
   *[other] Ya existen { $count } archivos:
}
exists-more = { $first }, { $second } y { $more } más
exists-ask = { $count ->
    [one] Al exportar, se pedirá confirmación antes de reemplazarlo.
   *[other] Al exportar, se pedirá confirmación antes de reemplazarlos.
}
timeline-whole = Toda la grabación, V{ $number }
timeline-drag = arrastra para mover el cabezal
timeline-parts-drag = { $parts } partes · arrastra para mover el cabezal
timeline-view = { $span }: lo que muestra la franja de abajo
timeline-frames = { $length } · { $frames } fotogramas
timeline-here = { $time } · fotograma { $frame }
timeline-value = { $time }, fotograma { $frame }
name-value = { $what }: { $value }
timeline-position = Posición en la grabación

## El modo Unir

join-title = Unir partes
join-count = { $parts ->
    [one] { $parts } parte
   *[other] { $parts } partes
} de { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}
join-bar-empty = Vacío: ábrelo y agrega partes de videos abiertos
join-bar-name = Unir partes: abrir el modo Unir (J)
    .touch = Unir partes: abrir el modo Unir
split-bar-name = Dividir partes: volver al modo Dividir con V{ $number } (J)
    .touch = Dividir partes: volver al modo Dividir con V{ $number }
join-nothing = Todavía no se agregó nada
join-summary = { $length } · unos { $size }
join-in-order = En la unión, en orden
join-empty-help = Nada todavía. Cada botón bajo Agregar partes agrega esa parte al final de la unión.
join-add-parts = Agregar partes
join-retimed = { $rate } fps: velocidad × { $speed }, sin sonido
join-mismatch-note = { $why } Unirla requeriría recodificar, así que Exportar espera hasta que se quite.
join-one = Una parte por ahora: { $format }. Las partes que agregues deben coincidir con ella para unirse sin recodificar.
join-match = { $count ->
    [2] Las dos partes coinciden: { $format }. Se unen sin recodificar.
   *[other] Las { $count } partes coinciden: { $format }. Se unen sin recodificar.
}
join-rate-title = Velocidad de fotogramas del video unido
rate-lowest = La más baja, { $rate }
rate-highest = La más alta, { $rate }
rate-custom = Personalizada…
rate-custom-name = Velocidad de fotogramas personalizada, fotogramas por segundo
unit-fps = fps
join-retime-lead = { $count ->
    [2] Las dos partes se unen sin recodificar: { $format }.
   *[other] Las { $count } partes se unen sin recodificar: { $format }.
}
join-retime-group = { $count ->
    [one] { $list } se grabó a { $rate } fps: a { $target } se conservan todos los fotogramas y se reproduce a velocidad × { $speed }, sin su sonido.
   *[other] { $list } se grabaron a { $rate } fps: a { $target } se conservan todos los fotogramas y se reproducen a velocidad × { $speed }, sin su sonido.
}
tape-word = AVISO
tape-hide = Ocultar este aviso
tape-rates = { $which ->
    [lowest] Los videos tienen distintas velocidades de fotogramas; se usará la más baja: { $rate } fps
    [highest] Los videos tienen distintas velocidades de fotogramas; se usará la más alta: { $rate } fps
   *[custom] Los videos tienen distintas velocidades de fotogramas; se usará la personalizada: { $rate } fps
}
tape-rates-action = Elegir la velocidad de fotogramas
tape-mismatch = { $count ->
    [one] { $list } no coincide con las otras partes: quítala para exportar
   *[other] { $list } no coinciden con las otras partes: quítalas para exportar
}
tape-show = Mostrar { $name } en Unir partes
join-row-name = { $label }, { $length }: ir a ella en el video unido
join-row-facts = { $width } × { $height } · { $rate } fps
join-row-remove-name = Quitar { $label } de la unión
join-row-remove-tip = Quitar de la unión (Supr para la parte donde está el cabezal)
join-menu-remove = Quitar de la unión
join-menu-remove-before = Quitar las partes anteriores a esta
join-menu-remove-after = Quitar las partes posteriores a esta
join-menu-remove-all = Quitar todas las partes de la unión
add-name = Agregar { $label }, { $length }
add-name-skipped = Agregar { $label }, { $length }, omitida en Dividir partes
add-name-used = Agregar { $label }, { $length }, ya está en la unión
add-skipped-tip = { $label } está omitida en Dividir partes: elige Incluir allí para agregarla
join-earlier-name = Mover { $label } antes (Alt+Izquierda)
    .touch = Mover { $label } antes
join-later-name = Mover { $label } después (Alt+Derecha)
    .touch = Mover { $label } después
join-earlier-tip = Un lugar antes (Alt+Izquierda)
join-later-tip = Un lugar después (Alt+Derecha)
join-selected = Seleccionada
join-remove = Quitar
join-remove-name = Quitar { $label } de la unión (Supr)
    .touch = Quitar { $label } de la unión
join-remove-tip = Quitar de la unión la parte donde está el cabezal (Supr)
join-what-empty = Video unido · todavía no se agregó nada
join-what = { $count ->
    [one] Video unido · { $count } parte · { $length }
   *[other] Video unido · { $count } partes · { $length }
}
join-held = Al arrastrar: rueda para desplazar, Esc para devolver la parte
    .touch = Al arrastrar
zoom-in-tip = Acercar (rueda del mouse hacia adelante)
    .touch = Acercar
zoom-fit = Ajustar
zoom-fit-tip = Mostrar toda la unión
zoom-out-tip = Alejar (rueda del mouse hacia ti)
    .touch = Alejar
zoom-hint = Rueda: zoom. Arrastra para mover la parte
    .touch = Arrastra para mover la parte
join-timeline-name = Línea de tiempo de la unión: haz clic para mover el cabezal, arrastra una parte para moverla
    .touch = Línea de tiempo de la unión
join-timeline = Línea de tiempo de la unión
join-scroll = Desplazar la línea de tiempo de la unión
join-view = El tramo visible de la línea de tiempo de la unión
block-at = { $time } en V{ $video }
block-to = hasta { $time } en V{ $video }
block-from = desde { $time } en V{ $video }

## Qué es una grabación, y por qué una parte no se une a las demás

codec-other = otro códec
sound = { $codec } { $rate } kHz { $channels }
sound-mono = mono
sound-stereo = estéreo
sound-channels = { $count } canales
format-fps = { $rate } fps
without-video = sin video
without-sound = sin sonido
mismatch-settings = { $name } se grabó con ajustes de { $codec } distintos de los de las demás partes.
mismatch-settings-video = { $name } se grabó con ajustes de video distintos de los de las demás partes.
mismatch-facts = { $name }: { $it }. Las demás partes: { $them }.
mismatch-rate = Solo los videos H.264 se unen con distintas velocidades de fotogramas.

## Por qué no se puede abrir un archivo, o falla una exportación

error-no-video = { $file }: el archivo no tiene video.
error-no-frames = { $file }: la pista de video no tiene fotogramas.
error-nothing-to-copy = El archivo no tiene audio ni video que copiar.
error-file-nothing-to-copy = { $file }: el archivo no tiene audio ni video que copiar.
error-nothing-to-join = No hay nada que unir.
error-no-video-to-retime = No hay video que reproducir a otra velocidad de fotogramas.
error-format-changes-in-the-part = una pista cambia de formato en medio de la parte; eso no se admite
error-format-changes-in-a-part = una pista cambia de formato en medio de una parte; eso no se admite
error-offset = desfase de composición fuera de rango
error-no-folder = no se conoce la carpeta del programa
