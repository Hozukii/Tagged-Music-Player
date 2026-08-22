
use rusqlite::{Connection, Result,params,named_params};
use std::borrow::Cow;
use std::time::Duration;
use std::u32;
use lofty::tag::items::Timestamp;
use walkdir::WalkDir;
use std::path::{PathBuf,Path};
use std::{io,ffi::OsStr,};
use super::metadata_scraper::{ScrapeResult,check_path,tag_info,track_info};
use crate::metadata_scraper;

pub struct SearchHit {
    pub id: i64,
    pub entity_type: String,
    pub title: String,
    pub context: String,
    pub score: f64,
}


/// Cleans and formats input for FTS5 prefix search (search-as-you-type).
/// Example: "Daft Pu" -> "\"Daft\" \"Pu\"*"
fn build_fts5_query(input: &str) -> String {
    let tokens: Vec<String> = input
        .split_whitespace()
        .map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>())
        .filter(|w| !w.is_empty())
        .collect();

    if tokens.is_empty() {
        return String::new();
    }

    let mut query_parts = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if i == tokens.len() - 1 {
            // Append '*' to the last token for autocomplete/prefix matching
            query_parts.push(format!("\"{}\"*", token));
        } else {
            query_parts.push(format!("\"{}\"", token));
        }
    }
    query_parts.join(" ")
}

pub fn search_all(conn: &Connection, raw_query: &str) -> Result<Vec<SearchHit>> {
    let fts_query = build_fts5_query(raw_query);
    if fts_query.is_empty() {
         return Ok(Vec::new());
    }

    // Weights: id=0.0, type=0.0, title=10.0, context=2.0
    // Lower BM25 numerical score = better match in SQLite FTS5
    let mut stmt = conn.prepare(
        "SELECT
            id,
            type,
            title,
            context,
            bm25(search_fts, 0.0, 0.0, 10.0, 2.0) AS score
         FROM search_fts
         WHERE search_fts MATCH ?1
         ORDER BY score ASC
         LIMIT 50;"
    )?;

    let hits_iter = stmt.query_map(params![fts_query], |row| {
        Ok(SearchHit {
            id: row.get(0)?,
            entity_type: row.get(1)?,
            title: row.get(2)?,
            context: row.get(3)?,
            score: row.get(4)?,
        })
    })?;

    let hits: Vec<SearchHit> = hits_iter
        .filter_map(Result::ok)
        .collect();
    Ok(hits)
}

/// Optional: Search specifically for one category (e.g. user clicks 'Artists' tab)
pub fn search_by_type(conn: &Connection, raw_query: &str, entity_type: &str) -> Result<Vec<SearchHit>> {
    let fts_query = build_fts5_query(raw_query);
    if fts_query.is_empty() {
        return Ok(vec![]);
    }

    let mut stmt = conn.prepare(
        "SELECT
            id,
            type,
            title,
            context,
            bm25(search_fts, 0.0, 0.0, 10.0, 2.0) AS score
         FROM search_fts
         WHERE search_fts MATCH ?1 AND type = ?2
         ORDER BY score ASC
         LIMIT 20;"
    )?;

    let hits = stmt.query_map(params![fts_query, entity_type], |row| {
        Ok(SearchHit {
            id: row.get(0)?,
            entity_type: row.get(1)?,
            title: row.get(2)?,
            context: row.get(3)?,
            score: row.get(4)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;

    Ok(hits)
}
