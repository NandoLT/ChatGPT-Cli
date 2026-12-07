# Comprobación de la integración con Codex

Fecha: 7 de diciembre de 2026. Entorno observado: Linux, Codex CLI `0.174.0`.

## Resultado

La versión instalada permite generar esquemas que incluyen las operaciones necesarias para un cliente de conversaciones con organización. Se ha comprobado su presencia sin iniciar un servidor, leer conversaciones ni ejecutar un turno del modelo.

Esto valida la base del diseño, pero no demuestra todavía que la integración funcione en ejecución. La prueba real forma parte de la entrega 2 de [ROADMAP.md](ROADMAP.md).

## Procedimiento realizado

1. Consultar `codex --version`, `codex features list` y la ayuda de App Server.
2. Generar los esquemas en un directorio temporal, primero sin opciones experimentales y después incluyéndolas.
3. Examinar los tipos de peticiones, notificaciones y respuestas, y los parámetros de listado y recuperación.
4. Guardar un resumen de presencia de métodos y hashes de esquemas en [la evidencia JSON](evidence/codex-0.174.0.json).

Comandos reproducibles; sustituir las rutas de ejemplo por directorios temporales nuevos:

```sh
codex --version
codex app-server --help
codex app-server generate-json-schema --out /tmp/chatgpt-cli-schema-stable
codex app-server generate-json-schema --out /tmp/chatgpt-cli-schema-experimental --experimental
```

En Windows deben usarse rutas temporales de Windows. Los directorios completos de esquemas no se versionan: pueden regenerarse con el ejecutable correspondiente. El resumen versionado no contiene conversaciones, rutas de proyectos personales, tokens ni configuración de cuenta.

## Capacidades observadas

| Necesidad | Operaciones presentes sin `--experimental` |
| --- | --- |
| Inicialización y cuenta | `initialize`, `account/read`, `account/login/start`. |
| Modelos | `model/list`. |
| Catálogo e historial | `thread/list`, `thread/read`, `thread/turns/list`, `thread/items/list`. |
| Nueva conversación y continuación | `thread/start`, `thread/resume`. |
| Nombre y archivo | `thread/name/set`, `thread/archive`, `thread/unarchive`. |
| Organización del motor | `threadSection/create`, `threadSection/list`, `threadSection/update`, `threadSection/delete`, `thread/section/move`. |
| Envío e interrupción | `turn/start`, `turn/interrupt`. |

Se generaron 332 archivos JSON sin `--experimental` y 487 incluyéndolo. Que un método aparezca en la generación sin esa opción no equivale a una garantía de estabilidad de todo App Server ni a soporte de un servidor concreto.

### Detalles que afectan al diseño

- El listado tiene paginación, filtro de título, filtro de carpeta, fuentes y sección. El filtro por carpeta coincide con la ruta exacta: no se debe asumir que agrega subcarpetas.
- Omitir las fuentes aplica el comportamiento por defecto de fuentes interactivas. El cliente deberá incluir expresamente sus conversaciones `appServer`, además de `cli` y las otras fuentes que decida mostrar, y probarlo con conversaciones creadas por ambos clientes.
- Recuperar un chat admite una carpeta opcional. En el MVP se propone conservar la registrada; cambiar la agrupación del menú no enviará una carpeta nueva.
- Se detectaron métodos de búsqueda avanzada como `thread/search` únicamente en la generación experimental. La búsqueda inicial por título evita depender de ellos.
- El envío requiere `threadId` e `input`; la interrupción requiere `threadId` y `turnId`. Se conservarán ambos para asociar eventos y acciones al turno correcto.

## Aprobaciones y preguntas

El esquema incluye solicitudes iniciadas por el servidor para comandos, cambios de archivos, permisos y preguntas del agente. También incluye solicitudes de MCP y formas antiguas de aprobación. Se deberá responder por el identificador de solicitud, mantener el contexto de conversación y representar el resultado observado.

Antes de habilitar una conversación real, el cliente tendrá que manejar las solicitudes admitidas, o rechazarlas/cancelarlas de forma explícita con la respuesta de su esquema. La UI no puede dejar de leer eventos mientras espera una respuesta del usuario.

Estas conclusiones proceden de `ServerRequest.json` y tipos relacionados generados localmente. La documentación oficial también explica el flujo bidireccional de [aprobaciones](https://learn.chatgpt.com/docs/app-server#approvals).

## Alcance de las comprobaciones

| Comprobación | Resultado observado |
| --- | --- |
| Versión de Codex | `codex-cli 0.174.0`. |
| Interfaz existente | `tui_workspace` aparece activada. |
| Generación de esquemas | Ambas variantes terminaron con código 0. |
| Presencia de operaciones seleccionadas | Las 20 comprobadas aparecen sin `--experimental`. |
| Aviso del ejecutable | Avisó de que no podía crear alias de PATH por el sistema de archivos de solo lectura; la generación terminó correctamente. |
| Rust y Cargo | `rustc` y `cargo` no están disponibles en `PATH`. |
| Servidor y sesión real | No probados. |
| Compilación y terminales en los tres sistemas | No probados. |

## Primera prueba real propuesta

En un directorio de prueba, inicializar el servidor, consultar cuenta y modelos, listar el catálogo, crear un chat y enviar una petición breve. Después cerrar y retomar el mismo chat; probar una pregunta, una aprobación rechazada y una interrupción. Evitar el uso concurrente del mismo chat desde otro cliente durante esta comprobación.

El historial completo no debe copiarse a la base de ChatGPT-Cli para organizarlo. Basta con los identificadores del motor y los metadatos de interfaz. Esto mantiene separadas la recuperación de mensajes y la organización del menú.

## Referencias

- [Codex App Server](https://learn.chatgpt.com/docs/app-server): documentación del protocolo; los esquemas se generan para la versión del ejecutable utilizada.
- [Evidencia local](evidence/codex-0.174.0.json): resumen verificable de esta investigación, con sus límites.
