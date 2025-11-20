use dioxus::prelude::*;

#[get("/api/get_info")]
pub async fn get_info() -> Result<String, ServerFnError> {
    use axum::Extension;
    use crate::AppState;
    use dioxus_fullstack::extract;
    use sqlx;

    let Extension(state) : Extension<AppState> =extract().await?;
    let emails : Vec<String> = sqlx::query_scalar::< _, String>("Select email from dnc_user;")
        .fetch_all(&state.pool)
        .await
        .map_err( |e| ServerFnError::new(e.to_string()))?;

    let email_list = emails.join(", ");
    Ok(format!("Hello from get_info(): '{}' ", email_list))
}
