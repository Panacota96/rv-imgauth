> La versión de referencia es la inglesa ([quick-guide.md](quick-guide.md)); esta traducción la sigue.

# Guía rápida

RV ImgAuth busca señales de que una foto o una imagen (JPEG, HEIC/HEIF, PNG, WebP) se modificó después de tomarse. Lee
cada evidencia que se le entrega (un archivo, una carpeta o una lista de archivos) sin cambiarla, calcula su hash y
examina cada imagen en un proceso de análisis separado: la estructura del archivo, los metadatos (EXIF, XMP, IPTC,
texto PNG), las tablas de cuantización JPEG y sus huellas, la doble compresión, la copia-desplazamiento, la miniatura
incrustada y, si se desea, imágenes de referencia conocidas. También escribe mapas visuales (ELA, ruido, fantasmas
JPEG) para el perito. Escribe informes para el perito y para el cliente, y registra cada acción en un log de auditoría
encadenado por hashes. Sus hallazgos son **señales, no veredictos**: cada uno dice lo que muestra y lo que no
demuestra. Una imagen sin hallazgos no queda probada como auténtica, y un hallazgo no prueba una manipulación ni
muestra quién cambió la imagen ni por qué. Los mapas son ayudas visuales, no resultados. Esta versión no decodifica los
píxeles HEIC. Esta página cubre las seis tareas habituales. La guía completa es [usage.es.md](usage.es.md), y todas
las opciones están en [usage-cli.md](usage-cli.md) (en inglés).

```mermaid
flowchart LR
    E[/"Imágenes<br/>archivo, carpeta o lista"/] --> A["1 · analyze"]
    E --> AC["2 · analyze --case-dir"]
    A --> O[("rakvor-out/<br/>logs + informes + mapas")]
    AC --> C[("Carpeta del caso<br/>registro + log del caso + ejecuciones")]
    O --> VL["3 · verify-log"]
    C --> VC["4 · verify-case"]
    O -. "ejecución sin red" .-> TS["5 · timestamp"]
    TS --> VL
    K[/"Fotos que usted tomó<br/>con un dispositivo conocido"/] --> FP["6 · fingerprints learn"]
    FP -. "base local" .-> A
```

## Dos formas de usarlo

| Modo | Programa | Cuándo usarlo |
| --- | --- | --- |
| Aplicación de escritorio (GUI) | `rv-imgauth-gui.exe` (menú Inicio: *RV ImgAuth*) | Windows 10/11. Elige la evidencia y las opciones en una sola ventana, pulsa **Iniciar revisión** y luego mira los mapas en el visor de imágenes. |
| Línea de comandos (CLI) | `rv-imgauth.exe` | Scripts, lotes, los comandos de verificación (`verify-log`, `verify-case`, `timestamp`) y la base de huellas (`fingerprints`). |

Ambos usan el mismo motor. Con la misma evidencia y las mismas opciones dan los mismos hashes, hallazgos y mapas, y
ambos escriben los mismos archivos.

## Aplicación de escritorio: qué hace cada botón

No se escribe nada en el disco hasta que pulsa **Iniciar revisión**. Cada cambio que haga antes se guarda en memoria
y se escribe en el log de auditoría de la ejecución como una entrada `ui_*` cuando la ejecución empieza. Tras la
ejecución, los mapas que mire en el visor de imágenes quedan registrados en el `review.jsonl` de la ejecución
(`ui_map_viewed`).

| Botón o casilla | Qué hace | Qué escribe |
| --- | --- | --- |
| **Agregar archivos…** | Abre el selector de archivos de Windows y agrega los archivos elegidos a la lista de evidencia. | `ui_input_added` (una por archivo) |
| **Agregar carpeta…** | Agrega una carpeta completa. | `ui_input_added` |
| **Agregar ruta** | Agrega la ruta escrita en el cuadro de al lado (pulsar Enter hace lo mismo). | `ui_input_added` |
| Arrastrar y soltar | Los archivos o carpetas soltados en la ventana se agregan a la lista de evidencia, como con **Agregar archivos…**. | `ui_input_added` |
| **x** (junto a una entrada de evidencia) | Quita esa entrada de la lista de evidencia. | `ui_input_removed` |
| **Incluir subcarpetas** | Activada por defecto: las carpetas se leen con sus subcarpetas. | `ui_recursive_changed` |
| **Examinar…** junto a **Carpeta del caso** | Elige la carpeta compartida del caso. La carpeta de salida pasa a ser `<case>/runs/rv-imgauth/<RUN-ID>` y ya no se puede editar. | `ui_case_dir_changed` |
| **Registrar primero la evidencia con RV HashInv** | Aparece cuando hay una carpeta del caso. Ejecuta rv-hashinv sobre la misma evidencia antes del análisis, para que el caso tenga su registro de evidencias (Tarea 2). La línea de al lado muestra la versión de rv-hashinv encontrada o, en rojo, por qué no se puede usar ninguna. | `ui_intake_changed` |
| **Nivel de error (ELA)**, **Ruido**, **Fantasmas JPEG** (Mapas de análisis) | Los mapas que se escriben para cada imagen. ELA y Ruido están activados por defecto; Fantasmas JPEG no. | `ui_maps_changed` |
| **Detección de copia-desplazamiento** | Activada por defecto. Busca regiones copiadas dentro de la imagen. | `ui_copy_move_changed` |
| **Calidad JPEG para ELA** e **Imagen más grande** (selectores) | La calidad de recompresión del mapa ELA (95) y la imagen más grande que se decodifica (100 Mpx). | `ui_ela_quality_changed`, `ui_max_pixels_changed` |
| **Límites del proceso de análisis** (selectores de tiempo y memoria) | Tiempo (120 s) y memoria (2048 MB) permitidos al proceso de análisis para una imagen. Si se superan, la imagen recibe `PARSER_FAILED` y la revisión continúa. | `ui_worker_timeout_changed`, `ui_worker_memory_changed` |
| **Todos los archivos** / **Solo archivos señalados** (Informes por archivo) | Informes por archivo para todos los archivos, o solo para los que tienen un hallazgo por encima de informativo. | `ui_item_reports_changed` |
| **Añadir referencia** y **Examinar…** junto a **Imágenes de referencia** | Agregan originales conocidos del dispositivo que se afirma (rutas escritas, separadas por `;`, o archivos elegidos). Cada uno aparece con una **x** que lo quita. | `ui_references_changed` |
| **Examinar…** junto a **Base de huellas adicional** | Elige una base de huellas adicional (`.json`, como la escribe `fingerprints export`). ImgAuth omite las bases ilegibles o no válidas. | `ui_fingerprints_db_changed` |
| **Examinar…** junto a **Carpeta de salida** | Elige dónde se escriben `logs/` y `reports/` (por defecto `rakvor-out`). | Nada hasta la ejecución: la carpeta usada se registra en `environment.json` |
| **Perito** e **ID del caso** (campos de texto) | El nombre del perito (por defecto, su usuario de Windows) y una referencia de caso opcional. | Nada hasta la ejecución: el perito se escribe en cada entrada de auditoría y en cada informe, el ID del caso en los informes |
| **Sello de tiempo confiable** (casilla y dirección) | Activado por defecto. Pide a la autoridad RFC 3161 de esa dirección un sello de tiempo para el log de auditoría. Si activa el registro, RV HashInv envía otra solicitud antes del análisis. | `ui_timestamp_changed` |
| **Examinar…** junto a **Certificado de firma (.p12/.pfx)** | Elige su certificado. Cada informe PDF se firma entonces con él. Escriba la **Contraseña del certificado** en el campo de debajo. La contraseña solo se guarda en memoria y nunca se registra. | `ui_signing_certificate_changed` (solo la ruta) |
| **Iniciar revisión** | Inicia la ejecución con los ajustes mostrados. | `ui_start_clicked` y luego toda la ejecución (ver [Dónde van las salidas](#dónde-van-las-salidas)) |
| **Cancelar** | Se detiene después del archivo que se está leyendo y escribe informes parciales. | `item_cancelled`, `run_cancelled` |
| **Abrir informe** | Abre el informe de estadísticas (`statistics.<LANG>.html`) de la ejecución terminada. | Nada |
| **Abrir carpeta de logs** | Abre la carpeta de logs de la ejecución. | Nada |
| **Abrir informe de hashes** | Tras una ejecución con **Registrar primero la evidencia con RV HashInv**: abre el informe de estadísticas de rv-hashinv. | Nada |
| **Ver imagen** (uno por fila de la tabla Resultados) | Abre el visor de imágenes sobre ese elemento: la vista previa del original y un mapa lado a lado o superpuestos, los hallazgos, la estructura del archivo y los metadatos. | `ui_map_viewed` en el `review.jsonl` de la ejecución, una vez por elemento, mapa y modo de vista mostrados |
| **Volver a resultados** | Sale del visor de imágenes. | Nada |
| **-**, **+** y **Ajustar** (visor de imágenes) | Reducen, amplían y restablecen el zoom compartido del original y de la superposición. La rueda del ratón también amplía y arrastrar desplaza. | Nada |
| **ID de evidencia** (panel de resultado) | Tras una ejecución en una carpeta del caso, lista el ID de evidencia de cada elemento (E0001…) y su control contra el registro. Solo lectura. | Nada |
| **Advertencias** (panel de resultado) | Lista los errores encontrados durante la ejecución. Solo lectura. | Nada aquí: la ejecución registra cada error como `item_error` |

Al explorar carpetas se omiten los enlaces simbólicos, las uniones y los archivos especiales. El aviso y el informe de estadísticas indican el total. La aplicación muestra hasta tres ejemplos y `audit.jsonl` registra cada entrada omitida. Si el proceso se detiene de forma inesperada, la ejecución se marca como fallida y su carpeta queda incompleta.

El sello de tiempo solo es cualificado en el sentido de eIDAS si la dirección de la TSA es la de un prestador
cualificado de servicios de confianza (QTSP) inscrito en una lista de confianza de la UE; la dirección por defecto
(DigiCert) no lo es.

Los selectores (algoritmos de hash, idioma de los informes, idioma de la interfaz, formato de custodia) también se
registran: `ui_hash_selection_changed`, `ui_language_changed`, `ui_interface_language_changed` y
`ui_jurisdiction_changed`. En el visor de imágenes, los selectores **Archivo** y **Superposición**, la vista **Lado a
lado** / **Superpuesto** y el control deslizante **Opacidad del mapa** eligen lo que se muestra; antes de mostrar una
imagen, el visor la compara con el hash del log de auditoría (verde: coincide; rojo: modificada tras la ejecución).

**Cómo usar** abre la ayuda. Seleccione **Cerrar** o pulse Escape para volver al formulario. Seleccione **Abrir la guía** para abrir la guía rápida instalada.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### Revisión de imágenes

Examine la estructura, los metadatos y los indicios de compresión. Use los hallazgos para orientar el examen. Un mapa o un hallazgo no establece una manipulación, y un resultado sin hallazgos no establece la autenticidad.

1. Agregue imágenes o carpetas, o use rutas registradas en el caso.
2. Elija huellas, mapas y límites. Agregue referencias conocidas si las tiene.
3. Revise la salida y las opciones de confianza. Pulse Iniciar revisión.
4. Examine los resultados con Ver imagen.

| Campo (como se ve) | Qué significa | ¿Obligatorio? | Qué escribir | No es válido si |
| --- | --- | --- | --- | --- |
| **Idioma de la interfaz** | Cambia el idioma de la ventana y de la ayuda, con independencia del idioma de los informes. | Opcional (por defecto: English) | Elija English, Español o Français. | - |
| **1. Evidencia** | Archivos y carpetas que se van a analizar. Si usa una carpeta de caso y deja vacía la lista, se toman las rutas del registro. | Obligatorio | Agregue archivos o carpetas a la lista, o indique una carpeta de caso. | El registro con RV HashInv siempre requiere una lista explícita. Sin una carpeta del caso, una lista vacía desactiva Iniciar revisión. Si el registro del caso está vacío, agregue al menos una entrada. Una ruta inaccesible o no admitida provoca un error al recopilar las entradas. |
| **Agregar archivos…** | Agrega los archivos elegidos a la lista de evidencias. | Botón | En Windows, elija uno o varios archivos en el selector. | - |
| **Agregar carpeta…** | Agrega la carpeta elegida a la lista de evidencias. | Botón | En Windows, elija una carpeta en el selector. | - |
| **…o escriba / pegue una ruta y presione Enter** | Permite escribir o pegar una ruta de archivo o carpeta. | Opcional (por defecto: Vacío) | Introduzca una ruta y pulse Intro o haga clic en Agregar ruta. | - |
| **Agregar ruta** | Incorpora a la lista de evidencias la ruta escrita. | Botón | Haga clic después de introducir una ruta. Si el campo está vacío, el botón no tiene efecto. | - |
| **x** | Quita una entrada de la lista sin borrar el archivo ni la carpeta. | Botón | Haga clic en la x junto a la entrada. | - |
| **Incluir subcarpetas** | Incluye las carpetas internas al recopilar archivos de una carpeta de entrada. | Opcional (por defecto: Marcada) | Marque la casilla para incluir subcarpetas. Desmárquela para incluir solo los archivos del primer nivel. | - |
| **Carpeta del caso** | Fija la salida en el caso. RV Hub puede indicar la carpeta. Se cotejan los archivos con huellas calculadas si hay una entrada correspondiente en el registro. | Opcional (por defecto: Vacío) | Escriba una ruta y salga del campo para aplicarla, o use Examinar en Windows. Para un caso nuevo indique también el ID del caso. | Un caso nuevo requiere un ID. Al abrir un caso existente se comprueban case-log.jsonl y evidence/registry.json. Se omiten evidence/registry.csv y los registros de ejecuciones anteriores. Si falla la comprobación o el ID no coincide, la ejecución se detiene. |
| **Examinar…** | Abre el selector de carpeta del caso. | Botón | En Windows, seleccione una carpeta. | - |
| **Registrar primero la evidencia con RV HashInv** | Ejecuta primero RV HashInv para registrar evidencias en el caso. | Opcional (por defecto: Desmarcada) | Indique una carpeta de caso y agregue archivos o carpetas. | Requiere entradas explícitas y un rv-hashinv operativo. La cancelación o un código de salida distinto de 0 o 3 detiene el análisis. Con 0 o 3, el análisis puede terminar aunque haya errores de registro. Revise el informe de RV HashInv y los ID de evidencia. |
| **2. Algoritmos de hash (elija 1 o 2)** | Define las huellas que se calculan para cada archivo. En un caso se puede agregar o sustituir un algoritmo para cotejar las huellas con el registro. | Obligatorio | Seleccione uno o dos. Al inicio está seleccionado sha256. | La última casilla marcada no se puede desmarcar. Si hay dos marcadas, las demás quedan desactivadas. |
| **md5** | Calcula la huella md5 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha1** | Calcula la huella sha1 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha256** | Calcula la huella sha256 de cada archivo. | Opcional (por defecto: Marcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha512** | Calcula la huella sha512 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha3-256** | Calcula la huella sha3-256 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **blake3** | Calcula la huella blake3 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **Nivel de error (ELA)** | Muestra diferencias de recompresión en imágenes JPEG decodificadas. | Opcional (por defecto: Marcada) | Marque para activar o desmarque para omitir. | - |
| **Ruido** | Muestra el ruido residual y los niveles de ruido de los píxeles decodificados. | Opcional (por defecto: Marcada) | Marque para activar o desmarque para omitir. | - |
| **Fantasmas JPEG** | Compara recompresiones JPEG de calidad 50, 60, 70, 80 y 90 en JPEG decodificados de hasta 24 MP. | Opcional (por defecto: Desmarcada) | Marque para activar o desmarque para omitir. | - |
| **Detección de copia-desplazamiento** | Busca regiones similares en la imagen decodificada. | Opcional (por defecto: Marcada) | Marque para activar o desmarque para omitir. | - |
| **Calidad JPEG para ELA** | Fija la calidad de recompresión JPEG solo para ELA. | Opcional (por defecto: 95) | 75, 85, 90, 95, 100 | - |
| **Imagen más grande** | Omite el análisis de píxeles por encima de este tamaño. Se pueden examinar la estructura y los metadatos. | Opcional (por defecto: 100 Mpx) | 25, 50, 100, 120 Mpx | - |
| **Tiempo máx. (s)** | Limita el tiempo del proceso por imagen. Si se agota, se genera PARSER_FAILED. | Opcional (por defecto: 120 s) | 60, 120, 300, 600, 1800 s | - |
| **Memoria (MB)** | Fija el límite de memoria del proceso de imagen. | Opcional (por defecto: 2048 MB) | 1024, 2048, 4096, 8192, 16384 MB | - |
| **Todos los archivos** | Solicita informes para cada elemento procesado. | Opcional (por defecto: Marcada) | Seleccione esta opción. | - |
| **Solo archivos señalados** | Omite informes individuales con estado ok. Las estadísticas incluyen esos elementos. | Opcional (por defecto: Desmarcada) | Seleccione esta opción. | - |
| **Imágenes de referencia** | Compara las imágenes interpretadas con las referencias interpretadas correctamente. La propiedad debe ser aplicable al elemento y coincidir en todas las referencias interpretadas. | Opcional (por defecto: Vacío) | Separe las rutas con ; y pulse Intro. Use originales conocidos del mismo dispositivo. | Cada ruta agregada debe apuntar a un archivo. |
| **Añadir referencia** | Agrega las referencias escritas a la lista. | Botón | Haga clic tras escribir las rutas. | - |
| **Examinar…** | Selecciona imágenes de referencia en Windows. | Botón | jpg, jpeg, png, webp, heic, heif | - |
| **x** | Quita una referencia solo de la lista. | Botón | Pulse x junto a la referencia. | - |
| **Base de huellas adicional** | Selecciona una base de huellas adicional para este análisis. | Opcional (por defecto: Vacío) | Escriba una ruta de JSON de huellas y salga del campo. | Si falta el archivo, la ejecución no se inicia. ImgAuth omite las bases ilegibles o no válidas. En audit.jsonl, compruebe que la fuente extra de fingerprint_dbs tenga el estado loaded. |
| **Examinar…** | Selecciona la base de huellas adicional en Windows. | Botón | Seleccione un archivo JSON. | - |
| **Idioma de los informes** | Define los idiomas de las estadísticas, las revisiones técnicas y los resúmenes. El formulario de cadena de custodia sigue la jurisdicción. | Opcional (por defecto: English) | Elija English, Español, Français o Los tres (EN + ES + FR). | - |
| **Carpeta de salida** | Determina dónde se guardan los registros y los informes. La aplicación completa y bloquea este campo cuando se indica una carpeta de caso. | Obligatorio | Si trabaja sin un caso, escriba o elija una carpeta en la que pueda escribir. El valor inicial es rakvor-out. | Sin una carpeta del caso, una ruta vacía desactiva Iniciar revisión. La ejecución falla si no se puede escribir en esa carpeta. |
| **Examinar…** | Abre el selector de carpeta de salida para una ejecución independiente. | Botón | En Windows, elija una carpeta. El botón se oculta cuando se indica una carpeta de caso. | - |
| **Perito** | Identifica al perito en el registro de auditoría y en los informes. | Opcional (por defecto: Usuario del sistema operativo) | Escriba un nombre. Si deja el campo vacío, se usa el usuario del sistema operativo. | - |
| **ID del caso** | Añade la referencia del caso a los informes. En un caso nuevo se guarda en case.json. | Opcional (por defecto: Vacío (solo necesario para crear un caso)) | Introduzca un ID al crear un caso. Un caso existente aporta su ID guardado y rechaza uno distinto. | Se rechaza un caso nuevo sin ID. Se rechaza un caso existente si el ID introducido difiere del guardado. |
| **Formato de custodia** | Selecciona el formulario de cadena de custodia. Colombia lo genera en español e inglés, y Francia en francés e inglés. En un caso existente se usa la jurisdicción guardada. | Opcional (por defecto: Colombia (Fiscalía)) | Elija Colombia (Fiscalía) o Francia (scellé). | - |
| **Sello de tiempo confiable** | ImgAuth solicita un sello RFC 3161 para la última huella de la cadena de auditoría entre los informes individuales y el estadístico. Si activa el registro, RV HashInv envía otra solicitud antes del análisis. | Opcional (por defecto: Marcada) | Marque la casilla para solicitar el sello o desmárquela para omitir la solicitud. Desactivar solo evita solicitudes de sellado. Defina RV_NO_UPDATE_CHECK=1 antes de iniciar para evitar la consulta de actualizaciones. | - |
| **Dirección de la TSA** | Indica a qué dirección se envía la solicitud de sellado. Si la solicitud falla, el sello queda pendiente y la ejecución puede continuar. | Opcional (por defecto: http://timestamp.digicert.com) | Introduzca la dirección HTTP o HTTPS de una autoridad de sellado de tiempo. Una dirección vacía o un esquema no admitido deja el sello pendiente. El campo se puede editar cuando el sellado está activado. | - |
| **Certificado de firma (.p12/.pfx)** | Firma los PDF con un archivo PKCS#12 que contiene una clave privada RSA. | Opcional (por defecto: Vacío (PDF sin firma)) | Escriba la ruta al archivo o use Examinar en Windows. La aplicación rechaza una ruta que no apunta a un archivo. | La ejecución falla antes del análisis de imágenes si no se puede abrir el archivo, la clave no es RSA o la contraseña es incorrecta. |
| **Examinar…** | Abre el selector del archivo de firma PKCS#12. | Botón | En Windows, seleccione un archivo .p12 o .pfx con una clave privada RSA. | - |
| **Contraseña del certificado** | Permite abrir el archivo PKCS#12. La contraseña se mantiene en memoria y nunca se registra. | Opcional (por defecto: Vacío) | Introduzca la contraseña del archivo si la tiene. | Una contraseña incorrecta detiene la ejecución antes del análisis de imágenes. |
| **Iniciar revisión** | Iniciar revisión toma una instantánea de la lista de evidencias y los ajustes. Los controles se desactivan durante la ejecución. Durante la ejecución, la aplicación ignora los archivos que se sueltan en la ventana y muestra un aviso. La lista de evidencias no cambia. | Botón | Haga clic cuando haya indicado una carpeta de caso o haya agregado al menos una entrada de evidencia y escrito una carpeta de salida. Al pulsar se hacen otras validaciones. | - |
| **Cancelar** | Durante el registro solicita parar sin analizar. Después se comprueba entre archivos y bloques de cálculo de huellas. El análisis en curso termina primero. Los informes parciales dependen de que se complete la escritura. | Botón | Haga clic durante la ejecución. | - |
| **ID de evidencia** | Muestra, para cada archivo vinculado al caso, su ID de evidencia y el resultado de la comparación con el registro: verificado, no coincide o no está en el registro del caso. | Opcional (por defecto: Desplegada) | Haga clic en el encabezado para desplegar o plegar la lista cuando haya resultados del caso. | - |
| **Abrir informe** | Abre el informe HTML de estadísticas en el idioma de informe seleccionado (inglés si se eligen los tres). | Botón | Haga clic cuando se muestren los resultados de una ejecución finalizada o cancelada. | - |
| **Abrir carpeta de logs** | Abre la carpeta de registros de la ejecución. | Botón | Haga clic cuando se muestren los resultados de una ejecución finalizada o cancelada. | - |
| **Abrir informe de hashes** | Abre las estadísticas de registro o su carpeta si falta el HTML. | Botón | Pulse cuando esté disponible la carpeta del informe de registro. | - |
| **Ver imagen** | Abre el visor de imágenes de esta fila. | Botón | Pulse en una fila con un elemento disponible en el visor. | - |
| **Advertencias** | Enumera las advertencias, incluidos los fallos de sellado de ImgAuth. Compruebe el sello del registro en el informe de RV HashInv. | Opcional (por defecto: Desplegada) | Haga clic en el encabezado para plegar o desplegar la lista cuando haya advertencias. | - |

Qué escribe y muestra:

- Sin un caso, &lt;OUT&gt;/logs/&lt;RUN-ID&gt;/ contiene audit.jsonl, audit.log, hashes.csv y environment.json. &lt;OUT&gt;/reports/&lt;RUN-ID&gt;/ contiene statistics.json y statistics.&lt;LANG&gt;.html y statistics.&lt;LANG&gt;.pdf. Cada elemento seleccionado para informes tiene una subcarpeta items/&lt;INDEX&gt;-&lt;FILENAME&gt;/ con technical.json, summary.json, custody.json y los archivos .&lt;LANG&gt;.html y .&lt;LANG&gt;.pdf correspondientes. Las estadísticas, las revisiones técnicas y los resúmenes usan los idiomas seleccionados para los informes. Los formularios de custodia usan los idiomas de la jurisdicción.
- Para imágenes interpretadas, las carpetas individuales pueden contener structure.json, metadata.json y, con píxeles decodificados, maps/original.png y los mapas aplicables: ela.png, noise.png, noise-sigma.png, ghost-qNN.png, copymove.png, thumbnail-diff.png. audit.jsonl registra las huellas de environment.json, hashes.csv, los informes individuales y estadísticos generados y las salidas JSON y PNG de imagen cuya huella se pudo calcular. La copia legible audit.log no se verifica.
- Con un caso, estos archivos se guardan en logs/ y reports/ dentro de &lt;CASE&gt;/runs/rv-imgauth/&lt;RUN-ID&gt;/. La ejecución añade run_started y run_finished a case-log.jsonl. Al crear un caso se escribe case.json. Solo RV HashInv escribe evidence/registry.json y evidence/registry.csv durante el registro. Al abrir un caso se comprueban case-log.jsonl y evidence/registry.json. Use verify-case para comprobar las ejecuciones anteriores que figuran en el registro del caso. Comprueba audit.jsonl, los vínculos con el caso, los sellos de tiempo y las salidas registrados, y review.jsonl si existe. Ninguna de las dos comprobaciones incluye evidence/registry.csv.
- Si el sellado de tiempo RFC 3161 se realiza correctamente, se escriben timestamp-&lt;SEQ&gt;.tsr y timestamp-&lt;SEQ&gt;.json en la carpeta de logs. El número de secuencia se rellena con ceros hasta tener al menos cinco dígitos. Si falla la solicitud de ImgAuth, la aplicación marca el sello como pendiente y muestra una advertencia. Consulte el informe de RV HashInv para comprobar el sello del registro.
- La ventana muestra el progreso, los tiempos, los recuentos de archivos y errores, los hallazgos por gravedad, los resultados por archivo, los ID de evidencia del caso cuando están disponibles y las advertencias. Las acciones de ayuda se guardan con las demás acciones de la interfaz en el preámbulo de auditoría de la siguiente ejecución.
- Ejecute verify-log por separado. Una comprobación correcta no detectó entradas modificadas, eliminadas o reordenadas. Detectar un truncamiento o una reescritura completa requiere un anclaje externo.

### Visor de imágenes

Compare la vista previa guardada con los mapas sin volver a abrir la evidencia. Las zonas claras o irregulares pueden deberse al contenido de la imagen, la compresión o el cambio de tamaño, y no demuestran por sí solas una edición.

1. Elija un elemento y un mapa disponible. Revise los indicadores si hay huellas registradas.
2. Elija una vista. Use la rueda para ampliar y arrastre para desplazar. Los mapas se ajustan a la vista previa.
3. Lea los hallazgos junto con la estructura y los metadatos.

| Campo (como se ve) | Qué significa | ¿Obligatorio? | Qué escribir | No es válido si |
| --- | --- | --- | --- | --- |
| **Idioma de la interfaz** | Cambia el idioma de la ventana y de la ayuda, con independencia del idioma de los informes. | Opcional (por defecto: English) | Elija English, Español o Français. | - |
| **Volver a resultados** | Vuelve a la tabla de resultados. | Botón | Pulse para cerrar el visor. | - |
| **Archivo** | Cambia de imagen y restablece mapa, zoom, desplazamiento y filtro. | Opcional (por defecto: Fila seleccionada) | Elija un nombre de archivo. | - |
| **Superposición** | Cambia el mapa y conserva la región visible. | Opcional (por defecto: Primer mapa disponible) | Seleccione un mapa generado para este elemento. | Desactivado sin mapas. |
| **Lado a lado** | Muestra vista previa y mapa en paneles contiguos. | Opcional (por defecto: Marcada) | Seleccione esta opción. | - |
| **Superpuesto** | Superpone el mapa a la vista previa. | Opcional (por defecto: Desmarcada) | Seleccione esta opción. | - |
| **Opacidad del mapa** | Controla la visibilidad del mapa en modo combinado. | Opcional (por defecto: 0.50) | Deslice de 0 a 1. | - |
| ** - ** | Reduce el zoom hasta el 50%. | Botón | Pulse una vez por paso. | - |
| ** + ** | Aumenta el zoom hasta el 1600%. | Botón | Pulse una vez por paso. | - |
| **Ajustar** | Restablece el zoom al 100% y centra la vista. | Botón | Pulse tras ampliar o desplazar. | - |
| **Hallazgos de este archivo** | Muestra observaciones y sus límites. | Opcional (por defecto: Expandido) | Pulse el título para expandir o contraer. | - |
| **Estructura del archivo** | Muestra elementos, posiciones y longitudes disponibles. | Opcional (por defecto: Contraído) | Pulse el título para expandir o contraer. | - |
| **Metadatos** | Muestra etiquetas disponibles y problemas de lectura. | Opcional (por defecto: Expandido) | Pulse el título para expandir o contraer. | - |
| **Filtrar etiquetas…** | Filtra filas de metadatos sin distinguir mayúsculas. | Opcional (por defecto: Vacío) | Escriba parte del grupo, etiqueta o valor al cargar los metadatos. | - |

Qué escribe y muestra:

- El visor registra ui_map_viewed en review.jsonl junto a audit.jsonl cuando aparece un mapa o cambia el elemento, el mapa o el modo. Mientras se mantiene la misma vista, no se añaden entradas. Un elemento sin mapas no genera ninguna entrada. Si desde él vuelve al mismo mapa en el mismo modo, se registra una nueva vista. Si falla la escritura, el evento queda pendiente para el registro de auditoría de la siguiente ejecución.

La evidencia nunca se modifica: las herramientas Rakvor solo la leen. Cada resultado es una señal, no un veredicto: dice lo que se observó, no lo que prueba.
<!-- help:end -->

## Tarea 1: Analizar una imagen o una carpeta

1. Compruebe la compilación una vez en este PC: `rv-imgauth self-test` debe imprimir `PASS` para cada algoritmo
   (código de salida 0).
2. Ejecute el análisis sobre una copia verificada de la evidencia (los archivos nativos, no capturas de pantalla ni
   copias vueltas a guardar), nunca sobre el soporte original. Omita `--no-timestamp` cuando el PC pueda llegar a la
   TSA: la ejecución obtiene entonces también el sello de tiempo (`timestamp: ok …`).

   ```powershell
   rv-imgauth analyze -i evidence -r --hash sha256,md5 --lang es --case CASE-2026-014 --actor "Ana Ruiz" --no-timestamp
   ```

3. Lea el resumen. Sobre una copia de la evidencia de muestra (`examples\sample\evidence`, 15 imágenes sintéticas) en
   `evidence`, sin red (`--no-timestamp`), el comando anterior imprime (el tiempo transcurrido varía):

   ```text
   DONE (high-severity findings)  run 20261126T132030Z-ab84ac
     items: 15  bytes: 1330737  errors: 0  elapsed: 2 min 33 s
     findings: high 1, medium 10, low 11, info 45
     timestamp: off
     report: rakvor-out\reports\20261126T132030Z-ab84ac\statistics.es.html
     logs:   rakvor-out\logs\20261126T132030Z-ab84ac
   ```

4. Abra el archivo `report:`. Luego, para cada elemento, abra `technical.<LANG>.html` (para el perito) o
   `summary.<LANG>.html` (para el cliente), y mire los mapas con **Ver imagen** en la aplicación de escritorio (o en
   `maps/`, pero esa visualización no se registra).

**Qué escribe:** `rakvor-out/logs/<RUN-ID>/` (log de auditoría, `hashes.csv`, `environment.json`) y
`rakvor-out/reports/<RUN-ID>/` (informe de estadísticas y, por elemento, una revisión técnica, un resumen, un formato
de custodia, `structure.json`, `metadata.json` y `maps/`).

**Cómo leer el resultado:** `DONE` con código de salida 0 significa que no hay hallazgos de severidad alta.
`DONE (high-severity findings)` con código de salida 3 es un resultado normal para una evidencia, no un error: aquí la
muestra `pix-copy-move.jpg` da `COPY_MOVE_CANDIDATE` a propósito. Abra los elementos cuyo estado es `problem`. Cada
hallazgo indica lo que muestra y lo que no demuestra; [usage.es.md](usage.es.md#5-interpretar-cada-hallazgo) dice qué
comprobar antes de apoyarse en cada código. `timestamp: pending` significa que no se pudo contactar con la autoridad
(ver la Tarea 5).

Opciones del análisis:

| Opción | Qué fija |
| --- | --- |
| `--input` (`-i`) | Un archivo o una carpeta que revisar. Repítala para varios. |
| `--input-list` (`-L`) | Un archivo de texto con una ruta por línea. |
| `--recursive` (`-r`) | Leer también las subcarpetas. |
| `--hash` (`-H`) | Uno o dos de md5, sha1, sha256, sha512, sha3-256, blake3 (por defecto sha256). |
| `--out` (`-o`) | Carpeta de salida (por defecto `rakvor-out`). |
| `--lang` (`-l`) | Idioma de los informes: en, es, fr o all. |
| `--actor` (`-a`) | Nombre del perito en el log de auditoría y en los informes. |
| `--case` (`-c`) | Identificador del caso impreso en los informes. |
| `--progress` (`-p`) | bar, jsonl (un evento JSON por línea) o none. |
| `--jurisdiction` (`-j`) | Formato de custodia: co (Colombia) o fr (Francia). |
| `--tsa-url` | Autoridad RFC 3161 (por defecto `http://timestamp.digicert.com`). |
| `--no-timestamp` | Sin solicitud de sello de tiempo (laboratorios sin red). |
| `--sign-cert` | Su certificado `.p12`/`.pfx`: cada informe PDF se firma con él. |
| `--sign-pass-env` | La variable de entorno que contiene su contraseña (por defecto `RV_SIGN_PASSWORD`). |
| `--maps` | Los mapas por imagen: ela, noise, ghosts o none (por defecto `ela,noise`). |
| `--copy-move` | on (por defecto) u off: la búsqueda de copia-desplazamiento. |
| `--ela-quality` | Calidad de recompresión del mapa ELA, de 1 a 100 (por defecto 95). |
| `--max-pixels` | Las imágenes con más píxeles no se decodifican (por defecto 100 000 000). |
| `--reference` | Un original conocido del dispositivo que se afirma, con el que se compara cada elemento. Repítala para varios. |
| `--worker-timeout` | Segundos permitidos para una imagen (por defecto 120). |
| `--worker-memory` | Límite de memoria del proceso de análisis en MiB (por defecto 2048). |
| `--fingerprints-db` | Una base de huellas adicional (Tarea 6). |
| `--item-reports` | all (por defecto) o flagged: informes por archivo solo para los archivos con un hallazgo por encima de informativo. |
| `--case-dir` | La carpeta compartida del caso (Tarea 2). |
| `--evidence` (`-E`) | ID de evidencias registradas que analizar (Tarea 2). |
| `--intake` | hashinv: registrar primero la evidencia con rv-hashinv (Tarea 2). |
| `--hashinv-exe` | El programa rv-hashinv que se usa con `--intake hashinv` (Tarea 2). |

## Tarea 2: Analizar evidencia en una carpeta del caso

1. Elija una carpeta para el caso, en el volumen del caso, por ejemplo `cases\CASE-2026-014`. rv-imgauth es una
   herramienta de análisis: verifica cada archivo contra el registro de evidencias que escribe la herramienta de
   recepción, rv-hashinv. Nunca escribe el registro.
2. Registre y analice en un solo paso: `--intake hashinv` ejecuta primero rv-hashinv sobre la misma evidencia (crea el
   caso, así que indique `--case` y `--jurisdiction`). rv-hashinv se busca en `--hashinv-exe`, `RV_HASHINV`, junto a
   rv-imgauth, en la carpeta de instalación de RV HashInv y luego en `PATH`. Si el caso ya se registró antes, omita
   `--intake hashinv`.

   ```powershell
   rv-imgauth analyze --case-dir cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co -i evidence -r --intake hashinv --no-timestamp
   ```

3. Lea la última línea del resumen:

   ```text
     case:   CASE-2026-014 (analysis) verified 15, mismatched 0, not in registry 0
   ```

4. Más adelante, para analizar de nuevo algunos elementos registrados, indique sus ID:

   ```powershell
   rv-imgauth analyze --case-dir cases\CASE-2026-014 --evidence E0001,E0002 --no-timestamp
   ```

**Qué escribe:** la ejecución en `runs/rv-imgauth/<RUN-ID>/logs` y `/reports`, y sus entradas `run_started` y
`run_finished` en `case-log.jsonl` (con `--intake hashinv`, rv-hashinv escribe además `case.json`, el registro
`evidence/registry.json` y `.csv` y su propia ejecución en `runs/rv-hashinv/`).

**Cómo leer el resultado:** `verified` cuenta los archivos cuyos hashes coinciden con el registro. Un archivo que
difiere del registro recibe el hallazgo alto `EVIDENCE_HASH_MISMATCH_WITH_CASE` (se analiza igualmente); un archivo
que no está en el registro recibe `EVIDENCE_NOT_IN_CASE_REGISTRY` (medio). El código de salida 3 antes de leer nada
significa que la carpeta del caso no pasó la verificación: no se escribió nada en ella (ejecute la Tarea 4). El código
de salida 2 indica un error de uso, por ejemplo una carpeta que pertenece a otro caso o un ID de evidencia
desconocido.

## Tarea 3: Verificar el log de auditoría de una ejecución

1. Indique a `verify-log` la carpeta de logs de la ejecución (o el `audit.jsonl` que contiene):

   ```powershell
   rv-imgauth verify-log rakvor-out\logs\20261126T132030Z-ab84ac
   ```

2. Lea la salida:

   ```text
   OK  159 entries, chain intact: rakvor-out\logs\20261126T132030Z-ab84ac\audit.jsonl
       truncation not detectable without a timestamp or case record
       outputs: 248 verified of 248 recorded (md5, sha256)
   ```

3. Si la ejecución tiene sello de tiempo, agregue `--tsa-ca <raíces de la TSA.pem>` para comprobar también la cadena
   de certificados de la TSA contra los certificados raíz de la propia TSA. Si se vieron mapas en la GUI, la salida da
   además `review.jsonl: N entries, chain intact`.

**Qué escribe:** nada. Solo lee.

**Cómo leer el resultado:** Con `OK` (código de salida 0), la verificación no detectó entradas modificadas, eliminadas o reordenadas. `OK` solo se aplica a las comprobaciones realizadas. Conserve la estructura original de carpetas. Si copia solo los logs, verify-log puede omitir informes y mapas. Revise los recuentos de archivos verificados y omitidos y cada motivo. Detectar un truncamiento o una reescritura completa requiere un anclaje externo. `BROKEN` (código de salida 3) lista un problema por línea. El código de salida 1
significa que no se puede leer el log o el archivo `--tsa-ca`. La revocación del certificado de la TSA nunca se
comprueba.

## Tarea 4: Verificar un caso completo

1. Ejecute `verify-case` sobre la carpeta que contiene `case.json`; añada `--rehash` cuando la evidencia registrada sea
   accesible (vuelve a leer cada elemento y lo compara con el registro):

   ```powershell
   rv-imgauth verify-case cases\CASE-2026-014
   ```

2. Lea la salida (después de la Tarea 2: la ejecución de recepción de rv-hashinv y las dos ejecuciones de rv-imgauth):

   ```text
   OK  case CASE-2026-014: 8 case-log entries, 15 registered items, 3 runs verified: cases\CASE-2026-014
       outputs: 454 verified of 454 recorded by the runs' audit logs
       final case-log entry: #8 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**Qué escribe:** nada. Solo lee.

**Cómo leer el resultado:** Con `OK` (código de salida 0), no se detectaron discrepancias en el log del caso, el registro, los logs de ejecución y revisión ni las salidas registradas. Las advertencias (por ejemplo, una ejecución todavía en curso) se imprimen pero no hacen
fallar la comprobación. También es un problema una carpeta de ejecución que el log del caso no anuncia, o una ejecución terminada
cuyo final falta allí. Los elementos registrados en una ruta de red se nombran, no se abren, salvo que añada
`--allow-network-paths`: esa ruta la escribió quien creó el caso. Añada
`--tsa-ca <archivo de CA>` para comprobar también quién emitió los sellos de tiempo; sin él, es una advertencia. `BROKEN` (código de salida 3) lista cada comprobación fallida. El código de salida 1 significa
que la carpeta no es una carpeta de caso (no tiene `case.json`).

## Tarea 5: Agregar el sello de tiempo después de trabajar sin red

1. Sin red, ejecute el análisis como siempre, o con `--no-timestamp` (o `RV_NO_TIMESTAMP=1`) para que no se envíe
   ninguna solicitud. Sin `--no-timestamp`, el resumen muestra `timestamp: pending`.

   ```powershell
   rv-imgauth analyze -i evidence\edited-gimp.jpg -o offline --no-timestamp
   ```

2. Cuando vuelva la red, agregue el sello de tiempo a la carpeta de logs de la ejecución:

   ```powershell
   rv-imgauth timestamp offline\logs\20261126T132521Z-c392d6
   ```

3. Lea el resultado: `OK  timestamp 2026-11-26T13:25:34Z by http://timestamp.digicert.com covers entry #18`. Use
   `--tsa-url` para elegir otra autoridad y `--actor` para nombrar al perito en la nueva entrada de auditoría.
4. Ejecute la Tarea 3 sobre la misma carpeta. Ahora muestra la línea del sello de tiempo y `TSA signature valid`:

   ```text
   OK  19 entries, chain intact: offline\logs\20261126T132521Z-c392d6\audit.jsonl
       timestamp 2026-11-26T13:25:34Z by http://timestamp.digicert.com covers entry #18: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation not excluded: the timestamp's authority was not checked against a trusted list (use --tsa-ca)
       outputs: 23 verified of 24 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00018.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**Qué escribe:** `timestamp-<SEQ>.tsr` (el token RFC 3161) y `timestamp-<SEQ>.json` en la carpeta de logs, y la
entrada `timestamp_obtained` en `audit.jsonl`.

**Cómo leer el resultado:** el código de salida 0 significa que el sello de tiempo se obtuvo y se registró. El código
de salida 1 significa que no se pudo contactar con la autoridad; no cambió nada, así que vuelva a intentarlo más
tarde. El código de salida 3 significa que el log falta o está roto; a un log con la cadena rota no se le agrega ningún sello de
tiempo. El sello de tiempo prueba cuándo existía el log, no que la evidencia sea auténtica. El registro de revisión
(`review.jsonl`) se escribe después de la ejecución y no lo cubre el sello de tiempo de la ejecución.

## Tarea 6: Enseñar a la herramienta una cámara o un editor

1. Cree usted mismo originales conocidos: tome fotos con el dispositivo, o guarde archivos con la aplicación o el
   editor. Aprenda solo de archivos cuyo origen pueda probar. La base starter de esta versión está vacía: hasta que
   aprenda originales, cada JPEG da `QT_UNKNOWN`.
2. Aprenda el dispositivo. Aquí las dos imágenes de referencia de la muestra hacen las veces de esas fotos:

   ```powershell
   rv-imgauth fingerprints learn evidence\reference\ref-1.jpg evidence\reference\ref-2.jpg --label "Phone X camera" --category camera --case LAB-2026-03 --actor "Ana Ruiz"
   ```

3. Lea el resultado (primeras líneas; las siguientes dan las rutas de la base y de su log de auditoría y su SHA-256
   antes y después):

   ```text
   LEARNED local-phone-x-camera (Phone X camera, camera) from 2 file(s)
     producer contains: (none)
     creator contains:  Canon | Canon EOS R6
     traits:            qt_sha256=cfe3218ae132279888e3a2b4c6949ea5cfa8df2c92a42e1dac9597d5b622b545, subsampling=4:2:0
   ```

4. Vea lo que ha aprendido este puesto con `rv-imgauth fingerprints list --db local` (`--db starter` para las
   entradas incluidas, sin `--db` para ambas).
5. Exporte la base local para otro PC o para la revelación a la otra parte (un archivo existente nunca se
   sobrescribe); `--db starter` exporta la incluida:

   ```powershell
   rv-imgauth fingerprints export --out lab-fingerprints-2026-11.json
   ```

   En el otro PC, entréguela al análisis con `--fingerprints-db lab-fingerprints-2026-11.json`.

**Qué escribe:** `%LOCALAPPDATA%\Rakvor\rv-imgauth\fingerprints.local.json` (la base local, que usa cada análisis
posterior) y su log de cambios encadenado por hashes `fingerprints.audit.jsonl` en la misma carpeta; `export` escribe
el archivo indicado por `--out`. No se envía nada a ningún sitio.

**Cómo leer el resultado:** una coincidencia en un análisis posterior (`QT_MATCHES_DEVICE`, `QT_MATCHES_EDITOR`) es
una señal sobre el último codificador de la imagen, no sobre una persona ni un dispositivo concreto; las cadenas de
software se pueden falsificar. Categorías: camera, os, app, editor, messenger, library. El código de salida 1 indica
un archivo que no se puede leer o del que no se puede aprender, una base ilegible o un archivo de exportación que ya
existe; el código de salida 2, un error de uso (categoría desconocida, falta `--label`).

## Otros comandos

| Comando | Qué hace |
| --- | --- |
| `rv-imgauth self-test` | Comprueba cada algoritmo de hash contra valores de prueba publicados. |
| `rv-imgauth fingerprints` | Agrupa `learn`, `list` y `export` (Tarea 6). |
| `rv-imgauth update-check` | Le dice si hay publicada una versión más reciente. Solo avisa: no se descarga nada. `RV_NO_UPDATE_CHECK=1` lo desactiva. |
| `rv-imgauth describe --json` | Imprime la descripción de la herramienta para RV Hub. No lee ni escribe nada. |

## Códigos de salida

| Código | Significado | Lo devuelve |
| --- | --- | --- |
| 0 | Terminado; ningún hallazgo de severidad alta (comandos de verificación: sin discrepancias detectadas). | todos los comandos |
| 1 | Error de ejecución: entrada no encontrada, salida no escribible, log del caso bloqueado, contraseña de certificado incorrecta, falta el archivo de `--fingerprints-db`, TSA inalcanzable (solo `timestamp`; `analyze` muestra `timestamp: pending` y continúa), carpeta que no es de caso, un self-test fallido, un archivo del que no se puede aprender o un archivo de exportación que ya existe, o una comprobación de actualizaciones que no se pudo hacer. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `fingerprints`, `update-check` |
| 2 | Error de uso: opción desconocida, valor incorrecto, más de dos algoritmos, carpeta de caso de otro caso, ID de evidencia desconocido, categoría de huella desconocida. | todos los comandos (opción desconocida); `analyze`, `fingerprints learn` |
| 3 | Al menos un hallazgo de severidad alta, un log de auditoría o de revisión roto, una comprobación del caso fallida o (para `update-check`) una versión más reciente. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Cancelado con Ctrl+C: se escriben informes parciales y la cancelación queda en el log de auditoría. | `analyze` |

## Dónde van las salidas

```mermaid
flowchart TB
    OUT["--out (por defecto rakvor-out)"] --> L["logs/&lt;RUN-ID&gt;/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json<br/>review.jsonl (mapas vistos)"]
    OUT --> R["reports/&lt;RUN-ID&gt;/<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-nombre/<br/>technical · summary · custody<br/>structure.json · metadata.json · maps/"]
    CASE["--case-dir CASO"] --> CJ["case-log.jsonl<br/>(case.json, registro: rv-hashinv)"]
    CASE --> RUN["runs/rv-imgauth/&lt;RUN-ID&gt;/<br/>logs/ + reports/"]
    FP["fingerprints learn"] --> DB["%LOCALAPPDATA%\Rakvor\rv-imgauth\<br/>fingerprints.local.json · fingerprints.audit.jsonl"]
```

Sin `--case-dir`, cada ejecución crea `logs/<RUN-ID>/` y `reports/<RUN-ID>/` dentro de `--out` (por defecto
`.\rakvor-out`, relativo a la carpeta actual). Con `--case-dir`, van a `<CASE>/runs/rv-imgauth/<RUN-ID>/`. Guarde la
carpeta de logs junto con los informes: documenta el trabajo realizado.
