# ChatGPT-Cli

Aplicación de terminal en Rust para trabajar con IA y organizar conversaciones en fijados, chats y proyectos. El objetivo es conservar la agilidad de trabajar desde la terminal con una navegación persistente y manejable por teclado.

**Estado: proyecto creado y estudio inicial preparado. Todavía no hay una aplicación ejecutable ni un paquete Cargo.** Las decisiones siguientes son propuestas para la primera iteración.

## Primera versión propuesta

Una TUI que se abre dentro de tu terminal habitual mediante el futuro comando `chatgpt-cli`. Tendrá barra lateral, conversación central y un cuadro de entrada. Usará Codex como motor y guardará localmente la organización del usuario.

La primera versión permitirá:

- Ver y retomar conversaciones de Codex accesibles desde el equipo.
- Crear conversaciones y proyectos, fijar chats y buscar por título.
- Recibir respuestas en directo e interrumpir una respuesta.
- Mostrar las preguntas y aprobaciones que solicite Codex.
- Conservar proyectos, fijados y posición de la interfaz al reiniciar.

Los sistemas objetivo son Linux, macOS y Windows. La distribución prevista es un ejecutable nativo para cada plataforma; el usuario final no necesitará Rust. Codex será una dependencia externa en esta primera etapa.

## Documentación

- [Estudio y propuesta de MVP](docs/ESTUDIO.md): experiencia, alcance, arquitectura y distribución.
- [Comprobación de Codex](docs/CODEX.md): capacidades observadas y límites de la investigación.
- [Hoja de ruta](docs/ROADMAP.md): entregas pequeñas y criterios para dar cada una por terminada.
- [Plan y punto de recuperación](PLAN.md): seguimiento del trabajo.
- [Evidencia del protocolo](docs/evidence/codex-0.174.0.json): resumen generado a partir del Codex instalado, sin conversaciones ni credenciales.

## Siguiente iteración recomendada

Construir primero la navegación con datos de demostración y persistencia local: crear un proyecto, fijar una conversación, cerrar y comprobar que la organización se conserva. Después conectar el mismo flujo con una conversación real de Codex, incluyendo cancelación y aprobaciones.

La propuesta se apoya en [Ratatui y Crossterm](https://ratatui.rs/concepts/backends/) para la interfaz y en [Codex App Server](https://learn.chatgpt.com/docs/app-server) para la comunicación con el motor. La evidencia actual valida la existencia de las operaciones del protocolo, no una integración funcional ni la compatibilidad ya probada en los tres sistemas.
