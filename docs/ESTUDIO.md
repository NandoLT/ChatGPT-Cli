# Estudio inicial de ChatGPT-Cli

Fecha: 7 de diciembre de 2026. Este documento recoge el diseño propuesto antes de implementar. Consulta el [README](../README.md) y la [hoja de ruta](ROADMAP.md) para ver el estado de la aplicación.

## 1. Idea de producto

ChatGPT-Cli será una aplicación de terminal escrita en Rust. Al abrirla, el usuario encontrará fijados, conversaciones y proyectos, y podrá continuar trabajando sin recordar identificadores o directorios de sesiones anteriores.

El alcance inicial asume una TUI que se ejecuta en una terminal existente. Un emulador de terminal con ventana propia, renderizador, pestañas de shell y gestión de pseudoterminales sería otra línea de desarrollo, considerablemente mayor. La TUI encaja con la necesidad expresada: mantener el trabajo desde terminal y mejorar la organización.

La experiencia se inspirará en la navegación de ChatGPT. Las primeras conversaciones serán las de Codex. Acceder a historiales de ChatGPT, dots, memoria de la cuenta u otras funciones del producto requiere estudiar interfaces específicas; esas capacidades no forman parte del MVP.

## 2. Primera versión: un organizador que permite conversar

Propuesta de pantalla, con datos ficticios:

```text
+---------------------------+--------------------------------------------------+
| ChatGPT-Cli               | Revisar arquitectura                             |
| Nueva conversación       | Proyecto: ChatGPT-Cli                            |
| Buscar                    |                                                  |
|                           | Tú                                               |
| FIJADOS                   | Propón la estructura inicial.                    |
| > Revisar arquitectura    |                                                  |
|   Configurar equipo       | Asistente                                        |
|                           | Empezaría con una aplicación de terminal...       |
| PROYECTOS                 |                                                  |
| v ChatGPT-Cli             |                                                  |
|   Revisar arquitectura    |                                                  |
|   Diseño de navegación    +--------------------------------------------------+
| > Trabajo                | Escribe tu mensaje...                            |
|                           |                                                  |
| CHATS                     +--------------------------------------------------+
|   Consulta puntual        | Preparado                                        |
+---------------------------+--------------------------------------------------+
| Tab: panel | Ctrl+N: nueva | Ctrl+K: buscar | F1: ayuda | Ctrl+Q: salir          |
+------------------------------------------------------------------------------+
```

Un fijado es un acceso a la misma conversación: puede aparecer también en su proyecto, pero mantiene un solo identificador e historial. La sección Chats reúne las conversaciones sin proyecto. Las archivadas se consultan desde una vista secundaria.

### Flujo básico

1. Abrir la aplicación. Si falta Codex o la sesión no está autenticada, indicar cómo resolverlo y permitir explorar la interfaz de demostración.
2. Elegir un chat existente o crear un proyecto con nombre y carpeta de trabajo opcional.
3. Crear una conversación, escribir y recibir la respuesta en directo.
4. Fijarla, renombrarla o asignarla a un proyecto desde un menú de acciones.
5. Salir y volver a abrir. Encontrar la misma organización y retomar el historial.

El cuadro de entrada soportará pegado de varias líneas y caracteres españoles. Propuesta de controles: Enter envía; Ctrl+J introduce una línea; Tab y Shift+Tab cambian el foco; las flechas navegan por la lista cuando tiene el foco y editan el texto cuando lo tiene el cuadro de entrada. Esc cancela un diálogo y solicita interrumpir el turno cuando corresponde. Los atajos se mostrarán en pantalla y se validarán en los terminales objetivo.

### Incluido en el MVP

| Capacidad | Comportamiento esperado |
| --- | --- |
| Historial | Listado paginado de conversaciones locales accesibles; lectura del historial al abrir una. |
| Conversación | Crear, retomar, enviar texto, ver streaming y solicitar interrupción. Un turno activo por instancia. |
| Organización | Crear y renombrar proyectos, asignar chats, fijar y desfijar. Persistencia local. |
| Búsqueda | Por título, sobre el catálogo indexado; indicar cuándo hay más resultados por cargar. |
| Presentación | Texto con párrafos, listas y bloques de código; scroll y ajuste al ancho. |
| Control del agente | Mostrar solicitudes de aprobación y preguntas, y enviar las respuestas al motor. |
| Recuperación | Conservar borradores y organización; recargar el historial después de una desconexión. |

Archivar se incorporará cuando la conversación y su recuperación funcionen; el borrado definitivo queda para una iteración posterior. La búsqueda por todo el contenido, varias sesiones ejecutándose en paralelo, voz, imágenes, sincronización entre equipos y una terminal de shell integrada se posponen.

## 3. Estrategia de implementación

| Enfoque | Ventajas | Coste o límite | Valoración |
| --- | --- | --- | --- |
| Cliente propio sobre Codex App Server | Permite controlar la interfaz y aprovechar conversaciones y herramientas del motor. | Hay que implementar eventos, aprobaciones y recuperación. | Recomendado para el producto. |
| Lanzador que abre `codex resume` | Conserva la interfaz nativa durante el trabajo. | La barra lateral propia desaparece mientras se usa Codex; mezcla dos interfaces. | Útil como alternativa reducida si la integración se complica. |
| Modificar el código de Codex CLI | Aprovecha su interfaz y controles existentes. | Exige mantener una bifurcación y resolver cambios de upstream. | Evitar inicialmente. |
| Cliente directo de una API de modelos | Control sobre proveedor y conversaciones propias. | Añade autenticación, costes y ejecución de herramientas que ya resuelve Codex. | Posible ampliación. |

La documentación oficial describe App Server como comunicación bidireccional con mensajes JSON por `stdio`, e incluye inicialización, eventos y solicitudes del servidor al cliente. Es un encaje natural para una interfaz propia. [Fuente: protocolo](https://learn.chatgpt.com/docs/app-server#protocol).

## 4. Arquitectura propuesta en Rust

```text
Terminal existente
        |
TUI: Ratatui + Crossterm
        |
Estado de aplicación + acciones
        |                     |
Adaptador de Codex       Almacén local
        |                     |
JSON por stdio             SQLite
        |
codex app-server
```

Un paquete Cargo con módulos `app`, `ui`, `input`, `codex`, `storage` y `config` es suficiente para empezar. El adaptador de Codex tendrá una interfaz pequeña que también permita usar un motor de demostración. La UI recibirá eventos; no conocerá los detalles del protocolo.

| Componente | Tecnología propuesta | Motivo |
| --- | --- | --- |
| Interfaz | Ratatui 0.30.x y Crossterm 0.29.x | Paneles, listas, entrada y redimensionado. La combinación figura en su documentación de compatibilidad. |
| E/S y proceso | Tokio | Leer eventos y gestionar el proceso de Codex sin bloquear la interfaz. |
| Protocolo | Serde y serde_json | Mensajes tipados y tolerancia a campos adicionales. |
| Metadatos | rusqlite con SQLite incorporado en la compilación | Transacciones para proyectos, fijados y estado de UI; sin servicio externo. |
| Directorios | directories | Ubicaciones de configuración y datos apropiadas para cada sistema. |
| Argumentos y errores | clap, thiserror y tracing | Opciones de arranque, diagnóstico y errores con contexto. |

Las versiones son candidatas, no una combinación compilada. En la primera implementación se fijará el toolchain, se resolverán las dependencias y se versionará `Cargo.lock`. [Ratatui/Crossterm](https://ratatui.rs/concepts/backends/#crossterm-version-compatibility), [Tokio](https://docs.rs/tokio/latest/tokio/process/), [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/), [directories](https://docs.rs/directories/latest/directories/struct.ProjectDirs.html).

### Proceso y protocolo

El cliente lanzará `codex app-server --listen stdio://` con argumentos separados y tuberías de entrada, salida y errores. La salida de diagnóstico se leerá aparte para evitar bloquear el proceso o mezclarla con el protocolo. No hará falta un puerto de escucha.

Habrá identificadores de petición, una tabla de respuestas pendientes y un lector continuo de notificaciones. Las solicitudes que Codex envíe al cliente necesitarán respuesta; recibir texto del asistente es solo una parte del trabajo. El detalle de operaciones observado está en [CODEX.md](CODEX.md).

La salida debe restaurar cursor, modo de entrada y pantalla incluso ante un error. Al abandonar un turno activo se ofrecerá esperar o interrumpir; no se prometerá trabajo en segundo plano después de cerrar. La interrupción requiere observar la confirmación del motor. Ante una desconexión, no se reenviará automáticamente el último mensaje: primero se comprobará si el turno llegó a crearse.

Los eventos visuales se agruparán para evitar redibujar por cada fragmento de texto. El historial se cargará por páginas, con límites de memoria. El texto recibido se representará como texto y estilos controlados, filtrando secuencias de control que no deban ejecutarse en el terminal.

## 5. Persistencia y compatibilidad con el historial

Codex será la fuente del historial de mensajes. ChatGPT-Cli guardará únicamente su organización y estado de interfaz en una base propia: proyectos, asociación entre proyecto y chat, fijados, orden, selección y borradores. No se editarán directamente los archivos internos de Codex.

Modelo inicial propuesto:

- `projects`: identificador, nombre, carpeta opcional y posición.
- `chat_metadata`: identificador del motor, identificador de chat, proyecto opcional, fijado y orden. Clave única por motor y chat.
- `drafts`: borrador asociado al chat y fecha de actualización.
- `ui_state`: último chat, proyecto y preferencias de presentación.

SQLite permite actualizar esa organización con transacciones. El estado se escribirá al cambiarlo, no solo al salir. Habrá una versión del esquema y copia acotada antes de migraciones. La pérdida de la base propia afectaría a organización y borradores, no a los mensajes conservados por Codex.

El esquema local de Codex ya expone secciones y fijados. Aun así, se propone que los fijados del MVP sean propios: permite fijar un chat y conservar a la vez su proyecto, y evita modificar la organización de otros clientes. La sincronización con secciones de Codex puede estudiarse después, con un único origen de verdad y reglas de reconciliación.

Asignar una conversación a un proyecto organiza el menú. No moverá archivos ni cambiará silenciosamente su carpeta de ejecución. Al retomar se conservará la carpeta registrada y se mostrará la efectiva. Las conversaciones nuevas usarán la carpeta elegida; sin carpeta de proyecto, se propondrá el directorio desde el que se ha abierto la aplicación. Si falta una carpeta, habrá que resolverla antes de ejecutar herramientas.

Un proyecto agrupará chats en el MVP. Compartir instrucciones o memoria automáticamente entre todos sus chats se diseñará en otra iteración. Así, la agrupación tiene un comportamiento claro desde el principio.

## 6. Autenticación y acciones del agente

La primera integración reutilizará el inicio de sesión gestionado por Codex y consultará su estado por el protocolo. La aplicación no almacenará una segunda copia de sus tokens. El flujo real de autenticación y los modelos disponibles requieren una prueba posterior; no se asume acceso a todo ChatGPT por iniciar sesión en Codex.

Las aprobaciones mostrarán la operación y la carpeta, y permitirán aceptar, rechazar o cancelar según lo admita cada solicitud. Se conservarán las políticas de Codex; la TUI no añadirá autorizaciones permanentes por defecto. Preguntas y solicitudes de permisos tendrán estados explícitos para que el agente no quede aparentemente bloqueado sin explicación. Un tipo de solicitud todavía no compatible se comunicará y se cancelará o rechazará mediante la respuesta prevista por el protocolo.

## 7. Instalación en Linux, macOS y Windows

La aplicación se distribuirá como binarios nativos. Codex se instalará por separado y el arranque comprobará que puede localizarlo y que la versión es compatible. La dependencia externa impide prometer una aplicación totalmente autónoma en esta fase.

| Plataforma objetivo | Artefacto inicial propuesto | Comprobación antes de publicarlo |
| --- | --- | --- |
| Linux x86_64 | Archivo comprimido con ejecutable para GNU/Linux | Instalación, arranque y flujo de conversación en una distribución declarada. |
| macOS Apple Silicon | Archivo comprimido con binario aarch64 | Arranque en Terminal y conversación; evaluar firma y notarización para distribución. |
| macOS Intel | Archivo comprimido con binario x86_64 | Compilación y prueba en equipo o runner compatible. |
| Windows x86_64 | ZIP con `.exe` para MSVC | Arranque nativo en Windows Terminal/PowerShell, sin depender de WSL. |

Linux ARM64 y Windows ARM64 son extensiones previstas; necesitan comprobar también la disponibilidad de Codex en esos destinos. Las versiones mínimas de sistema y glibc se fijarán después de probar los artefactos, no solo por compilar para un target.

En la primera distribución bastan descarga y copia al directorio de ejecutables del usuario. Después se pueden generar instaladores de shell y PowerShell mediante `dist` (antes cargo-dist), y estudiar Homebrew, Scoop o paquetes Linux. La herramienta permite producir artefactos e instaladores y automatizar releases. [Fuente: dist](https://axodotdev.github.io/cargo-dist/).

El desarrollo tendrá CI nativa en los tres sistemas para formato, análisis, pruebas y compilación. Los tests no interactivos se completarán con pruebas reales de teclado, pegado, redimensionado y recuperación del terminal. La configuración de CI y la publicación remota aún no se han creado.

## 8. Incertidumbres que hay que resolver con un prototipo

| Incertidumbre | Cómo resolverla |
| --- | --- |
| Operaciones disponibles frente a funcionamiento real | Inicializar App Server y completar una conversación controlada. |
| Visibilidad del historial entre clientes | Listar y retomar chats de CLI y de la nueva TUI, con fuentes incluidas explícitamente. |
| Compatibilidad del protocolo | Fijar una versión de Codex inicialmente probada y dar un error claro para versiones incompatibles. |
| Uso simultáneo del mismo chat en dos clientes | Evitar escritura concurrente en el MVP; comprobar estados y comportamiento de error. |
| Entrada y salida entre sistemas | Probar Unicode, rutas con espacios, pegado multilínea, Ctrl+C y restauración en cada sistema. |
| Ligereza real | Medir arranque, consumo en reposo y navegación por 1.000 entradas sintéticas; separar el proceso UI del motor. |

No se han medido todavía tiempos, memoria ni tamaño de binario. La mejora de agilidad buscada corresponde a la interfaz; no implica acelerar las respuestas del modelo.

## 9. Recomendación

Empezar por una entrega visible y pequeña: barra lateral, datos de demostración, proyectos y fijados persistentes. La siguiente debe completar el ciclo real con Codex, incluida una interrupción y una aprobación. Una vez que se pueda trabajar y recuperar el estado con confianza, preparar los artefactos para los tres sistemas. Los criterios concretos están en [ROADMAP.md](ROADMAP.md).
