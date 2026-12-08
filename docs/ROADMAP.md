# Hoja de ruta

Las fases son propuestas. Las casillas de implementación permanecen pendientes hasta observar su resultado. No hay fechas estimadas todavía: la integración real y el entorno de compilación deben validarse primero.

## Entrega 0 — Proyecto y estudio

- [x] Crear repositorio local `ChatGPT-Cli`.
- [x] Documentar idea de producto, MVP y arquitectura Rust.
- [x] Contrastar bibliotecas y distribución multiplataforma.
- [x] Generar y examinar esquemas de Codex CLI 0.174.0.
- [x] Revisión final de enlaces, coherencia y estado real de la entrega.

Salida: documentos revisables; todavía no hay una aplicación instalable.

## Entrega 1 — Navegación con persistencia

Paquete Cargo con Rust `1.95.0`, Ratatui, Crossterm y SQLite incorporado en la compilación. La demostración presenta conversaciones ficticias y funciona sin credenciales.

- [x] Barra lateral con Fijados, Proyectos y Chats.
- [x] Crear y renombrar proyectos; crear, fijar, desfijar y asignar conversaciones de demostración.
- [x] Cambiar foco, seleccionar y buscar por título usando el teclado.
- [x] Guardar organización, selección y borrador en datos propios.
- [x] Adaptar la vista a terminales estrechas y restaurar el terminal al salir (verificado en Linux).
- [x] Compilar y ejecutar la demostración en Linux x86_64.
- [ ] Repetir el flujo en macOS y Windows y automatizar la matriz multiplataforma en CI.

Aceptación: crear dos proyectos y tres chats, fijar uno de ellos, cerrar y reabrir. La organización y el borrador se conservan; el fijado y su entrada de proyecto abren el mismo chat. Abrir dos instancias no corrompe los metadatos. Un fallo de almacenamiento se comunica sin fingir que se guardó.

Resultado observado en Linux x86_64 con tmux: flujo de aceptación superado con el binario optimizado y una base temporal, incluido pegado multilínea con Unicode, redimensionado entre 108×27 y 42×12 en ambos sentidos, bloqueo de escritura y reintento, y recuperación del modo de terminal tras `Ctrl+Q` y `Ctrl+C`. Las dos instancias pudieron escribir campos distintos en la misma base; `PRAGMA integrity_check` devolvió `ok`.

## Entrega 2 — Conversación real con Codex

Implementar el adaptador de protocolo y completar un único turno activo por instancia. Verificar primero con esquemas y un servidor simulado; después, con Codex real en un directorio de prueba.

- [ ] Detectar el ejecutable y comprobar la versión; consultar el estado de autenticación.
- [ ] Inicializar el proceso por stdio y separar respuestas, notificaciones y solicitudes del servidor.
- [ ] Listar conversaciones paginadas, con fuentes de CLI y del cliente propio.
- [ ] Leer y retomar historial; crear conversación y enviar un mensaje.
- [ ] Mostrar streaming, errores, preguntas y solicitudes de aprobación.
- [ ] Interrumpir un turno y comprobar su estado final.
- [ ] Refrescar después de una desconexión sin duplicar automáticamente un mensaje.
- [ ] Mantener la organización al incorporar conversaciones reales.

Aceptación: completar un chat real, reiniciar la aplicación y continuar el mismo historial. Mostrar y responder una pregunta, rechazar una acción que requiera aprobación y comprobar que no se ejecuta. Solicitar una interrupción y observar su resultado. El cierre devuelve una terminal utilizable. Las pruebas reales no escribirán en proyectos personales.

## Entrega 3 — Versión básica instalable

- [ ] Añadir archivo y restauración de conversaciones.
- [ ] Revisar navegación con historial largo, Unicode y pegado multilínea.
- [ ] Automatizar builds de los targets declarados y conservar `Cargo.lock`.
- [ ] Empaquetar ejecutables con versión, documentación y sumas de comprobación.
- [ ] Validar instalación y desinstalación en un directorio de usuario de cada sistema.
- [ ] Documentar instalación separada de Codex, versiones compatibles y terminales probados.
- [ ] Registrar límites de soporte, consumo observado y fallos conocidos.

Aceptación: instalar sin toolchain Rust en Linux, macOS y Windows, y ejecutar el mismo flujo de crear, fijar, conversar, reiniciar y retomar. No declarar un target publicado como probado solo porque haya compilado. La publicación remota se realizará cuando se solicite; esta hoja no crea repositorios ni releases externos.

## Iteraciones posteriores

La prioridad se decidirá a partir del uso diario:

- Búsqueda dentro de los mensajes e indexación incremental.
- Varias conversaciones trabajando a la vez y estados de atención.
- Instrucciones de proyecto y fuentes compartidas, con alcance visible.
- Exportación Markdown y copia de bloques de código.
- Configuración de atajos, colores y comportamiento de la barra lateral.
- Reconciliación opcional con las secciones y fijados del motor.
- Otros motores y proveedores, manteniendo separados autenticación e historiales.
- Soporte adicional para arquitecturas ARM64 e instaladores de gestores de paquetes.

[Codex App Server](https://developers.openai.com/codex/app-server#authentication-modes) puede usar el inicio de sesión con ChatGPT gestionado por Codex; su catálogo corresponde a conversaciones de Codex. La [API de conversaciones de OpenAI](https://platform.openai.com/docs/api-reference/conversations) gestiona conversaciones de la API y tiene [facturación separada](https://help.openai.com/en/articles/9039756-managing-billing-for-chatgpt-and-api).

El historial de chatgpt.com se puede consultar desde una [exportación oficial](https://help.openai.com/en/articles/7260999-how-do-i-export-my-chatgpt-history-and-data). La TUI recuerda la ruta del ZIP o JSON elegido tras una lectura correcta, lo carga al arrancar y permite actualizarlo con `Ctrl+S` o elegir otra ruta con `Ctrl+O`. Esta lectura muestra el texto de la rama activa, con un límite de 256 MiB de JSON, y no descarga ni sincroniza datos con chatgpt.com.

**Requisito de sincronización automática del historial personal:** leer el historial de chatgpt.com al arrancar y bajo demanda sin pedir al usuario que exporte un archivo. Pendiente de una interfaz oficial: la [app de escritorio](https://developers.openai.com/codex/linux/linux-app) tiene un lanzador, pero no se ha encontrado un comando público para solicitar o descargar esa exportación. La exportación del historial es asíncrona y el procedimiento documentado requiere confirmación y un enlace de descarga. El importador actual solo cubre la consulta de archivos existentes.

[Sign in with ChatGPT](https://developers.openai.com/siwc/token-sharing-open-source) permite a aplicaciones locales de código abierto solicitar el uso del plan para peticiones compatibles. Es una opción de autenticación para conversaciones nuevas del CLI; OpenAI indica expresamente que no da acceso a las conversaciones ni al contexto de la cuenta.

Revisión de herramientas comunitarias (código y documentación, sin iniciar sesión):

| Herramienta | Salida y límites observados |
| --- | --- |
| [brianjlacy/export-chatgpt](https://github.com/brianjlacy/export-chatgpt) (`4cfc3f235a`) | Un JSON por chat, índice general y de proyectos, e índices de chats por proyecto. Conserva el progreso de descarga, pero si caduca la sesión requiere credenciales nuevas. |
| [netr0m/chatgpt-exporter](https://github.com/netr0m/chatgpt-exporter) (`46e7562a0c`) | Un JSON por chat, carpetas por proyecto y `projects.json`. Escribe los chats usando el título como nombre de archivo. |

El lector actual espera una lista de conversaciones en un JSON o dentro de un ZIP. Para admitir estos formatos, conviene probar primero con archivos sintéticos y usar los identificadores de chat y proyecto de los índices cuando estén disponibles. No se ha comprobado que los índices conserven los fijados. Ambos exportadores dependen de interfaces privadas y de credenciales de la sesión web; la revisión no demuestra que funcionen con una cuenta real ni que puedan operar sin intervención cuando caduque la sesión.

## Comprobaciones al implementar

Comprobaciones del paquete:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Las pruebas con más valor serán persistencia y recuperación, correspondencia entre eventos y chats, errores del protocolo, solicitudes de permiso y restauración del terminal. Ratatui ofrece un backend de pruebas para validar estados de pantalla sin depender de una terminal real; se usará cuando aporte una comprobación útil. [Fuente](https://ratatui.rs/concepts/backends/).
