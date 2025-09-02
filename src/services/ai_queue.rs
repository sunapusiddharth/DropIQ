use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use std::collections::HashMap;
use crate::services::ai_service::{AIService, FileMetadata};

pub struct AIProcessingQueue {
    tx: mpsc::Sender<AIJob>,
    workers: Vec<JoinHandle<()>>,
    results: HashMap<String, FileMetadata>,
}

struct AIJob {
    file_path: String,
    file_id: String,
    mime_type: String,
}

impl AIProcessingQueue {
    pub fn new(ai_service: Box<dyn AIService>, num_workers: usize) -> Self {
        let (tx, mut rx) = mpsc::channel::<AIJob>(100);
        let mut workers = Vec::new();
        let results = HashMap::new();
        
        for i in 0..num_workers {
            let ai_service = ai_service.clone();
            let worker = tokio::spawn(async move {
                while let Some(job) = rx.recv().await {
                    println!("Worker {} processing job: {}", i, job.file_id);
                    
                    match ai_service.process_file(&job.file_path, &job.file_id, &job.mime_type).await {
                        Ok(metadata) => {
                            // Store results or update database
                            println!("Processed file {}: {:?}", job.file_id, metadata);
                        }
                        Err(e) => {
                            eprintln!("Failed to process file {}: {}", job.file_id, e);
                        }
                    }
                }
            });
            
            workers.push(worker);
        }
        
        Self { tx, workers, results }
    }
    
    pub async fn enqueue(&self, file_path: String, file_id: String, mime_type: String) -> Result<(), Box<dyn std::error::Error>> {
        let job = AIJob {
            file_path,
            file_id,
            mime_type,
        };
        
        self.tx.send(job).await?;
        Ok(())
    }
}