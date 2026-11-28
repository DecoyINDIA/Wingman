use crate::*;
use axum::{
    Json, Router,
    extract::{
        DefaultBodyLimit, Path, Query, Request, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::sync::Semaphore;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    store: Option<Arc<Store>>,
    auth: Arc<Auth>,
    inflight: Arc<Semaphore>,
}

pub fn router(store: Arc<Store>, auth: Auth) -> Router {
    build_router(AppState {
        store: Some(store),
        auth: Arc::new(auth),
        inflight: Arc::new(Semaphore::new(32)),
    })
}

fn build_router(state: AppState) -> Router {
    let authenticated = Router::new()
        .route("/v1/status", get(status))
        .route("/v1/tasks", get(list_tasks).post(create_task))
        .route(
            "/v1/tasks/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .route("/v1/tasks/{id}/pause", post(pause_task))
        .route("/v1/tasks/{id}/resume", post(resume_task))
        .route("/v1/tasks/{id}/cancel", post(cancel_task))
        .route("/v1/tasks/{id}/runs", get(runs))
        .route("/v1/sync", get(sync))
        .route("/v1/control", post(control))
        .route_layer(middleware::from_fn_with_state(state.clone(), authorize));
    Router::new()
        .merge(authenticated)
        .route("/health/live", get(|| async { Json(json!({"live":true})) }))
        .route("/health/ready", get(ready))
        .layer(DefaultBodyLimit::max(32_768))
        .layer(middleware::from_fn_with_state(state.clone(), bounded))
        .with_state(state)
}

async fn authorize(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if !state.auth.authorized(request.headers()) {
        return (StatusCode::UNAUTHORIZED,[(header::WWW_AUTHENTICATE,"Bearer")],Json(json!({"error":{"code":"unauthorized","message":"A valid owner token is required."}}))).into_response();
    }
    next.run(request).await
}

async fn bounded(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Ok(_permit) = state.inflight.try_acquire() else {
        return (StatusCode::TOO_MANY_REQUESTS,Json(json!({"error":{"code":"busy","message":"Retry later; the service is at its concurrency limit."}}))).into_response();
    };
    let mut response = match tokio::time::timeout(Duration::from_secs(10),next.run(request)).await {
        Ok(response) => response,
        Err(_) => (StatusCode::GATEWAY_TIMEOUT,Json(json!({"error":{"code":"timeout","message":"The operation timed out. Inspect current state; retry creation with the same idempotency key."}}))).into_response(),
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

fn database(state: &AppState) -> Result<&Store> {
    state.store.as_deref().ok_or(ServiceError::Database)
}

fn payload<T>(input: std::result::Result<Json<T>, JsonRejection>) -> Result<T> {
    input
        .map(|Json(value)| value)
        .map_err(|_| ServiceError::Invalid)
}

fn query<T>(input: std::result::Result<Query<T>, QueryRejection>) -> Result<T> {
    input
        .map(|Query(value)| value)
        .map_err(|_| ServiceError::Invalid)
}

async fn ready(State(state): State<AppState>) -> Response {
    let healthy = match database(&state) {
        Ok(store) => store.status().await.is_ok(),
        Err(_) => false,
    };
    (
        if healthy {
            StatusCode::OK
        } else {
            StatusCode::SERVICE_UNAVAILABLE
        },
        Json(json!({"ready":healthy})),
    )
        .into_response()
}

async fn status(State(state): State<AppState>) -> Result<Json<ServiceStatus>> {
    Ok(Json(database(&state)?.status().await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListQuery {
    after: Option<Uuid>,
    #[serde(default = "default_limit")]
    limit: u16,
}
fn default_limit() -> u16 {
    50
}

async fn list_tasks(
    State(state): State<AppState>,
    input: std::result::Result<Query<ListQuery>, QueryRejection>,
) -> Result<Json<TaskPage>> {
    let params = query(input)?;
    Ok(Json(
        database(&state)?.tasks(params.after, params.limit).await?,
    ))
}

async fn create_task(
    State(state): State<AppState>,
    input: std::result::Result<Json<CreateTask>, JsonRejection>,
) -> Result<(StatusCode, Json<TaskRecord>)> {
    let request = payload(input)?;
    let task = database(&state)?
        .create_task(request.idempotency_key, request.task)
        .await?;
    Ok((StatusCode::CREATED, Json(task)))
}

async fn get_task(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<TaskRecord>> {
    Ok(Json(database(&state)?.task(id).await?))
}

async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    input: std::result::Result<Json<UpdateTask>, JsonRejection>,
) -> Result<Json<TaskRecord>> {
    let request = payload(input)?;
    Ok(Json(
        database(&state)?
            .update_task(id, request.expected_version, request.task)
            .await?,
    ))
}

async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    input: std::result::Result<Json<VersionRequest>, JsonRejection>,
) -> Result<StatusCode> {
    database(&state)?
        .delete_task(id, payload(input)?.expected_version)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn pause_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    input: std::result::Result<Json<VersionRequest>, JsonRejection>,
) -> Result<Json<TaskRecord>> {
    Ok(Json(
        database(&state)?
            .control_task(id, payload(input)?.expected_version, TaskControl::Pause)
            .await?,
    ))
}

async fn resume_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    input: std::result::Result<Json<VersionRequest>, JsonRejection>,
) -> Result<Json<TaskRecord>> {
    Ok(Json(
        database(&state)?
            .control_task(id, payload(input)?.expected_version, TaskControl::Resume)
            .await?,
    ))
}

async fn cancel_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    input: std::result::Result<Json<VersionRequest>, JsonRejection>,
) -> Result<Json<TaskRecord>> {
    Ok(Json(
        database(&state)?
            .control_task(id, payload(input)?.expected_version, TaskControl::Cancel)
            .await?,
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunQuery {
    #[serde(default = "default_limit")]
    limit: u16,
}

async fn runs(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    input: std::result::Result<Query<RunQuery>, QueryRejection>,
) -> Result<Json<Vec<RunRecord>>> {
    Ok(Json(database(&state)?.runs(id, query(input)?.limit).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SyncQuery {
    epoch: Option<Uuid>,
    #[serde(default)]
    after: i64,
    #[serde(default = "default_limit")]
    limit: u16,
}

async fn sync(
    State(state): State<AppState>,
    input: std::result::Result<Query<SyncQuery>, QueryRejection>,
) -> Result<Json<SyncPage>> {
    let query = query(input)?;
    Ok(Json(
        database(&state)?
            .sync(query.epoch, query.after, query.limit)
            .await?,
    ))
}

async fn control(
    State(state): State<AppState>,
    input: std::result::Result<Json<StopRequest>, JsonRejection>,
) -> Result<Json<ServiceStatus>> {
    let request = payload(input)?;
    database(&state)?.set_stopped(request.stopped).await?;
    Ok(Json(database(&state)?.status().await?))
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::Invalid => (StatusCode::BAD_REQUEST, "invalid_request"),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::Gone => (StatusCode::GONE, "deleted"),
            Self::Conflict => (StatusCode::CONFLICT, "conflict"),
            Self::Stopped => (StatusCode::CONFLICT, "stopped"),
            Self::Limit => (StatusCode::CONFLICT, "resource_limit"),
            Self::EpochMismatch => (StatusCode::CONFLICT, "resync_required"),
            Self::Database => (StatusCode::SERVICE_UNAVAILABLE, "database_unavailable"),
            Self::Schema => (StatusCode::SERVICE_UNAVAILABLE, "schema_unavailable"),
            Self::Config => (StatusCode::SERVICE_UNAVAILABLE, "configuration_unavailable"),
        };
        (
            status,
            Json(json!({"error":{"code":code,"message":self.to_string()}})),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use serde_json::Value;
    use tower::ServiceExt;
    fn offline() -> Router {
        build_router(AppState {
            store: None,
            auth: Arc::new(crate::auth::fixture_auth()),
            inflight: Arc::new(Semaphore::new(32)),
        })
    }
    #[tokio::test]
    async fn authentication_precedes_resource_lookup_and_never_uses_query_token() {
        for uri in [
            "/v1/tasks",
            "/v1/tasks?token=not-a-token",
            "/v1/sync",
            "/v1/control",
        ] {
            let method = if uri == "/v1/control" { "POST" } else { "GET" };
            let response = offline()
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .method(method)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
        let response = offline()
            .oneshot(
                Request::builder()
                    .uri("/v1/tasks")
                    .header("authorization", format!("Bearer {}", "a".repeat(64)))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
    #[tokio::test]
    async fn live_and_ready_are_distinct_without_private_details() {
        let live = offline()
            .oneshot(
                Request::builder()
                    .uri("/health/live")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let ready = offline()
            .oneshot(
                Request::builder()
                    .uri("/health/ready")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(live.status(), StatusCode::OK);
        assert_eq!(ready.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
    #[tokio::test]
    async fn nested_create_dto_reaches_database_and_unknown_authority_is_rejected() {
        let body = json!({"idempotency_key":Uuid::new_v4(),"task":{"title":"fixture","body":"fixture","timezone":"UTC","trigger":{"kind":"daily","hour":6,"minute":0}}});
        let call = |body: Value| {
            Request::builder()
                .uri("/v1/tasks")
                .method("POST")
                .header("authorization", format!("Bearer {}", "a".repeat(64)))
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap()
        };
        let accepted = offline().oneshot(call(body.clone())).await.unwrap();
        assert_eq!(accepted.status(), StatusCode::SERVICE_UNAVAILABLE); // parsed, then no DB
        let mut invalid = body;
        invalid["task"]["execution_authority"] = json!("device");
        let denied = offline().oneshot(call(invalid)).await.unwrap();
        assert_eq!(denied.status(), StatusCode::BAD_REQUEST);
    }
}
