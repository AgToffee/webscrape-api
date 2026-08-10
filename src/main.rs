use axum::{routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]
struct Job { id: String, url: String, status: String, result: Option<serde_json::Value> }

#[derive(Deserialize)]
struct NewJob { url: String, selectors: Option<HashMap<String, String>> }

type Jobs = Arc<Mutex<HashMap<String, Job>>>;

async fn list_jobs(jobs: axum::extract::State<Jobs>) -> Json<Vec<Job>> {
    Json(jobs.lock().unwrap().values().cloned().collect())
}

async fn create_job(jobs: axum::extract::State<Jobs>, Json(req): Json<NewJob>) -> Json<Job> {
    let job = Job { id: uuid::Uuid::new_v4().to_string(), url: req.url, status: "pending".into(), result: None };
    jobs.lock().unwrap().insert(job.id.clone(), job.clone());
    Json(job)
}

async fn health() -> &'static str { "OK" }

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let jobs: Jobs = Arc::new(Mutex::new(HashMap::new()));
    let app = Router::new().route("/health", get(health)).route("/jobs", get(list_jobs).post(create_job)).with_state(jobs);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("🦀 webscrape-api listening on :3000");
    axum::serve(listener, app).await?;
    Ok(())
}
