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

El acceso a funcionalidades de ChatGPT como dots, memoria o su historial se estudiará como integración independiente cuando haya interfaces adecuadas. No se incluye implícitamente al añadir un nuevo modelo.

## Comprobaciones al implementar

Comprobaciones del paquete:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Las pruebas con más valor serán persistencia y recuperación, correspondencia entre eventos y chats, errores del protocolo, solicitudes de permiso y restauración del terminal. Ratatui ofrece un backend de pruebas para validar estados de pantalla sin depender de una terminal real; se usará cuando aporte una comprobación útil. [Fuente](https://ratatui.rs/concepts/backends/).
