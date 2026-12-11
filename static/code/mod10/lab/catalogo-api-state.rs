use metrics_exporter_prometheus::PrometheusHandle;
use sqlx::SqlitePool;

use crate::repo::Repo;

/// Estado compartilhado por todos os handlers.
#[derive(Clone)]
pub struct AppState {
    pub repo: Repo,
    pub pool: SqlitePool,
    pub metrics: PrometheusHandle,
}
