use rusqlite::params;
use std::{path::PathBuf, time::Instant};
use wingman_core::{Engine, Memory, MemoryKind};

fn main() {
    let folder = tempfile::tempdir().expect("temporary benchmark directory");
    let path: PathBuf = folder.path().join("benchmark.db");
    drop(Engine::open(&path).expect("initialize schema"));
    let mut db = rusqlite::Connection::open(&path).unwrap();
    let at = wingman_core::now();
    let mut prior = 0;
    println!(
        "{}",
        serde_json::json!({"kind":"benchmark_contract","benchmark":"exact_token_fts_microbenchmark","scope":"host_only","os":std::env::consts::OS,"arch":std::env::consts::ARCH,"fixture":"sequential_v2","query_formula":"(query_index * 47 + 3) % dataset_size; every sixth query is a no-hit","queries_per_dataset":300,"provider_latency_included":false,"cache_state":"same process; operating-system and SQLite caches are not flushed","timing_scope":"search_memories only; correctness checks outside measured interval"})
    );
    for size in [1000, 10_000, 50_000, 100_000] {
        let added = size - prior;
        let indexing = Instant::now();
        let tx = db.transaction().unwrap();
        {
            let mut insert=tx.prepare("INSERT INTO memories(id,content,body,fingerprint,sensitive,archived,expires_at,updated_at,version) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,1)").unwrap();
            for i in prior..size {
                let kinds = [
                    MemoryKind::Working,
                    MemoryKind::Episodic,
                    MemoryKind::Semantic,
                    MemoryKind::Procedural,
                    MemoryKind::Prospective,
                    MemoryKind::Knowledge,
                ];
                let record = Memory {
                    id: format!("seed-{i}"),
                    kind: kinds[i % 6].clone(),
                    content: format!(
                        "topic{i:06} project{} preferred routine and decision. {}",
                        i % 1000,
                        "A reproducible synthetic fact with a source and no personal data. "
                            .repeat(7)
                    ),
                    source: format!("fixture:{i}"),
                    confidence: 0.9,
                    confirmed: i % 2 == 0,
                    sensitive: i % 50 == 0,
                    pinned: i % 101 == 0,
                    created_at: at - i as i64,
                    updated_at: at - i as i64,
                    expires_at: if i % 20 == 1 { Some(at - 1) } else { None },
                    archived: i % 20 == 2,
                    version: 1,
                };
                insert
                    .execute(params![
                        record.id,
                        record.content,
                        serde_json::to_string(&record).unwrap(),
                        format!("hash-{i}"),
                        record.sensitive,
                        record.archived,
                        record.expires_at,
                        record.updated_at
                    ])
                    .unwrap();
            }
        }
        tx.commit().unwrap();
        let index_ms = indexing.elapsed().as_secs_f64() * 1000.0;
        prior = size;
        let engine = Engine::open(&path).unwrap();
        let mut samples = Vec::new();
        let mut outcomes = std::collections::BTreeMap::<&str, u32>::new();
        let mut query_samples = Vec::new();
        for i in 0..300 {
            let fixture = (i % 6 != 0).then_some((i * 47 + 3) % size);
            let (query, outcome) = match fixture {
                None => ("notpresentanywhere".to_string(), "no_hit"),
                Some(index) => (
                    format!("topic{index:06}"),
                    if index % 50 == 0 {
                        "filtered_sensitive"
                    } else if index % 20 == 1 {
                        "filtered_expired"
                    } else if index % 20 == 2 {
                        "filtered_archived"
                    } else {
                        "eligible"
                    },
                ),
            };
            let start = Instant::now();
            let result = engine.search_memories(&query, 20, 0, false, at).unwrap();
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            samples.push(elapsed_ms);
            let expected_id = if outcome == "eligible" {
                Some(format!("seed-{}", fixture.unwrap()))
            } else {
                None
            };
            if let Some(expected_id) = &expected_id {
                assert_eq!(
                    result.len(),
                    1,
                    "Eligible exact-token query must return its fixture: {query}"
                );
                assert_eq!(
                    &result[0].id, expected_id,
                    "Wrong exact-token fixture returned"
                );
            } else {
                assert!(
                    result.is_empty(),
                    "Expected {outcome} to return no rows: {query}"
                );
            }
            for memory in &result {
                assert!(
                    !memory.sensitive
                        && !memory.archived
                        && memory.expires_at.is_none_or(|t| t > at)
                );
                assert!(memory.content.contains(&query));
            }
            *outcomes.entry(outcome).or_default() += 1;
            query_samples.push(serde_json::json!({"index":i,"query":query,"expected_outcome":outcome,"expected_id":expected_id,"elapsed_ms":elapsed_ms}));
        }
        let mut ordered = samples.clone();
        ordered.sort_by(|a, b| a.total_cmp(b));
        println!(
            "{}",
            serde_json::json!({"kind":"dataset","memories":size,"added_memories":added,"index_increment_ms":index_ms,"p50_ms":ordered[149],"p95_ms":ordered[284],"p99_ms":ordered[296],"max_ms":ordered[299],"correctness_checked":true,"expected_outcomes":outcomes,"samples_ms":samples,"query_samples":query_samples})
        );
    }
}
