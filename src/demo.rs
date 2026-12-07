pub fn transcript(demo: Option<i64>) -> &'static str {
    match demo {
        Some(1) => {
            "Tú\nPropón una estructura inicial.\n\nAsistente\nEmpezaría con una aplicación de terminal y una base local para organizar los chats."
        }
        Some(2) => {
            "Tú\n¿Cómo ordenamos la barra lateral?\n\nAsistente\nArriba los fijados, después los proyectos y al final los chats sin proyecto."
        }
        Some(3) => {
            "Tú\n¿Qué puedo probar aquí?\n\nAsistente\nCrea un chat, fíjalo y guarda un borrador. Al volver, lo encontrarás en el mismo sitio."
        }
        _ => "Todavía no hay mensajes. Puedes guardar un borrador en este chat de demostración.",
    }
}
