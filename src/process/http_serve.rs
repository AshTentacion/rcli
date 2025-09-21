use anyhow::Result;
use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::get,
};
use std::{net::SocketAddr, path::PathBuf, sync::Arc};
use tower_http::services::ServeDir;
use tracing::{info, warn};

#[derive(Debug)]
struct HttpServeState {
    path: PathBuf,
}
pub async fn process_http_serve(path: PathBuf, port: u16) -> Result<()> {
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("serving {:?} on {}", path, addr);
    let state = HttpServeState { path: path.clone() };
    let serve_dir = ServeDir::new(path)
        .append_index_html_on_directories(true)
        .precompressed_gzip()
        .precompressed_br()
        .precompressed_deflate()
        .precompressed_zstd();
    let router = Router::new()
        .route("/{*path}", get(file_handler))
        .nest_service("/tower", serve_dir)
        .with_state(Arc::new(state));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}

#[derive(Debug)]
pub struct ChildPath {
    path: PathBuf,
    name: String,
}

async fn file_handler(
    State(state): State<Arc<HttpServeState>>,
    Path(path): Path<String>,
) -> (StatusCode, Html<String>) {
    let p = std::path::Path::new(&state.path).join(path);
    info!("reading file {:?}", p);
    if !p.exists() {
        return (
            StatusCode::NOT_FOUND,
            Html(format!("file not found: {}", p.display())),
        );
    }
    if p.is_dir() {
        //TODO test p is a directory
        /* if it is a directory, return a list of files
         * as <li><a href="/path/to/file>filename</a></li>
         */
        let ret = list_dir(&p, &state.path).await;
        match ret {
            Ok(child_path) => {
                let content = generate_child_path_html(child_path).await;
                (StatusCode::OK, Html(content))
            }
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Html(e.to_string())),
        }
    } else {
        match tokio::fs::read_to_string(p).await {
            Ok(content) => {
                info!("Read {} bytes", content.len());
                (StatusCode::OK, Html(content))
            }
            Err(e) => {
                warn!("Error reading file: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, Html(e.to_string()))
            }
        }
    }
}

async fn generate_child_path_html(child_paths: Vec<ChildPath>) -> String {
    let mut list_items = String::new();
    for child_path in child_paths {
        list_items += &format!(
            "<li><a href=\"{}\">{}</a></li>",
            child_path.path.display(),
            child_path.name
        );
    }
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <title>Directory Listing</title>
</head>
<body>
    <ul>
        {}
    </ul>
</body>
</html>"#,
        list_items
    )
}

async fn list_dir(path: &std::path::Path, origin: &std::path::Path) -> Result<Vec<ChildPath>> {
    let mut entries = tokio::fs::read_dir(path).await?;
    let mut child_paths = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        let path = to_absolute_path(&entry.path(), origin)?;
        let name = entry.file_name().to_string_lossy().to_string();
        child_paths.push(ChildPath { path, name });
    }
    Ok(child_paths)
}

fn to_absolute_path(path: &std::path::Path, origin: &std::path::Path) -> Result<PathBuf> {
    let path = path.strip_prefix(origin)?.to_path_buf();
    let path = PathBuf::from(format!("/{}", path.display()));
    Ok(path)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[tokio::test]
    async fn test_file_handler() {
        let state = Arc::new(HttpServeState {
            path: PathBuf::from("."),
        });
        let (status, _) = file_handler(State(state), Path("Cargo.toml".to_string())).await;
        assert_eq!(status, StatusCode::OK);
        // assert!(content.trim().starts_with("[package]"));
    }
}
