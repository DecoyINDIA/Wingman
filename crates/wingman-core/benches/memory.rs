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
        serde_json::json!({"kind":"environment","scope":"host_only","os":std::env::consts::OS,"arch":std::env::consts::ARCH,"seed":42,"queries_per_dataset":300,"provider_latency_included":false})
    );
    for size in [1000, 10_000, 50_000, 100_000] {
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
        for i in 0..300 {
            let query = if i % 6 == 0 {
                "notpresentanywhere".to_string()
            } else {
                format!("topic{:06}", (i * 47 + 3) % size)
            };
            let start = Instant::now();
            let result = engine.search_memories(&query, 20, 0, false, at).unwrap();
            samples.push(start.elapsed().as_secs_f64() * 1000.0);
            assert!(result.len() <= 20);
            for memory in result {
                assert!(
                    !memory.sensitive
                        && !memory.archived
                        && memory.expires_at.is_none_or(|t| t > at)
                );
                assert!(memory.content.contains(&query));
            }
        }
        samples.sort_by(|a, b| a.total_cmp(b));
        println!(
            "{}",
            serde_json::json!({"memories":size,"index_increment_ms":index_ms,"p50_ms":samples[149],"p95_ms":samples[284],"p99_ms":samples[296],"max_ms":samples[299],"samples_ms":samples})
        );
    }
}
