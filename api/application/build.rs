// Les migrations sont embarquées dans le binaire à la compilation (sqlx::migrate!).
// Sans ceci, Cargo ne recompilerait pas quand on ajoute une nouvelle migration.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
