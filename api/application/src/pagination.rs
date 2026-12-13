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

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor(limit: Option<i64>) -> CursorParams {
        CursorParams { after: None, limit }
    }

    fn page(page: Option<i64>, items_per_page: Option<i64>, search: Option<&str>) -> PageParams {
        PageParams { page, items_per_page, search: search.map(str::to_owned) }
    }

    #[test]
    fn cursor_limit_is_bounded() {
        assert_eq!(cursor(None).limit(), DEFAULT_LIMIT);
        assert_eq!(cursor(Some(20)).limit(), 20);
        assert_eq!(cursor(Some(0)).limit(), 1);
        assert_eq!(cursor(Some(-5)).limit(), 1);
        assert_eq!(cursor(Some(10_000)).limit(), MAX_LIMIT);
    }

    #[test]
    fn page_with_an_extra_row_has_a_next_cursor() {
        let ids: Vec<Uuid> = (0..4).map(|_| Uuid::now_v7()).collect();
        let page = Page::from_rows(ids.clone(), 3, |id| *id);
        assert_eq!(page.items, ids[..3]);
        assert_eq!(page.next_cursor, Some(ids[2]));
    }

    #[test]
    fn last_page_has_no_next_cursor() {
        let ids: Vec<Uuid> = (0..3).map(|_| Uuid::now_v7()).collect();
        let page = Page::from_rows(ids.clone(), 3, |id| *id);
        assert_eq!(page.items, ids);
        assert_eq!(page.next_cursor, None);

        let empty = Page::from_rows(Vec::<Uuid>::new(), 3, |id| *id);
        assert!(empty.items.is_empty());
        assert_eq!(empty.next_cursor, None);
    }

    #[test]
    fn page_json_is_camel_case() {
        let json = serde_json::to_value(Page { items: vec![1], next_cursor: None }).unwrap();
        assert_eq!(json, serde_json::json!({ "items": [1], "nextCursor": null }));
        let json = serde_json::to_value(NumberedPage { items: vec![1], total_items: 7 }).unwrap();
        assert_eq!(json, serde_json::json!({ "items": [1], "totalItems": 7 }));
    }

    #[test]
    fn numbered_page_limit_and_offset() {
        assert_eq!(page(None, None, None).limit(), DEFAULT_ITEMS_PER_PAGE);
        assert_eq!(page(None, Some(500), None).limit(), MAX_ITEMS_PER_PAGE);
        assert_eq!(page(None, Some(0), None).limit(), 1);
        assert_eq!(page(None, None, None).offset(), 0);
        assert_eq!(page(Some(3), Some(24), None).offset(), 48);
        // Page 0 ou négative : la première
        assert_eq!(page(Some(0), Some(24), None).offset(), 0);
        assert_eq!(page(Some(-2), Some(24), None).offset(), 0);
    }

    #[test]
    fn numbered_page_params_are_read_in_camel_case() {
        let params: PageParams = serde_json::from_str(r#"{"page": 2, "itemsPerPage": 10, "search": "x"}"#).unwrap();
        assert_eq!((params.page, params.items_per_page, params.search.as_deref()), (Some(2), Some(10), Some("x")));
    }

    #[test]
    fn search_pattern_is_trimmed_and_escaped() {
        assert_eq!(page(None, None, None).search_pattern(), None);
        assert_eq!(page(None, None, Some("   ")).search_pattern(), None);
        assert_eq!(page(None, None, Some(" bougie ")).search_pattern().as_deref(), Some("%bougie%"));
        // Les jokers SQL sont cherchés tels quels
        assert_eq!(page(None, None, Some("50%_off\\")).search_pattern().as_deref(), Some("%50\\%\\_off\\\\%"));
    }
}
