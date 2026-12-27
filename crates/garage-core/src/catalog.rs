use std::sync::OnceLock;

use crate::error::{GarageError, Result};
use crate::model::{AssetKind, Catalog, Project};

const CATALOG_JSON: &str = include_str!("../data/catalog.json");

pub fn catalog() -> Result<&'static Catalog> {
    static CATALOG: OnceLock<std::result::Result<Catalog, String>> = OnceLock::new();
    CATALOG
        .get_or_init(|| serde_json::from_str(CATALOG_JSON).map_err(|error| error.to_string()))
        .as_ref()
        .map_err(|error| GarageError::Catalog(error.clone()))
}

pub fn project(slug: &str) -> Result<&'static Project> {
    catalog()?
        .projects
        .iter()
        .find(|project| project.slug == slug || project.title.eq_ignore_ascii_case(slug))
        .ok_or_else(|| GarageError::NotFound(format!("project `{slug}`")))
}

pub fn filtered_projects(
    query: Option<&str>,
    kind: Option<AssetKind>,
) -> Result<Vec<&'static Project>> {
    let needle = query.unwrap_or_default().trim().to_lowercase();
    Ok(catalog()?
        .projects
        .iter()
        .filter(|project| {
            (needle.is_empty()
                || project.slug.to_lowercase().contains(&needle)
                || project.title.to_lowercase().contains(&needle)
                || project.description.to_lowercase().contains(&needle)
                || project.section.to_lowercase().contains(&needle))
                && kind.is_none_or(|kind| project.assets.iter().any(|asset| asset.kind == kind))
        })
        .collect())
}
