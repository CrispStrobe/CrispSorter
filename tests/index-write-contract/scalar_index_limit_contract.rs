//! Lance 2.0 applies a LIMIT to the rows a scalar index matches before it
//! evaluates the rest of the filter. The first tests pin that upstream
//! behaviour on a bare table; the others check that the production queries
//! the on-demand `parent_dir` / `volume_id` indexes can reach stay correct.
use crate::index::{ingest::chunk_row_id, schema::{DocumentChunk, SearchFilters}, LocalIndex};
use arrow_array::{Int32Array, RecordBatch, RecordBatchIterator, StringArray};
use arrow_schema::{DataType, Field, Schema};
use futures::TryStreamExt;
use lancedb::{index::{scalar::BTreeIndexBuilder, Index}, query::{ExecutableQuery, QueryBase, Select}, Table};
use std::sync::Arc;

/// `key = 'a'` matches three rows, and only the last of them has
/// `chunk_index = 0`. A fourth row belongs to another key.
async fn keyed_table(dir: &std::path::Path, indexed: bool) -> Table {
    let db = lancedb::connect(dir.to_str().unwrap()).execute().await.unwrap();
    let schema = Arc::new(Schema::new(vec![
        Field::new("key", DataType::Utf8, false),
        Field::new("chunk_index", DataType::Int32, false),
    ]));
    let batch = RecordBatch::try_new(schema.clone(), vec![
        Arc::new(StringArray::from(vec!["a", "a", "a", "b"])),
        Arc::new(Int32Array::from(vec![1, 2, 0, 0])),
    ]).unwrap();
    let table = db.create_table("t", RecordBatchIterator::new(vec![Ok(batch)], schema))
        .execute().await.unwrap();
    if indexed {
        table.create_index(&["key"], Index::BTree(BTreeIndexBuilder::default())).execute().await.unwrap();
    }
    table
}

async fn rows(table: &Table, filter: &str, limit: Option<usize>) -> usize {
    let mut query = table.query().only_if(filter).select(Select::Columns(vec!["key".into()]));
    if let Some(limit) = limit { query = query.limit(limit); }
    let batches: Vec<RecordBatch> = query.execute().await.unwrap().try_collect().await.unwrap();
    batches.iter().map(RecordBatch::num_rows).sum()
}

const FILTER: &str = "key = 'a' AND chunk_index <= 0";

#[tokio::test]
async fn lance_applies_a_limit_to_scalar_index_matches_before_the_rest_of_the_filter() {
    let dir = tempfile::tempdir().unwrap();
    let plain = keyed_table(&dir.path().join("plain"), false).await;
    assert_eq!(rows(&plain, FILTER, Some(1)).await, 1, "without an index LIMIT 1 finds the row");

    let indexed = keyed_table(&dir.path().join("indexed"), true).await;
    assert_eq!(rows(&indexed, FILTER, None).await, 1);
    assert_eq!(rows(&indexed, FILTER, Some(10)).await, 1);
    // The upstream defect: LIMIT 1 keeps the first `key = 'a'` row the index
    // matched (chunk_index 1) and only then drops it for `chunk_index <= 0`.
    // When this assertion fails, Lance evaluates the whole filter before the
    // limit again, and `collect_capped` could go back to `.limit()`.
    assert_eq!(rows(&indexed, FILTER, Some(1)).await, 0,
        "Lance now returns the match under LIMIT 1: the upstream scalar-index limit bug is fixed");
    assert_eq!(rows(&indexed, FILTER, Some(2)).await, 0);
    assert_eq!(rows(&indexed, FILTER, Some(3)).await, 1);
    // The index alone answers this filter exactly, so the limit is correct.
    assert_eq!(rows(&indexed, "key = 'a'", Some(1)).await, 1);
}

#[tokio::test]
async fn capping_in_code_and_ordered_scans_return_the_match_with_the_index() {
    use lance::dataset::scanner::ColumnOrdering;
    let dir = tempfile::tempdir().unwrap();
    let indexed = keyed_table(dir.path(), true).await;
    let capped = crate::index::local_index::collect_capped(
        indexed.query().only_if(FILTER).select(Select::Columns(vec!["key".into()])), 1).await.unwrap();
    assert_eq!(capped.iter().map(RecordBatch::num_rows).sum::<usize>(), 1);

    // `query_documents` sorts before it limits; the limit cannot reach the
    // indexed read there.
    let mut scanner = indexed.dataset().unwrap().get().await.unwrap().scan();
    scanner.filter(FILTER).unwrap();
    scanner.order_by(Some(vec![ColumnOrdering::asc_nulls_last("key".to_owned())])).unwrap();
    scanner.limit(Some(1), None).unwrap();
    let batches: Vec<RecordBatch> = scanner.try_into_stream().await.unwrap().try_collect().await.unwrap();
    assert_eq!(batches.iter().map(RecordBatch::num_rows).sum::<usize>(), 1);
}

fn chunk(id: &str, volume: &str) -> DocumentChunk {
    serde_json::from_value(serde_json::json!({
        "id": chunk_row_id(id, 0), "doc_id": id,
        "location_uri": format!("crisp+local://machine/owner/{id}.txt"),
        "owner_id": "owner", "filename": format!("{id}.txt"), "title": id,
        "full_text": "body", "chunk_index": 0, "chunk_total": 1,
        "source_hash": id, "indexed_at": 1, "tags": ["t"],
        "parent_dir": "/library/sub", "volume_id": volume,
    })).unwrap()
}

/// Twenty documents on volume `v` come before the target in row order, so
/// a limit applied to the `volume_id` index match never reaches it.
async fn index_with_volume_scalar_index(dir: &std::path::Path) -> LocalIndex {
    let index = LocalIndex::open_or_create(dir, 4).await.unwrap();
    let mut rows: Vec<DocumentChunk> = (0..20).map(|n| chunk(&format!("filler-{n:02}"), "v")).collect();
    let mut target = chunk("target", "v");
    target.embedding_sparse = Some(r#"{"indices":[1],"values":[0.5]}"#.into());
    rows.push(target);
    index.ingest_batch(&rows).await.unwrap();
    index.build_scalar_index().await.unwrap();
    index
}

#[tokio::test]
async fn volume_filtered_lookups_find_documents_behind_other_volume_rows() {
    let dir = tempfile::tempdir().unwrap();
    let index = index_with_volume_scalar_index(dir.path()).await;

    let rows = index.fetch_by_doc_ids_filtered(&["target".into()], Some("volume_id = 'v'")).await.unwrap();
    assert_eq!(rows.iter().map(RecordBatch::num_rows).sum::<usize>(), 1);

    let sparse = crate::index::embedder::SparseVector { indices: vec![1], values: vec![1.0] };
    let filters = SearchFilters { mounted_volume_ids: Some(vec!["v".into()]), ..Default::default() };
    let hits = index.search_sparse_in_pool(&sparse, &[("owner".into(), "target".into())], &filters, 1).await.unwrap();
    assert_eq!(hits.len(), 1, "the sparse pool must not lose the candidate to the volume index");
    assert_eq!(hits[0].doc_id, "target");
}

#[tokio::test]
async fn tag_facets_and_folder_children_count_every_document_with_the_index() {
    use crate::index::schema::DocumentFilter;
    let dir = tempfile::tempdir().unwrap();
    let index = index_with_volume_scalar_index(dir.path()).await;
    let filter = DocumentFilter { volume_ids: Some(vec!["v".into()]), ..Default::default() };
    let facets = index.tag_facets(&filter, 10).await.unwrap();
    assert_eq!(facets.iter().map(|facet| (facet.tag.as_str(), facet.count)).collect::<Vec<_>>(), [("t", 21)]);
    let children = index.folder_children("/library", None).await.unwrap();
    assert_eq!(children.iter().map(|child| (child.name.as_str(), child.doc_count)).collect::<Vec<_>>(), [("sub", 21)]);
}
