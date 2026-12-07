# Instrucciones del proyecto

- Responder y documentar en español de España, con tuteo. Conservar los identificadores del código y del protocolo en su idioma original.
- El producto se desarrolla en Rust y debe funcionar en Linux, macOS y Windows. Es una TUI dentro de una terminal existente.
- Consultar `PLAN.md` y `docs/ROADMAP.md` antes de implementar. Actualizar el seguimiento al completar una entrega o descubrir una limitación relevante.
- Existe una TUI de demostración con persistencia local. La integración con Codex y la distribución multiplataforma siguen pendientes; no presentar propuestas o esquemas como funcionalidad implementada.
- Conservar el historial de Codex mediante su protocolo; no editar directamente sus bases de datos, registros JSONL ni credenciales.
- Mantener la organización propia y los datos de pruebas separados del estado real del usuario. Usar directorios temporales para las pruebas de persistencia.
- En la primera implementación, usar un paquete Cargo con módulos; introducir crates internos solo cuando la complejidad lo justifique.
- Cuando exista código, comprobar formato con `cargo fmt --check`, análisis con `cargo clippy --all-targets -- -D warnings` y las pruebas pertinentes con `cargo test`. Validar también la interacción real de terminal cuando cambien foco, entrada, salida o recuperación.
- No afirmar soporte de una plataforma hasta compilar y comprobar su flujo básico en ella. Registrar qué sistemas se han probado.
