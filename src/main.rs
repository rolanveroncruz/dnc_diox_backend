use dioxus::prelude::*;

#[allow(unused_imports)]
#[allow(unused_variables)]
mod backend;
use backend::db;

use std::sync::Arc;
use dioxus::prelude::*;

static CSS:Asset = asset!("/assets/main.css");

#[cfg(feature = "server")]
use sqlx::PgPool;
#[cfg(feature = "server")]
pub struct AppStateInner {
    pool: PgPool,
}
#[cfg(feature = "server")]
type AppState = Arc<AppStateInner>;

fn main() {
    #[cfg(not(feature = "server"))]
    launch(App);

    #[cfg(feature = "server")]
    {
        use dioxus_server::{ServeConfig, DioxusRouterExt};
        use axum::Extension;

        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on( async move {
                let pool: PgPool = db::init_db_pool().await;
                let app_inner = AppStateInner{pool};
                let app_state = Arc::new(app_inner);

                // Create the dioxus router first (with unit state)
                let router = axum::Router::new()
                    .serve_dioxus_application(ServeConfig::new(), App)
                    .layer(Extension(app_state));

                let addr = dioxus::cli_config::fullstack_address_or_localhost();
                let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
                axum::serve(listener, router).await.unwrap();
            })

    }
}

#[component]
fn App() -> Element {
    let title = "hello world".to_string();
    rsx! {
        div {
            h1 { "{title}" }
        }

    }
}