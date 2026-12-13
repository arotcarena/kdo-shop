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
