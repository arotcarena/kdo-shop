//! Rangement en sous-dossiers `part_1`, `part_2`… de 100 fichiers au plus.
//!
//! ```text
//! <dossier>/part.lock      ← verrou + numéro de la partie en cours
//! <dossier>/part_1/        ← 100 fichiers
//! <dossier>/part_2/        ← les nouveaux fichiers arrivent ici
//! ```
//!
//! Sûr en parallèle, **y compris entre processus** (l'API et un import
//! automatisé lancés en même temps) : le choix de la partie et la création
//! du fichier se font sous un verrou exclusif sur `part.lock` (`flock`,
//! libéré à la fermeture du fichier). Le fichier est créé vide, en exclusif
//! (`O_EXCL`), puis rempli après la libération du verrou : le verrou ne dure
//! que le temps de quelques appels système.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

pub const MAX_FILES_PER_PART: usize = 100;
const LOCK_FILE: &str = "part.lock";
/// Tentatives en cas de nom déjà pris (improbable : suffixe aléatoire)
const NAME_ATTEMPTS: usize = 5;

/// Fichier réservé (créé vide) dans une partie de `dir`
pub struct Reserved {
    pub file: File,
    pub path: PathBuf,
    /// Chemin relatif à `dir` : `part_3/nom-k3x9a2bq.webp`
    pub relative: String,
}

/// Crée un nouveau fichier vide dans la partie en cours de `dir` (créée si
/// besoin). `make_name` donne le nom du fichier ; il est rappelé si le nom
/// existe déjà.
pub fn reserve(dir: &Path, mut make_name: impl FnMut() -> String) -> io::Result<Reserved> {
    fs::create_dir_all(dir)?;
    let mut lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(dir.join(LOCK_FILE))?;
    lock.lock()?;

    let mut content = String::new();
    lock.read_to_string(&mut content)?;
    let saved_part: usize = content.trim().parse().unwrap_or(1).max(1);

    let mut part = saved_part;
    let part_dir = loop {
        let part_dir = dir.join(format!("part_{part}"));
        fs::create_dir_all(&part_dir)?;
        if fs::read_dir(&part_dir)?.count() < MAX_FILES_PER_PART {
            break part_dir;
        }
        part += 1;
    };
    if part != saved_part {
        lock.set_len(0)?;
        lock.seek(SeekFrom::Start(0))?;
        lock.write_all(part.to_string().as_bytes())?;
    }

    for _ in 0..NAME_ATTEMPTS {
        let name = make_name();
        let path = part_dir.join(&name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok(Reserved { file, path, relative: format!("part_{part}/{name}") }),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "aucun nom de fichier libre"))
    // `lock` est fermé ici : verrou libéré
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("media-partition-{name}-{}", fastrand::u64(..)));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn opens_a_new_part_every_100_files() {
        let dir = temp_dir("sequential");
        let counter = AtomicUsize::new(0);
        let name = || format!("{}.webp", counter.fetch_add(1, Ordering::Relaxed));
        let relatives: Vec<String> = (0..250).map(|_| reserve(&dir, name).unwrap().relative).collect();

        assert_eq!(relatives[0], "part_1/0.webp");
        assert_eq!(relatives[99], "part_1/99.webp");
        assert_eq!(relatives[100], "part_2/100.webp");
        assert_eq!(relatives[249], "part_3/249.webp");
        assert_eq!(fs::read_to_string(dir.join(LOCK_FILE)).unwrap(), "3");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn never_more_than_100_files_with_concurrent_writers() {
        let dir = temp_dir("concurrent");
        let threads: Vec<_> = (0..8)
            .map(|t| {
                let dir = dir.clone();
                std::thread::spawn(move || {
                    for i in 0..60 {
                        reserve(&dir, || format!("{t}-{i}.webp")).unwrap();
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        let counts: Vec<usize> = (1..=5).map(|part| fs::read_dir(dir.join(format!("part_{part}"))).unwrap().count()).collect();
        assert_eq!(counts, [100, 100, 100, 100, 80]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn retries_when_the_name_is_taken() {
        let dir = temp_dir("collision");
        reserve(&dir, || "a.webp".into()).unwrap();
        let mut names = ["a.webp", "b.webp"].into_iter();
        let reserved = reserve(&dir, || names.next().unwrap().into()).unwrap();
        assert_eq!(reserved.relative, "part_1/b.webp");
        fs::remove_dir_all(&dir).unwrap();
    }
}
