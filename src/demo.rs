use crate::app::Message;

pub fn transcript(demo: Option<i64>) -> &'static [Message<'static>] {
    match demo {
        Some(1) => &[
            Message::User("Propón una estructura inicial."),
            Message::Assistant(
                "Empezaría con una aplicación de terminal y una base local para organizar los chats.",
            ),
        ],
        Some(2) => &[
            Message::User("¿Cómo ordenamos la barra lateral?"),
            Message::Assistant(
                "Arriba los fijados, después los proyectos y al final los chats sin proyecto.",
            ),
        ],
        Some(3) => &[
            Message::User("¿Qué puedo probar aquí?"),
            Message::Assistant(
                "Crea un chat, fíjalo y guarda un borrador. Al volver, lo encontrarás en el mismo sitio.",
            ),
        ],
        _ => &[],
    }
}
