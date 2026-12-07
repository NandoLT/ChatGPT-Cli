# ChatGPT-Cli

Aplicación de terminal en Rust para trabajar con IA y organizar conversaciones en fijados, chats y proyectos. El objetivo es conservar la agilidad de trabajar desde la terminal con una navegación persistente y manejable por teclado.

**Estado: TUI de demostración operativa y verificada en Linux x86_64.** La integración con Codex y las comprobaciones en macOS y Windows están pendientes.

## Probar la demostración

Desde el repositorio, con Rustup y un compilador de C disponible para compilar SQLite:

```sh
cargo run --locked
```

Se abre en tu terminal con tres chats de ejemplo. Puedes crear chats y proyectos, agruparlos, fijarlos y guardar borradores. Todo se guarda en `demo.sqlite3` en el directorio de datos de la aplicación. Para probar con datos separados, indica otro directorio: `cargo run --locked -- --data-dir .local/demo`.

| Teclas | Acción |
| --- | --- |
| `↑` / `↓`, `Enter` | Moverte por la barra lateral y abrir el chat señalado |
| `Tab` | Cambiar entre la barra lateral y el borrador (también alterna los paneles en terminales estrechas) |
| `Ctrl+N`, `Ctrl+P` | Crear un chat o un proyecto, respectivamente |
| `Ctrl+R` | Renombrar el proyecto señalado en la barra lateral |
| `Ctrl+F`, `Ctrl+G` | Fijar, desfijar o asignar el chat abierto |
| `Ctrl+K`, `Esc` | Buscar por título y limpiar el filtro |
| `F1`, `Ctrl+Q` | Mostrar los atajos y salir, respectivamente |

En el borrador, `Enter` añade una línea. Al reiniciar se recuperan el chat abierto, su borrador y la organización. Si abres dos instancias con la misma base, cada una mantiene su propia vista hasta que la reabras. Si ambas editan el mismo borrador, prevalece la última escritura confirmada.

La demostración funciona sin credenciales: los ejemplos son ficticios y no se envían mensajes. Los sistemas objetivo son Linux, macOS y Windows, mediante ejecutables nativos.

## Documentación

- [Estudio y propuesta de MVP](docs/ESTUDIO.md): experiencia, alcance, arquitectura y distribución.
- [Comprobación de Codex](docs/CODEX.md): capacidades observadas y límites de la investigación.
- [Hoja de ruta](docs/ROADMAP.md): entregas pequeñas y criterios para dar cada una por terminada.
- [Plan y punto de recuperación](PLAN.md): seguimiento del trabajo.
- [Evidencia del protocolo](docs/evidence/codex-0.174.0.json): resumen generado a partir del Codex instalado, sin conversaciones ni credenciales.

## Siguiente iteración

Conectar la TUI a [Codex App Server](https://learn.chatgpt.com/docs/app-server) para retomar una conversación real, responder a preguntas y aprobaciones e interrumpir un turno. La [hoja de ruta](docs/ROADMAP.md) recoge también la validación y distribución en los tres sistemas.
