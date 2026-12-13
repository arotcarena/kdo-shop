//! Rangement des fichiers sur 3 niveaux de dossiers, 99 entrées au plus par
//! dossier, indépendamment de ce qu'ils contiennent :
//!
//! ```text
//! dir_1/dir_1/dir_1/   ← 99 fichiers
//! dir_1/dir_1/dir_2/   ← puis les 99 suivants…
//! dir_1/dir_1/dir_99/
//! dir_1/dir_2/dir_1/   ← dir_1/dir_1 contient 99 dossiers : on passe à dir_1/dir_2
//! dir_1/dir_99/dir_99/
//! dir_2/dir_1/dir_1/   ← 99³ = 970 299 fichiers par dossier racine, racines sans limite
//! ```
//!
//! Un compteur global `n` (fichier `.sequence` à la racine) donne le rang du
//! prochain fichier ; son dossier se **calcule** (voir `directory_of`) : aucun
//! dossier n'est jamais listé. Sûr en parallèle, **y compris entre processus**
//! (l'API et un import lancés en même temps) : lecture et écriture du
//! compteur, et création du fichier (vide, en exclusif `O_EXCL`), se font
//! sous un verrou exclusif (`flock`) sur `.sequence`. Le verrou ne dure que le
//! temps de quelques appels système ; le fichier est rempli après.
//!
//! Un fichier supprimé libère une place qui n'est pas réutilisée : le
//! compteur ne fait qu'avancer.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

/// Entrées au plus par dossier (fichiers dans un dossier feuille, sous-dossiers ailleurs)
pub const PER_DIR: u64 = 99;
const SEQUENCE_FILE: &str = ".sequence";
/// Tentatives en cas de nom déjà pris (improbable : suffixe aléatoire)
const NAME_ATTEMPTS: usize = 5;

/// Fichier réservé (créé vide)
pub struct Reserved {
    pub file: File,
    pub path: PathBuf,
    /// Chemin relatif à la racine : `dir_1/dir_4/dir_17/nom-k3x9a2bq.webp`
    pub relative: String,
}

/// Dossier du fichier de rang `n` (à partir de 0) : `dir_a/dir_b/dir_c`
pub fn directory_of(n: u64) -> String {
    let leaf = n / PER_DIR;
    let c = leaf % PER_DIR + 1;
    let b = (leaf / PER_DIR) % PER_DIR + 1;
    let a = leaf / (PER_DIR * PER_DIR) + 1;
    format!("dir_{a}/dir_{b}/dir_{c}")
}

/// Crée un nouveau fichier vide à la prochaine place libre sous `root`.
/// `make_name` donne le nom du fichier ; il est rappelé si le nom existe déjà.
pub fn reserve(root: &Path, mut make_name: impl FnMut() -> String) -> io::Result<Reserved> {
    fs::create_dir_all(root)?;
    let mut sequence =
        OpenOptions::new().read(true).write(true).create(true).truncate(false).open(root.join(SEQUENCE_FILE))?;
    sequence.lock()?;

    let mut content = String::new();
    sequence.read_to_string(&mut content)?;
    let n = match content.trim().parse::<u64>() {
        Ok(n) => n,
        // Compteur absent (premier fichier) ou perdu : on repart de l'existant
        Err(_) => recover(root)?,
    };

    let directory = directory_of(n);
    let dir = root.join(&directory);
    fs::create_dir_all(&dir)?;
    let (file, path, name) = create_unique(&dir, &mut make_name)?;

    sequence.set_len(0)?;
    sequence.seek(SeekFrom::Start(0))?;
    sequence.write_all((n + 1).to_string().as_bytes())?;
    Ok(Reserved { file, path, relative: format!("{directory}/{name}") })
    // `sequence` est fermé ici : verrou libéré
}

fn create_unique(dir: &Path, make_name: &mut impl FnMut() -> String) -> io::Result<(File, PathBuf, String)> {
    for _ in 0..NAME_ATTEMPTS {
        let name = make_name();
        let path = dir.join(&name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((file, path, name)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "aucun nom de fichier libre"))
}

/// Rang du prochain fichier d'après les dossiers existants : le dernier
/// `dir_N` de chaque niveau, puis le nombre de fichiers du dernier dossier
/// feuille. 0 si la racine est vide. Ne sert qu'une fois (compteur absent).
fn recover(root: &Path) -> io::Result<u64> {
    let mut dir = root.to_path_buf();
    // Rang du dernier dossier, parmi tous ceux de sa profondeur
    let mut rank = 0;
    for depth in 1..=3 {
        let Some(index) = last_dir(&dir)? else {
            // Dossier vide, au rang `rank` parmi ceux de la profondeur
            // `depth - 1`, qui contiennent chacun 99^(5 - depth) fichiers
            // (99³ pour un dossier racine, 99² au niveau 2)
            return Ok(if depth == 1 { 0 } else { rank * PER_DIR.pow(5 - depth) });
        };
        rank = rank * PER_DIR + (index - 1);
        dir.push(format!("dir_{index}"));
    }
    let leaf = rank;
    let files = fs::read_dir(&dir)?.count() as u64;
    Ok(leaf * PER_DIR + files)
}

/// Plus grand N parmi les sous-dossiers `dir_N`
fn last_dir(dir: &Path) -> io::Result<Option<u64>> {
    let mut last = None;
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name();
        if let Some(index) = name.to_str().and_then(|n| n.strip_prefix("dir_")).and_then(|n| n.parse().ok()) {
            last = last.max(Some(index));
        }
    }
    Ok(last)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("media-sharding-{name}-{}", fastrand::u64(..)))
    }

    fn count(dir: &Path) -> usize {
        fs::read_dir(dir).unwrap().count()
    }

    #[test]
    fn directories_fill_up_99_by_99() {
        assert_eq!(directory_of(0), "dir_1/dir_1/dir_1");
        assert_eq!(directory_of(98), "dir_1/dir_1/dir_1");
        assert_eq!(directory_of(99), "dir_1/dir_1/dir_2");
        assert_eq!(directory_of(99 * 99 - 1), "dir_1/dir_1/dir_99");
        assert_eq!(directory_of(99 * 99), "dir_1/dir_2/dir_1");
        assert_eq!(directory_of(99 * 99 * 99 - 1), "dir_1/dir_99/dir_99");
        assert_eq!(directory_of(99 * 99 * 99), "dir_2/dir_1/dir_1");
        assert_eq!(directory_of(150 * 99 * 99 * 99), "dir_151/dir_1/dir_1");
    }

    #[test]
    fn sequential_reservations() {
        let root = temp_dir("sequential");
        let counter = AtomicUsize::new(0);
        let name = || format!("{}.webp", counter.fetch_add(1, Ordering::Relaxed));
        let relatives: Vec<String> = (0..250).map(|_| reserve(&root, name).unwrap().relative).collect();

        assert_eq!(relatives[0], "dir_1/dir_1/dir_1/0.webp");
        assert_eq!(relatives[98], "dir_1/dir_1/dir_1/98.webp");
        assert_eq!(relatives[99], "dir_1/dir_1/dir_2/99.webp");
        assert_eq!(relatives[249], "dir_1/dir_1/dir_3/249.webp");
        assert_eq!(fs::read_to_string(root.join(SEQUENCE_FILE)).unwrap(), "250");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn never_more_than_99_files_with_concurrent_writers() {
        let root = temp_dir("concurrent");
        let threads: Vec<_> = (0..8)
            .map(|t| {
                let root = root.clone();
                std::thread::spawn(move || {
                    for i in 0..60 {
                        reserve(&root, || format!("{t}-{i}.webp")).unwrap();
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        let counts: Vec<usize> = (1..=5).map(|c| count(&root.join(format!("dir_1/dir_1/dir_{c}")))).collect();
        assert_eq!(counts, [99, 99, 99, 99, 84]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn recovers_a_lost_counter_from_the_existing_directories() {
        let root = temp_dir("recover");
        let counter = AtomicUsize::new(0);
        let name = || format!("{}.webp", counter.fetch_add(1, Ordering::Relaxed));
        for _ in 0..150 {
            reserve(&root, name).unwrap();
        }
        fs::remove_file(root.join(SEQUENCE_FILE)).unwrap();
        // 150 fichiers : 99 dans dir_1, 51 dans dir_2 → le suivant est le 52e de dir_2
        assert_eq!(recover(&root).unwrap(), 150);
        assert_eq!(reserve(&root, name).unwrap().relative, "dir_1/dir_1/dir_2/150.webp");

        // Niveaux intermédiaires
        let deep = temp_dir("recover-deep");
        fs::create_dir_all(deep.join("dir_2/dir_3/dir_4")).unwrap();
        fs::write(deep.join("dir_2/dir_3/dir_4/a.webp"), b"").unwrap();
        assert_eq!(recover(&deep).unwrap(), ((99 * 99 + 2 * 99 + 3) * 99) + 1);
        fs::create_dir_all(deep.join("dir_2/dir_4")).unwrap();
        assert_eq!(recover(&deep).unwrap(), (99 + 3) * 99 * 99);
        fs::create_dir_all(deep.join("dir_3")).unwrap();
        assert_eq!(recover(&deep).unwrap(), 2 * 99 * 99 * 99);
        assert_eq!(recover(&temp_dir("recover-empty")).unwrap_or(0), 0);

        fs::remove_dir_all(&root).unwrap();
        fs::remove_dir_all(&deep).unwrap();
    }

    #[test]
    fn retries_when_the_name_is_taken() {
        let root = temp_dir("collision");
        reserve(&root, || "a.webp".into()).unwrap();
        let mut names = ["a.webp", "b.webp"].into_iter();
        assert_eq!(reserve(&root, || names.next().unwrap().into()).unwrap().relative, "dir_1/dir_1/dir_1/b.webp");
        fs::remove_dir_all(&root).unwrap();
    }
}
