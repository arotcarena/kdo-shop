//! Lecture d'un formulaire `multipart/form-data` : les fichiers (en binaire,
//! sans le surcoût de 33 % du base64) et les champs texte.

use std::collections::HashMap;

use axum::{
    body::Bytes,
    extract::{Multipart, multipart::MultipartError},
};

pub struct UploadedFile {
    /// Nom du champ du formulaire
    pub field: String,
    /// Nom du fichier sur le poste du client
    pub name: String,
    pub bytes: Bytes,
}

#[derive(Default)]
pub struct Form {
    /// Dans l'ordre d'envoi
    pub files: Vec<UploadedFile>,
    pub texts: HashMap<String, String>,
}

impl Form {
    pub fn files_of<'a>(&'a self, field: &'a str) -> impl Iterator<Item = &'a UploadedFile> {
        self.files.iter().filter(move |file| file.field == field)
    }
}

pub async fn read(mut multipart: Multipart) -> Result<Form, MultipartError> {
    let mut form = Form::default();
    while let Some(field) = multipart.next_field().await? {
        let name = field.name().unwrap_or_default().to_owned();
        match field.file_name().map(str::to_owned) {
            Some(file_name) => form.files.push(UploadedFile { field: name, name: file_name, bytes: field.bytes().await? }),
            None => {
                let text = field.text().await?;
                form.texts.insert(name, text);
            }
        }
    }
    Ok(form)
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, extract::FromRequest, http::Request};

    use super::*;

    async fn form(parts: &[(&str, Option<&str>, &str)]) -> Form {
        let boundary = "test-boundary";
        let mut body = String::new();
        for (field, file_name, content) in parts {
            let file = file_name.map(|name| format!("; filename=\"{name}\"")).unwrap_or_default();
            body.push_str(&format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"{file}\r\n\r\n{content}\r\n"));
        }
        body.push_str(&format!("--{boundary}--\r\n"));
        let request = Request::builder()
            .header("content-type", format!("multipart/form-data; boundary={boundary}"))
            .body(Body::from(body))
            .unwrap();
        read(Multipart::from_request(request, &()).await.unwrap()).await.unwrap()
    }

    #[tokio::test]
    async fn files_keep_their_order_and_texts_are_separate() {
        let form = form(&[
            ("files", Some("b.jpg"), "B"),
            ("alt", None, "Une bougie"),
            ("files", Some("a.jpg"), "A"),
            ("other", Some("c.jpg"), "C"),
        ])
        .await;
        let names: Vec<&str> = form.files_of("files").map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["b.jpg", "a.jpg"]);
        assert_eq!(&form.files[0].bytes[..], b"B");
        assert_eq!(form.files_of("other").count(), 1);
        assert_eq!(form.files_of("absent").count(), 0);
        assert_eq!(form.texts.get("alt").map(String::as_str), Some("Une bougie"));
    }
}
