use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::File,
    io::{self, BufReader, Read},
    path::Path,
};

use serde::Deserialize;
use serde_json::Value;
use zip::ZipArchive;

use crate::app::Message;

const MAX_JSON_BYTES: u64 = 256 * 1024 * 1024;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct ExportChat {
    pub id: String,
    pub title: String,
    pub messages: Vec<(bool, String)>,
    updated: f64,
}

impl ExportChat {
    pub fn transcript(&self) -> impl Iterator<Item = Message<'_>> {
        self.messages.iter().map(|(user, text)| {
            if *user {
                Message::User(text)
            } else {
                Message::Assistant(text)
            }
        })
    }
}

#[derive(Deserialize)]
struct Conversation {
    id: Option<String>,
    conversation_id: Option<String>,
    title: Option<String>,
    current_node: Option<String>,
    update_time: Option<f64>,
    create_time: Option<f64>,
    mapping: HashMap<String, Node>,
}

#[derive(Deserialize)]
struct Node {
    parent: Option<String>,
    message: Option<ExportMessage>,
}

#[derive(Deserialize)]
struct ExportMessage {
    author: Author,
    content: Content,
    recipient: Option<String>,
    channel: Option<String>,
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
struct Author {
    role: String,
}

#[derive(Deserialize)]
struct Content {
    content_type: String,
    parts: Option<Vec<Value>>,
}

#[derive(Deserialize)]
struct Metadata {
    #[serde(default)]
    is_visually_hidden_from_conversation: bool,
}

pub fn read(path: &Path) -> Result<Vec<ExportChat>> {
    if !path.metadata()?.is_file() {
        return Err(io::Error::other("indica un archivo ZIP o JSON local").into());
    }
    let file = File::open(path)?;
    let mut remaining = MAX_JSON_BYTES;
    let mut chats = HashMap::new();
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    {
        let mut archive = ZipArchive::new(BufReader::new(file))?;
        let mut found = false;
        for index in 0..archive.len() {
            if !archive
                .name_for_index(index)
                .is_some_and(is_conversations_file)
            {
                continue;
            }
            let entry = archive.by_index(index)?;
            if entry.is_file() {
                found = true;
                let size = entry.size();
                read_json(entry, size, &mut remaining, &mut chats)?;
            }
        }
        if !found {
            return Err(io::Error::other("el ZIP no contiene archivos de conversaciones").into());
        }
    } else {
        let size = file.metadata()?.len();
        read_json(file, size, &mut remaining, &mut chats)?;
    }
    let mut chats: Vec<_> = chats.into_values().collect();
    chats.sort_by(|first, second| {
        second
            .updated
            .total_cmp(&first.updated)
            .then(first.id.cmp(&second.id))
    });
    Ok(chats)
}

fn is_conversations_file(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
    name == "conversations.json"
        || name
            .strip_prefix("conversations-")
            .and_then(|part| part.strip_suffix(".json"))
            .is_some_and(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

fn read_json(
    reader: impl Read,
    size: u64,
    remaining: &mut u64,
    chats: &mut HashMap<String, ExportChat>,
) -> Result<()> {
    if size > *remaining {
        return Err(io::Error::other("los archivos de conversaciones superan 256 MiB").into());
    }
    let mut bytes = Vec::new();
    reader.take(size + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != size {
        return Err(io::Error::other("el archivo ha cambiado o su tamaño no coincide").into());
    }
    *remaining -= size;
    for conversation in serde_json::from_slice::<Vec<Conversation>>(&bytes)? {
        let chat = conversation.into_chat()?;
        if chats
            .get(&chat.id)
            .is_none_or(|old| chat.updated >= old.updated)
        {
            chats.insert(chat.id.clone(), chat);
        }
    }
    Ok(())
}

impl Conversation {
    fn into_chat(self) -> Result<ExportChat> {
        let id = self
            .conversation_id
            .or(self.id)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| io::Error::other("una conversación no tiene identificador"))?;
        let title = clean_text(self.title.as_deref().unwrap_or_default())
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let mut messages = Vec::new();
        let mut visited = HashSet::new();
        let mut current = self.current_node.as_deref();
        while let Some(key) = current {
            if !visited.insert(key) {
                return Err(io::Error::other("hay un ciclo en el historial exportado").into());
            }
            let node = self
                .mapping
                .get(key)
                .ok_or_else(|| io::Error::other("falta un mensaje en el historial exportado"))?;
            if let Some(message) = node.message.as_ref().and_then(ExportMessage::visible_text) {
                messages.push(message);
            }
            current = node.parent.as_deref();
        }
        messages.reverse();
        Ok(ExportChat {
            id,
            title: if title.is_empty() {
                "Chat sin título".into()
            } else {
                title
            },
            messages,
            updated: self.update_time.or(self.create_time).unwrap_or_default(),
        })
    }
}

impl ExportMessage {
    fn visible_text(&self) -> Option<(bool, String)> {
        let user = match self.author.role.as_str() {
            "user" => true,
            "assistant" => false,
            _ => return None,
        };
        if self
            .recipient
            .as_deref()
            .is_some_and(|recipient| recipient != "all")
            || self.channel.as_deref() == Some("analysis")
            || self
                .metadata
                .as_ref()
                .is_some_and(|data| data.is_visually_hidden_from_conversation)
            || !matches!(
                self.content.content_type.as_str(),
                "text" | "multimodal_text"
            )
        {
            return None;
        }
        let parts = self.content.parts.as_ref()?;
        let text = parts
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("\n");
        let text = clean_text(&text);
        (!text.trim().is_empty()).then_some((user, text))
    }
}

fn clean_text(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\t', "    ")
        .chars()
        .filter(|character| *character == '\n' || !character.is_control())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use serde_json::json;
    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    #[test]
    fn reads_zip_shards_and_only_keeps_the_visible_branch() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("export.zip");
        let mut zip = ZipWriter::new(File::create(&path).unwrap());
        let make_node = |parent, role, text| {
            json!({
                "parent": parent,
                "message": {
                    "author": {"role": role},
                    "content": {"content_type": "text", "parts": [text]}
                }
            })
        };
        let old = json!([{
            "id": "chat", "title": "Título viejo", "update_time": 1,
            "mapping": {}
        }]);
        let current = json!([{
            "id": "chat", "title": "Título nuevo", "update_time": 2, "current_node": "answer",
            "mapping": {
                "question": make_node(None, "user", "¡Hola!\r\n¿Qué tal?"),
                "alternate": make_node(Some("question"), "assistant", "Rama alternativa"),
                "tool": make_node(Some("question"), "tool", "Salida interna"),
                "answer": make_node(Some("tool"), "assistant", "Bien\u{001b}")
            }
        }]);
        for (name, value) in [
            ("conversations-000.json", old),
            ("chatgpt/conversations-001.json", current),
        ] {
            zip.start_file(
                name,
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
            )
            .unwrap();
            zip.write_all(value.to_string().as_bytes()).unwrap();
        }
        zip.finish().unwrap();

        let chats = read(&path).unwrap();
        assert_eq!(chats.len(), 1);
        assert_eq!(chats[0].title, "Título nuevo");
        assert_eq!(
            chats[0].messages,
            [(true, "¡Hola!\n¿Qué tal?".into()), (false, "Bien".into())]
        );
    }

    #[test]
    fn rejects_a_cyclic_transcript_instead_of_waiting_forever() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("conversations.json");
        std::fs::write(
            &path,
            r#"[{"id":"chat","current_node":"a","mapping":{"a":{"parent":"a"}}}]"#,
        )
        .unwrap();
        assert!(read(&path).err().unwrap().to_string().contains("ciclo"));
    }
}
