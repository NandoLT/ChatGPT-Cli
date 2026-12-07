# Plan de ChatGPT-Cli

## Objetivo y alcance autorizado

Crear el proyecto y estudiar una aplicación de terminal escrita en Rust, instalable en Linux, macOS y Windows, con conversaciones organizadas en fijados y proyectos. En esta entrega se propone la primera versión; la aplicación se implementará en una iteración posterior.

## Criterios de aceptación de esta entrega

- Proyecto local independiente llamado `ChatGPT-Cli`.
- Propuesta concreta de una primera versión pequeña y utilizable.
- Estudio de interfaz, integración con Codex, persistencia y distribución para los tres sistemas.
- Separación entre hechos comprobados, decisiones propuestas y cuestiones pendientes.
- Fuentes primarias y comprobación del protocolo de Codex instalado, cuando sea viable sin modificar sesiones.
- Próximos pasos y comprobaciones de aceptación de la futura implementación.

## Pasos

1. [x] Revisar instrucciones, carpeta de trabajo y herramientas disponibles.
2. [x] Crear el repositorio local y registrar el estudio.
3. [x] Contrastar tecnologías Rust y protocolo de Codex con fuentes primarias.
4. [x] Redactar propuesta de MVP, arquitectura y distribución.
5. [x] Revisar coherencia, referencias y resultados observados.

## Punto de recuperación

El proyecto se encuentra en `~/Projects/ChatGPT-Cli`. El [README](README.md) explica cómo ejecutar la demostración y la [hoja de ruta](docs/ROADMAP.md) indica qué se ha verificado. El siguiente paso es conectar el flujo a Codex App Server en un directorio de prueba; sigue pendiente comprobar la TUI en macOS y Windows.

## Registro

### 2026-12-07 — Inicio

- La carpeta del proyecto no existía y no se han encontrado instrucciones `AGENTS.md` en los directorios antecesores consultados. Se aplican las instrucciones facilitadas por el usuario en la conversación.
- `~/Work` no es un repositorio Git operativo; su entrada `.git` no permite tratarlo como tal.
- Codex CLI instalado: `0.174.0`; interfaz `tui_workspace` activada.
- `rustc` y `cargo` no están disponibles en `PATH`. La compilación queda fuera de lo comprobable en esta entrega documental.
- Siguiente paso: inicializar el repositorio y contrastar el protocolo y las dependencias propuestas.

### 2026-12-07 — Estudio redactado

- Inicializado un repositorio Git independiente con rama inicial `main`. No se ha creado un remoto ni se han hecho commits.
- Documentados el MVP, la arquitectura Rust, la persistencia, la integración y los artefactos propuestos para Linux, macOS y Windows.
- Generados los esquemas de Codex 0.174.0 en un directorio temporal: 332 archivos sin opciones experimentales y 487 incluyéndolas; ambas ejecuciones terminaron con código 0.
- Las 20 operaciones seleccionadas para el cliente aparecen en el esquema sin `--experimental`. Se guardó un resumen sin datos personales en `docs/evidence/codex-0.174.0.json`.
- No se ha inicializado un servidor, accedido a conversaciones ni ejecutado peticiones de modelo. La evidencia es de esquema, no de integración funcional.
- Siguiente paso: revisar enlaces locales, coherencia documental y evidencia; después, presentar la propuesta de primera iteración al usuario.

### 2026-12-07 — Verificación y cierre de la entrega documental

- Revisados los 6 archivos Markdown y 10 enlaces locales: todos los destinos existen y los bloques de código están cerrados.
- Comprobados los espacios y finales de línea con `git diff --no-index --check`: sin incidencias.
- Validado el JSON de evidencia y la presencia de las 20 operaciones seleccionadas.
- Comprobado que el repositorio está en `main` y contiene únicamente los archivos nuevos de esta entrega, todavía sin commits.
- Pendiente para la implementación: disponer del toolchain Rust, crear el paquete Cargo, probar una sesión real y verificar los tres sistemas. No se ha compilado ni instalado ninguna aplicación.
- Siguiente paso recomendado: entrega 1 de `docs/ROADMAP.md`, una TUI con datos de demostración y organización persistente. El punto de entrada para retomar es `README.md`.

### 2026-12-07 — Traslado solicitado

- Proyecto trasladado de `~/Work/ChatGPT-Cli` a `~/Projects/ChatGPT-Cli`.
- Comprobadas las sumas SHA-256 de los 26 archivos, incluido el repositorio Git, antes de actualizar este registro: sin diferencias.
- Actualizada la ruta del punto de recuperación. El resto del contenido se conserva.

### 2026-12-07 — Preparación de la publicación pública

- El usuario ha solicitado crear y publicar `NandoLT/ChatGPT-Cli` como repositorio público.
- Confirmada la cuenta `NandoLT` mediante GitHub y comprobado que el repositorio todavía no existe.
- Revisados los archivos previstos para publicación y sustituidas las rutas personales absolutas por rutas relativas al directorio del usuario.
- Alcance: documentos y evidencia del estudio; sin código de aplicación, credenciales ni historiales de conversaciones.
- Se usará el correo noreply de GitHub para el primer commit, sin modificar la identidad global de Git.
- Secuencia: crear commit inicial, crear repositorio público, configurar `origin`, subir `main` y verificar visibilidad y correspondencia del commit remoto.
- Criterios de aceptación: repositorio público accesible en la cuenta correcta, rama `main` publicada, seguimiento `origin/main` y árbol local limpio.
- Punto de recuperación: el commit inicial conserva toda la base; cualquier error de publicación se resolverá consultando el remoto antes de repetir operaciones.

### 2026-12-07 — Repositorio público publicado

- Creado y publicado [NandoLT/ChatGPT-Cli](https://github.com/NandoLT/ChatGPT-Cli).
- Verificada mediante GitHub la visibilidad `PUBLIC` y la rama predeterminada `main`.
- Configurado `origin` y el seguimiento de `origin/main`; comprobado que el primer commit remoto coincide con el local.
- La base publicada contiene los ocho archivos del estudio. Se conserva el estado de aplicación pendiente de implementar.
- Siguiente paso: entrega 1 de `docs/ROADMAP.md`, empezando por el toolchain Rust y la TUI con organización persistente.

### 2026-12-07 — Inicio de la entrega 1

- Base de trabajo: `main`, commit `59cbe05`, con el árbol limpio.
- Implementar un paquete Cargo con navegación de demostración, proyectos, fijados, búsqueda, selección y borradores en SQLite.
- Comprobar la persistencia al reiniciar, los errores de escritura, el acceso concurrente y la restauración de la terminal con directorios de prueba. Registrar por separado las plataformas verificadas.

### 2026-12-07 — Demostración verificada en Linux

- Creado el paquete `chatgpt-cli` con Rust `1.95.0`, dependencias fijadas en `Cargo.lock` y SQLite incorporado. El toolchain se instaló en un directorio temporal, sin cambiar el `PATH` global ni la configuración del shell.
- Implementadas navegación por teclado, creación de chats y proyectos, renombrado, asignación, fijados, búsqueda por título y guardado de selección y borradores. La demostración no arranca Codex.
- En Linux x86_64 pasaron `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (4 pruebas), `cargo build --locked` y `cargo build --release --locked`.
- En una terminal tmux con datos temporales se crearon dos proyectos y tres chats, se recuperaron selección y borrador tras reiniciar, y se verificaron los dos accesos al mismo chat, la escritura desde dos instancias, un fallo recuperable de SQLite, el redimensionado y la restauración del terminal.
- Pendientes: verificación nativa en macOS y Windows, CI multiplataforma e integración real con Codex.
