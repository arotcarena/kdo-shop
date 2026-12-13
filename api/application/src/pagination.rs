use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;

/// Paramètres de pagination par curseur : `?limit=20&after=<id>`
#[derive(Deserialize)]
pub struct CursorParams {
    /// Id du dernier élément de la page précédente
    pub after: Option<Uuid>,
    pub limit: Option<i64>,
}

impl CursorParams {
    /// Limite demandée, bornée entre 1 et MAX_LIMIT
    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
    }
}

/// Une page de résultats + le curseur pour obtenir la suivante
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    /// À passer en `after` pour la page suivante ; null s'il n'y en a plus
    pub next_cursor: Option<Uuid>,
}

impl<T> Page<T> {
    /// `rows` doit avoir été chargé avec `limit + 1` lignes :
    /// la ligne en trop indique qu'il existe une page suivante.
    pub fn from_rows(mut rows: Vec<T>, limit: i64, id_of: impl Fn(&T) -> Uuid) -> Self {
        let has_more = rows.len() as i64 > limit;
        if has_more {
            rows.truncate(limit as usize);
        }
        let next_cursor = if has_more { rows.last().map(id_of) } else { None };
        Page { items: rows, next_cursor }
    }
}

const DEFAULT_ITEMS_PER_PAGE: i64 = 20;
const MAX_ITEMS_PER_PAGE: i64 = 100;

/// Pagination par numéro de page, avec recherche : `?page=2&itemsPerPage=20&search=bougie`.
///
/// Réservée à l'admin, qui affiche des numéros de page et un total. Elle coûte
/// un COUNT(*) par page, et OFFSET ralentit à mesure qu'on avance dans les
/// pages : acceptable pour un back-office, jamais pour le site public (qui
/// reste en pagination par curseur).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageParams {
    pub page: Option<i64>,
    pub items_per_page: Option<i64>,
    pub search: Option<String>,
}

impl PageParams {
    pub fn limit(&self) -> i64 {
        self.items_per_page.unwrap_or(DEFAULT_ITEMS_PER_PAGE).clamp(1, MAX_ITEMS_PER_PAGE)
    }

    pub fn offset(&self) -> i64 {
        (self.page.unwrap_or(1).max(1) - 1) * self.limit()
    }

    /// Motif ILIKE « contient » échappé (`%` et `_` sont des jokers SQL),
    /// ou None si la recherche est vide.
    pub fn search_pattern(&self) -> Option<String> {
        let search = self.search.as_deref()?.trim();
        if search.is_empty() {
            return None;
        }
        let escaped = search.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        Some(format!("%{escaped}%"))
    }
}

/// Une page de résultats + le nombre total d'éléments (toutes pages confondues)
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NumberedPage<T> {
    pub items: Vec<T>,
    pub total_items: i64,
}
